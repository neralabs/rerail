//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_ranks_inner`, called.
pub(super) unsafe fn i6ba60455bf56c630(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v81: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: u64;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<4>;
	let mut v153: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v201: R<4>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v229: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v240: R<4>;
	let mut v241: bool;
	let mut v244: R<4>;
	let mut v248: u64;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v255: R<4>;
	let mut v259: u64;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v266: R<4>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v279: u64;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v292: R<4>;
	let mut v296: u64;
	let mut v299: R<4>;
	let mut v300: u64;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: u64;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<4>;
	let mut v317: u64;
	let mut v320: R<4>;
	let mut v321: bool;
	let mut v324: R<4>;
	let mut v328: u64;
	let mut v331: R<2>;
	let mut v332: R<4>;
	let mut v335: R<4>;
	let mut v339: u64;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: R<4>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	v7 = k;
	v46 = (l64(a3)[first(&v7)] as u64);
	v48 = eq64(a3, splat64(v46 as u64));
	v49 = bic_r(v7, v48);
	v50 = any(&v49);
	if v50 {
		v52 = (cx.fp as u64 + 7936);
		v53 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v55 = (cx.fp as u64 + 114176);
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		v58 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, a27);
		v60 = ceq_r(v58, splat(4294967295u32 as u32));
		v61 = and_r(v7, v60);
		v62 = bic_r(v7, v61);
		v63 = any(&v62);
		if v63 {
			'b7: {
				v67 = (words2(v58)[first(&v62)] as u32);
				v68 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v62, a5, a3, v67);
				v70 = lda_u32(add64(a3, splat64(12u64 as u64)), v62);
				v75 = bsl_w(v62, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v58, v70), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v77 = lda_u32(add64(a3, splat64(16u64 as u64)), v62);
				v81 = bsl_w(v62, add64(splat64(a2 as u64), cat_w(mul_r(v58, v77), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v87 = mul64(cat_w(mul_r(v58, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v89 = bsl_w(v62, add64(splat64(a4 as u64), v87), splat64(a4 as u64));
				v91 = bsl_w(v62, add64(splat64(a5 as u64), v87), splat64(a5 as u64));
				v94 = add_r(mul_r(sub_r(splat(a27 as u32), v68), splat(8u32 as u32)), a28);
				v95 = lda_u32(a3, v62);
				v100 = lda_u32(add64(v89, mul64(cat_w(add_r(splat(0u32 as u32), v95), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v62);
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
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v128, v129, false);
					v131 = fla(cx.fp as u64 + 116736, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 116736), iota(0), 208), &v123, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v123, 208);
					v134 = fla(cx.fp as u64 + 33280, 64);
					v135 = add64(v75, splat64(4u64 as u64));
					v136 = lda_u32(v135, v123);
					v137 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v136);
					v138 = fla(cx.fp as u64 + 20172, 208);
					v139 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v140 = fla(cx.fp as u64 + 35328, 64);
					v141 = (l64(v137)[first(&v123)] as u64);
					v143 = eq64(v137, splat64(v141 as u64));
					v144 = bic_r(v123, v143);
					v145 = any(&v144);
					if v145 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v137, v139);
						v149 = fla(cx.fp as u64 + 100352, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 100352), iota(0), 64), &v123, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v141, v139);
						v153 = fla(cx.fp as u64 + 100352, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 100352), iota(0), 64), &v123, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v123, 64);
					v157 = lda_u32(v135, v123);
					v158 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v157);
					v159 = fla(cx.fp as u64 + 37632, 104);
					v161 = lda_u32(add64(v75, splat64(8u64 as u64)), v123);
					v162 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v52, v161);
					v163 = fla(cx.fp as u64 + 97280, 64);
					cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v123, 64);
					v165 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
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
						ia2f658618473226e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v162, v126, v167);
						v181 = fla(cx.fp as u64 + 122880, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 122880), iota(0), 104), &v123, 104);
						break 'b15;
					} else {
						ifcc954ab7383a927(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v169, v173, v167);
						v185 = fla(cx.fp as u64 + 122880, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 122880), iota(0), 104), &v123, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v123, 104);
					v189 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v191 = lda_u32(add64(v189, splat64(20u64 as u64)), v123);
					v193 = clt_r(v94, v191);
					v194 = and_r(v123, v193);
					v195 = any(&v194);
					if v195 {
						i04269f097db5131c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v194, v126, v134, v159, v158, v94);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v123, 64);
					v201 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					v203 = lda_u32(add64(v201, splat64(0u64 as u64)), v123);
					v205 = clt_r(v94, v203);
					v206 = and_r(v123, v205);
					v207 = any(&v206);
					if v207 {
						v209 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v210 = fla(cx.fp as u64 + 33296, 64);
						v211 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
						cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v206, 64);
						v213 = fla(cx.fp as u64 + 99328, 16);
						v214 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u64(v206, v214, |j| (((cx.fp as u64 + 99328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v216 = fla(cx.fp as u64 + 99336, 16);
						v217 = fla(cx.fp as u64 + 97304, 64);
						v218 = ld_u32(((cx.fp as u64 + 97304)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u32(v206, v218, |j| (((cx.fp as u64 + 99336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v220 = fla(cx.fp as u64 + 99340, 16);
						v221 = fla(cx.fp as u64 + 97324, 64);
						v222 = ld_u32(((cx.fp as u64 + 97324)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u32(v206, v222, |j| (((cx.fp as u64 + 99340)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v224 = fla(cx.fp as u64 + 99840, 16);
						cpy(at((cx.fp as u64 + 99840), iota(0), 16), at((cx.fp as u64 + 99328), iota(0), 16), &v206, 16);
						v226 = fla(cx.fp as u64 + 44288, 16);
						cpy(at((cx.fp as u64 + 44288), iota(0), 16), at((cx.fp as u64 + 99840), iota(0), 16), &v206, 16);
						cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v206, 64);
						v229 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
						v231 = lda_u32(add64(v229, splat64(0u64 as u64)), v206);
						v232 = i1b1db187c8a11f70(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v206, v226, v231, v94);
						sta_u32(add64(v209, cat_w(add_r(v211, mul_r(splat(4u32 as u32), v232)), R([vdupq_n_u32(0); 2]))), v206, v94);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v240 = fla(cx.fp as u64 + 44800, 216);
					v241 = any(&v176);
					if v241 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v126);
						v244 = fla(cx.fp as u64 + 112640, 216);
						cpy(at((cx.fp as u64 + 44800), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v123, 216);
						break 'b24;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v173);
						v248 = (cx.fp as u64 + 112640);
						cpy(at((cx.fp as u64 + 44800), iota(0), 216), [(v248 as u64); 8], &v123, 216);
						break 'b24;
					}
				}
				'b27: {
					v251 = ld_u32(((cx.fp as u64 + 44800)) as *const u8, iota(0), 216);
					v252 = fla(cx.fp as u64 + 51712, 216);
					if v241 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v126);
						v255 = fla(cx.fp as u64 + 112640, 216);
						cpy(at((cx.fp as u64 + 51712), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v123, 216);
						break 'b27;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v123, v173);
						v259 = (cx.fp as u64 + 112640);
						cpy(at((cx.fp as u64 + 51712), iota(0), 216), [(v259 as u64); 8], &v123, 216);
						break 'b27;
					}
				}
				v263 = ld_u32(((cx.fp as u64 + 51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v264 = add_r(v251, v263);
				cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v123, 64);
				v266 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
				v268 = lda_u32(add64(v266, splat64(4u64 as u64)), v123);
				v271 = clt_r(v94, mul_r(v264, v268));
				v272 = and_r(v123, v271);
				v273 = any(&v272);
				if v273 {
					'b32: {
						v275 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
						v276 = fla(cx.fp as u64 + 37656, 104);
						v277 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
						v278 = fla(cx.fp as u64 + 67584, 472);
						v279 = (l64(v126)[first(&v272)] as u64);
						v281 = eq64(v126, splat64(v279 as u64));
						v282 = bic_r(v272, v281);
						v283 = (l64(v158)[first(&v272)] as u64);
						v285 = eq64(v158, splat64(v283 as u64));
						v286 = bic_r(v272, v285);
						v287 = orr_r(v282, v286);
						v288 = any(&v287);
						if v288 {
							iee19c1017bf1e8f1(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v126, v158);
							v292 = fla(cx.fp as u64 + 134144, 472);
							cpy(at((cx.fp as u64 + 67584), iota(0), 472), at((cx.fp as u64 + 134144), iota(0), 472), &v272, 472);
							break 'b32;
						} else {
							i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v279, v283);
							v296 = (cx.fp as u64 + 134144);
							cpy(at((cx.fp as u64 + 67584), iota(0), 472), [(v296 as u64); 8], &v272, 472);
							break 'b32;
						}
					}
					'b35: {
						v299 = fla(cx.fp as u64 + 58624, 280);
						v300 = (l64(v159)[first(&v272)] as u64);
						v302 = eq64(v159, splat64(v300 as u64));
						v303 = bic_r(v272, v302);
						v304 = (l64(v278)[first(&v272)] as u64);
						v306 = eq64(v278, splat64(v304 as u64));
						v307 = bic_r(v272, v306);
						v308 = orr_r(v303, v307);
						v309 = orr_r(v308, v286);
						v310 = any(&v309);
						if v310 {
							id50502d03de48862(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v159, v278, v158);
							v313 = fla(cx.fp as u64 + 124928, 280);
							cpy(at((cx.fp as u64 + 58624), iota(0), 280), at((cx.fp as u64 + 124928), iota(0), 280), &v272, 280);
							break 'b35;
						} else {
							i23287b9cb206c9c0(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v300, v304, v283);
							v317 = (cx.fp as u64 + 124928);
							cpy(at((cx.fp as u64 + 58624), iota(0), 280), [(v317 as u64); 8], &v272, 280);
							break 'b35;
						}
					}
					'b38: {
						v320 = fla(cx.fp as u64 + 82688, 216);
						v321 = any(&v282);
						if v321 {
							i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v126);
							v324 = fla(cx.fp as u64 + 112640, 216);
							cpy(at((cx.fp as u64 + 82688), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v272, 216);
							break 'b38;
						} else {
							i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v279);
							v328 = (cx.fp as u64 + 112640);
							cpy(at((cx.fp as u64 + 82688), iota(0), 216), [(v328 as u64); 8], &v272, 216);
							break 'b38;
						}
					}
					'b41: {
						v331 = ld_u32(((cx.fp as u64 + 82688)) as *const u8, iota(0), 216);
						v332 = fla(cx.fp as u64 + 89600, 216);
						if v321 {
							i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v126);
							v335 = fla(cx.fp as u64 + 112640, 216);
							cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 112640), iota(0), 216), &v272, 216);
							break 'b41;
						} else {
							i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v279);
							v339 = (cx.fp as u64 + 112640);
							cpy(at((cx.fp as u64 + 89600), iota(0), 216), [(v339 as u64); 8], &v272, 216);
							break 'b41;
						}
					}
					v343 = ld_u32(((cx.fp as u64 + 89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v344 = add_r(v331, v343);
					cpy(at((cx.fp as u64 + 97280), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v272, 64);
					v346 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					v348 = lda_u32(add64(v346, splat64(4u64 as u64)), v272);
					v350 = i12dc599746917742(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v272, v299, mul_r(v344, v348), v94);
					sta_u32(add64(v275, cat_w(add_r(v277, mul_r(splat(4u32 as u32), v350)), R([vdupq_n_u32(0); 2]))), v272, v94);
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
		ic2d09f1529c87604(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v46, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `phase_freeze`, called.
pub(super) unsafe fn i6baca9a1b8837c5e(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v40: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = (cx.fp as u64 + 6912);
	i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a0);
	v20 = (cx.fp as u64 + 37376);
	{ let f = [(v20 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v18 as u64) as *mut u8, 216); }
	v22 = (((v18 as u64)) as *const u32).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, v14, v17, v22);
	v24 = (((v12 as u64)) as *const u64).read_unaligned();
	v28 = a1.wrapping_add((((((v24 as u32)).wrapping_add(12u32)) as u64)));
	v29 = (cx.fp as u64 + 13824);
	i69b643167bec5af4(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a0, a1);
	v31 = (cx.fp as u64 + 38912);
	{ let f = [(v31 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v29 as u64) as *mut u8, 240); }
	v33 = i06192742d3c87aba(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, v29);
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, ((v36 as u32)), 0u32, 0u32);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, ((v40 as u32)), 0u32, 0u32);
	return ;
}

/// `wave_filter_count_items_inner`, called.
pub(super) unsafe fn i6bcbff0181961b05(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<2>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words2(v169)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ibdb6c0ea936ca90e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_end_rel`, called.
pub(super) unsafe fn i6be35ae8bb342035(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v31: R<2>;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = ia8d5a36cddb32a8e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19);
		if ((v20 == 0u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v24 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v19, a4);
			v28 = (((a0.wrapping_add(((v24.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a1, splat(v28 as u32));
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `enc_rel`, called.
pub(super) unsafe fn i6bf9a12ce3f51c76(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v20: R<2>;
	let mut v26: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v28: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: u8;
	let mut v64: R<2>;
	let mut v69: u32;
	let mut v71: R<2>;
	'b4: {
		v2 = k;
		v7 = 0u32;
		v13 = ceq_r(a2, splat(0u32 as u32));
		v14 = and_r(v2, v13);
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v22, v23, v24, v25) = (v15, splat(0u32 as u32), splat(v7 as u32), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v26 = any(&v22);
					if v26 {
						v38 = clt_r(a1, splat(8u32 as u32));
						v39 = and_r(v22, v38);
						v40 = bic_r(v22, v38);
						v42 = bsl_r(v40, splat(8u32 as u32), bsl_r(v39, a1, v24));
						v44 = clt_r(v23, v42);
						v45 = and_r(v22, v44);
						v46 = any(&v45);
						if v46 {
							v49 = v25;
							v50 = bic_r(v45, v49);
							v51 = add_r(splat(48u32 as u32), v23);
							v54 = ld_u8(base_on(&v50, 0u64.wrapping_add((a0 as u64))), ix_on(v50, v51), 1);
							v58 = bsl_r(v45, orr_r(v25, ceq_r(v54, a2)), v25);
							v59 = bic_r(v45, v14);
							v60 = any(&v59);
							if v60 {
								v64 = bsl_r(v59, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25) = (v59, v64, v42, v58);
								continue 'l3;
							} else {
								v28 = v58;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				'b14: {
					v30 = ceq_r(v28, R([vdupq_n_u32(0); 2]));
					v31 = bic_r(v15, v30);
					v33 = (((base_on(&v31, (a0.wrapping_add(48u64) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v33 as u32)) == 0u32)) {
						v69 = 1u32;
						break 'b14;
					} else {
						v69 = 0u32;
						break 'b14;
					}
				}
				v71 = bsl_r(v15, bsl_r(v31, splat(v69 as u32), splat(2u32 as u32)), splat(0u32 as u32));
				v20 = v71;
				break 'b4;
			}
		} else {
			v20 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v20;
}

/// `wave_head_claim`'s chunk of every lane.
pub(super) unsafe fn i6c1ebe61a09c67ff(cx: Cx) {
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
	i3761b83c1c3d15e1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_for_reads`, called.
pub(super) unsafe fn i6c1eedcb553233bd(cx: Cx, k: R<2>, a0: R<4>, a1: u32) {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<4>;
	let mut v20: u64;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<4>;
	let mut v51: u64;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<4>;
	let mut v75: u64;
	let mut v78: R<4>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = fla(cx.fp as u64 + 3072, 248);
		v8 = fla(cx.fp as u64 + 11008, 248);
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			ib712561489b58735(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
			v16 = fla(cx.fp as u64 + 40960, 248);
			cpy(at((cx.fp as u64 + 11008), iota(0), 248), at((cx.fp as u64 + 40960), iota(0), 248), &v1, 248);
			break 'b3;
		} else {
			i5f3fd14c64a5e212(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, 32u32);
			v20 = (cx.fp as u64 + 40960);
			cpy(at((cx.fp as u64 + 11008), iota(0), 248), [(v20 as u64); 8], &v1, 248);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 3072), iota(0), 248), at((cx.fp as u64 + 11008), iota(0), 248), &v1, 248);
		v24 = i53f595495dcccb20(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
		v25 = ge64(v24, splat64(2u64 as u64));
		v29 = and_r(v25, ge64(v24, splat64(((a1 as u64)) as u64)));
		v30 = and_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = fla(cx.fp as u64 + 19200, 64);
				v34 = fla(cx.fp as u64 + 21248, 64);
				v35 = (l64(v7)[first(&v30)] as u64);
				v37 = eq64(v7, splat64(v35 as u64));
				v38 = bic_r(v30, v37);
				v39 = any(&v38);
				if v39 {
					id5cc24bc9ae3c538(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v30, v7, a1);
					v47 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 38912), iota(0), 64), &v30, 64);
					break 'b9;
				} else {
					i0a2ae35093d9ae75(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v30, v35, a1);
					v51 = (cx.fp as u64 + 38912);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), [(v51 as u64); 8], &v30, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v30, 64);
			v55 = ld_u32(((cx.fp as u64 + 19200)) as *const u8, iota(0), 64);
			v57 = ceq_r(v55, splat(5u32 as u32));
			v58 = and_r(v30, v57);
			v59 = fla(cx.fp as u64 + 23552, 64);
			cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v58, 64);
			v42 = v58;
			break 'b8;
		} else {
			v42 = v5;
			break 'b8;
		}
	}
	v43 = bic_r(v1, v42);
	v44 = any(&v43);
	if v44 {
		'b14: {
			v62 = fla(cx.fp as u64 + 19200, 64);
			v63 = (l64(v7)[first(&v43)] as u64);
			v65 = eq64(v7, splat64(v63 as u64));
			v66 = bic_r(v43, v65);
			v67 = any(&v66);
			if v67 {
				i20f07cc56f7fea2d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v43, v7);
				v71 = fla(cx.fp as u64 + 38400, 64);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), at((cx.fp as u64 + 38400), iota(0), 64), &v43, 64);
				break 'b14;
			} else {
				i3b6a22e55c655f64(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v43, v63);
				v75 = (cx.fp as u64 + 38400);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), [(v75 as u64); 8], &v43, 64);
				break 'b14;
			}
		}
		v78 = fla(cx.fp as u64 + 23552, 64);
		cpy(at((cx.fp as u64 + 23552), iota(0), 64), at((cx.fp as u64 + 19200), iota(0), 64), &v43, 64);
		return ;
	} else {
		return ;
	}
}

/// `cache_commit_commit_items_inner`, called.
pub(super) unsafe fn i6c2bd8851cbb8f58(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 2])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words2(v156)[first(&v94)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ib8f258f2d3bf21be(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `chains_scan_inner`, called.
pub(super) unsafe fn i6c344a499cd0ac4d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v197: R<2>;
	let mut v202: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v206: R<2>;
	let mut v207: u32;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: u64;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v255: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v307: bool;
	let mut v270: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v343: R<2>;
	let mut v298: R<2>;
	let mut v302: R<2>;
	v13 = k;
	v58 = (l64(a3)[first(&v13)] as u64);
	v60 = eq64(a3, splat64(v58 as u64));
	v61 = bic_r(v13, v60);
	v62 = any(&v61);
	if v62 {
		v64 = (cx.fp as u64 + 7936);
		v65 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v67 = (cx.fp as u64 + 42496);
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
		{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
		v70 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v13, v72);
		v74 = bic_r(v13, v73);
		v75 = any(&v74);
		if v75 {
			'b7: {
				v79 = (words2(v70)[first(&v74)] as u32);
				v80 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v74, a5, a3, v79);
				v82 = lda_u32(add64(a3, splat64(12u64 as u64)), v74);
				v87 = bsl_w(v74, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v70, v82), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v89 = lda_u32(add64(a3, splat64(16u64 as u64)), v74);
				v93 = bsl_w(v74, add64(splat64(a2 as u64), cat_w(mul_r(v70, v89), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v99 = mul64(cat_w(mul_r(v70, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v101 = bsl_w(v74, add64(splat64(a4 as u64), v99), splat64(a4 as u64));
				v103 = bsl_w(v74, add64(splat64(a5 as u64), v99), splat64(a5 as u64));
				v106 = add_r(mul_r(sub_r(splat(a27 as u32), v80), splat(8u32 as u32)), a28);
				v107 = lda_u32(a3, v74);
				v112 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(0u32 as u32), v107), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v74);
				v113 = cge_r(v106, v112);
				v114 = v113;
				v115 = bic_r(v74, v114);
				v116 = any(&v115);
				if v116 {
					v120 = lda_u32(add64(v103, splat64(360u64 as u64)), v115);
					v121 = cne_r(v120, splat(0u32 as u32));
					v122 = v121;
					v123 = bic_r(v115, v122);
					v125 = lda_u32(add64(v103, splat64(364u64 as u64)), v123);
					v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v113);
					v131 = v128;
					break 'b7;
				} else {
					v131 = v113;
					break 'b7;
				}
			}
			v132 = v131;
			v133 = and_r(v74, v132);
			v134 = orr_r(v73, v133);
			v135 = bic_r(v74, v134);
			v136 = any(&v135);
			if v136 {
				v139 = lda_u32(add64(v87, splat64(40u64 as u64)), v135);
				v140 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v64, v139);
				v141 = ie3a1eb750193272e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, splat64(v64 as u64), v93);
				(v144, v145, v146, v147, v148, v149) = (v135, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v150 = any(&v144);
						if v150 {
							v158 = clt_r(v145, v141);
							v159 = and_r(v144, v158);
							v160 = any(&v159);
							if v160 {
								v164 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v145));
								v168 = lda_u32(add64(v140, cat_w(add_r(v164, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v159);
								v172 = lda_u32(add64(v140, cat_w(add_r(v164, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v159);
								v174 = bsl_r(v159, add_r(v146, v168), v146);
								v177 = lda_u32(add64(v140, cat_w(v164, R([vdupq_n_u32(0); 2]))), v159);
								v180 = bsl_r(v159, add_r(v147, mul_r(v168, v177)), v147);
								v181 = cgt_r(v168, splat(0u32 as u32));
								v182 = and_r(v172, splat(65535u32 as u32));
								v185 = and_r(v181, cgt_r(v182, v148));
								v186 = and_r(v159, v185);
								v187 = bsl_r(v186, v182, v148);
								v191 = bsl_r(v159, add_r(v149, mul_r(v168, R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))), v149);
								v192 = bic_r(v159, v134);
								v193 = any(&v192);
								if v193 {
									v197 = bsl_r(v192, add_r(v145, splat(1u32 as u32)), v145);
									(v144, v145, v146, v147, v148, v149) = (v192, v197, v174, v180, v187, v191);
									continue 'l10;
								} else {
									(v152, v153, v154, v155) = (v191, v174, v180, v187);
									break 'b15;
								}
							} else {
								(v152, v153, v154, v155) = (v149, v146, v147, v148);
								break 'b15;
							}
						} else {
							(v152, v153, v154, v155) = (v149, v146, v147, v148);
							break 'b15;
						}
					}
					(v200, v201) = (v135, splat(16u32 as u32));
					'l18: loop {
						'b23: {
							v202 = any(&v200);
							if v202 {
								v230 = clt_r(v201, mul_r(splat(2u32 as u32), v152));
								v231 = and_r(v200, v230);
								v232 = any(&v231);
								if v232 {
									v236 = bsl_r(v231, mul_r(v201, splat(2u32 as u32)), v201);
									v237 = bic_r(v231, v134);
									(v200, v201) = (v237, v236);
									continue 'l18;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
						v206 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v141)), splat(7u32 as u32));
						v207 = (!7u32);
						v208 = and_r(v206, splat(v207 as u32));
						v210 = add_r(v208, mul_r(splat(8u32 as u32), v201));
						v211 = mul_r(splat(4u32 as u32), v153);
						v212 = add_r(v210, v211);
						v215 = and_r(add_r(add_r(v212, v211), splat(7u32 as u32)), splat(v207 as u32));
						v217 = add_r(v215, mul_r(splat(4u32 as u32), v154));
						v218 = cat_w(v217, R([vdupq_n_u32(0); 2]));
						v219 = (l64(v103)[first(&v135)] as u64);
						v220 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v135, v219, 10u32, v218);
						v222 = ceq_r(v220, R([vdupq_n_u32(0); 2]));
						v223 = and_r(v135, v222);
						v224 = orr_r(v134, v223);
						v225 = bic_r(v135, v224);
						v226 = any(&v225);
						if v226 {
							(v242, v243, v244, v245) = (v225, splat(0u32 as u32), splat(0u32 as u32), v215);
							'l26: loop {
								'b31: {
									v246 = any(&v242);
									if v246 {
										v249 = clt_r(v243, v141);
										v250 = and_r(v242, v249);
										v251 = any(&v250);
										if v251 {
											v255 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v243));
											v257 = add64(v140, cat_w(v255, R([vdupq_n_u32(0); 2])));
											v258 = lda_u32(v257, v250);
											v262 = lda_u32(add64(v140, cat_w(add_r(v255, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v250);
											sta_u32(v257, v250, v244);
											(v266, v267, v268, v269) = (v250, splat(0u32 as u32), v244, v245);
											'l32: loop {
												'b42: {
													v270 = any(&v266);
													if v270 {
														v278 = clt_r(v267, v262);
														v279 = and_r(v266, v278);
														v280 = any(&v279);
														if v280 {
															sta_u32(add64(v140, cat_w(add_r(v210, mul_r(splat(4u32 as u32), v268)), R([vdupq_n_u32(0); 2]))), v279, v269);
															v289 = bsl_r(v279, add_r(v268, splat(1u32 as u32)), v268);
															v292 = bsl_r(v279, add_r(v269, mul_r(splat(4u32 as u32), v258)), v269);
															v293 = bic_r(v279, v224);
															v294 = any(&v293);
															if v294 {
																v298 = bsl_r(v293, add_r(v267, splat(1u32 as u32)), v267);
																(v266, v267, v268, v269) = (v293, v298, v289, v292);
																continue 'l32;
															} else {
																(v272, v273) = (v289, v292);
																break 'b42;
															}
														} else {
															(v272, v273) = (v268, v269);
															break 'b42;
														}
													} else {
														(v272, v273) = (v268, v269);
														break 'b42;
													}
												}
												v274 = bic_r(v250, v224);
												v275 = any(&v274);
												if v275 {
													v302 = bsl_r(v274, add_r(v243, splat(1u32 as u32)), v243);
													(v242, v243, v244, v245) = (v274, v302, v272, v273);
													continue 'l26;
												} else {
													(v305, v306) = (v225, splat(0u32 as u32));
													break 'b31;
												}
											}
										} else {
											(v305, v306) = (v225, splat(0u32 as u32));
											break 'b31;
										}
									} else {
										(v305, v306) = (v225, splat(0u32 as u32));
										break 'b31;
									}
								}
								'l31: loop {
									'b39: {
										v307 = any(&v305);
										if v307 {
											v328 = clt_r(v306, mul_r(splat(2u32 as u32), v201));
											v329 = and_r(v305, v328);
											v330 = any(&v329);
											if v330 {
												sta_u32(add64(v140, cat_w(add_r(v208, mul_r(splat(4u32 as u32), v306)), R([vdupq_n_u32(0); 2]))), v329, splat(0u32 as u32));
												v338 = bic_r(v329, v224);
												v339 = any(&v338);
												if v339 {
													v343 = bsl_r(v338, add_r(v306, splat(1u32 as u32)), v306);
													(v305, v306) = (v338, v343);
													continue 'l31;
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
									sta_u32(add64(v140, splat64(448u64 as u64)), v225, v141);
									sta_u32(add64(v140, splat64(452u64 as u64)), v225, v153);
									sta_u32(add64(v140, splat64(456u64 as u64)), v225, v155);
									sta_u32(add64(v140, splat64(480u64 as u64)), v225, v201);
									sta_u32(add64(v140, splat64(484u64 as u64)), v225, v208);
									sta_u32(add64(v140, splat64(488u64 as u64)), v225, v210);
									sta_u32(add64(v140, splat64(504u64 as u64)), v225, v212);
									sta_u32(add64(v140, splat64(492u64 as u64)), v225, v217);
									return ;
								}
							}
						} else {
							return ;
						}
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i89d59f5587862063(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v58, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_xpasses_items_n`, called.
pub(super) unsafe fn i6c4079a5b131a5ba(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v64: u32;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v97: R<4>;
	let mut v101: u64;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v112: u64;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	'b5: {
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
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 208);
				v26 = fla(cx.fp as u64 + 14080, 208);
				v27 = any(&v17);
				if v27 {
					i5f2bca0c2161aa43(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, a1, a2, true);
					v34 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v4, 208);
					break 'b6;
				} else {
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v14, a1, a2, true);
					v38 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v4, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v4, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v4)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v4, v51);
				v53 = any(&v52);
				if v53 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v45, v47);
					v56 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v4, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v49, v47);
					v60 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v4, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v4, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 39424, 64);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v4, 64);
			v68 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v4);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v4, v72);
			v74 = any(&v73);
			if v74 {
				'b14: {
					v76 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v73, 64);
					v78 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
					v80 = lda_u32(add64(v78, splat64(0u64 as u64)), v73);
					v82 = lda_u32(add64(v76, splat64(24u64 as u64)), v73);
					v84 = clt_r(v82, v80);
					v85 = bic_r(v73, v84);
					v86 = bsl_r(v85, splat(0u32 as u32), v80);
					v87 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v88 = fla(cx.fp as u64 + 25088, 216);
					v89 = (l64(v25)[first(&v73)] as u64);
					v91 = eq64(v25, splat64(v89 as u64));
					v92 = bic_r(v73, v91);
					v93 = any(&v92);
					if v93 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v25);
						v97 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v73, 216);
						break 'b14;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v89);
						v101 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v101 as u64); 8], &v73, 216);
						break 'b14;
					}
				}
				'b17: {
					v104 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v105 = fla(cx.fp as u64 + 32000, 216);
					if v93 {
						i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v25);
						v108 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v73, 216);
						break 'b17;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v89);
						v112 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v112 as u64); 8], &v73, 216);
						break 'b17;
					}
				}
				v116 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v117 = add_r(v104, v116);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v73, 64);
				v119 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v121 = lda_u32(add64(v119, splat64(4u64 as u64)), v73);
				v122 = mul_r(v117, v121);
				v124 = lda_u32(add64(v87, splat64(32u64 as u64)), v73);
				v126 = clt_r(v124, v122);
				v127 = bic_r(v73, v126);
				v130 = bsl_r(v73, add_r(v86, bsl_r(v127, splat(0u32 as u32), v122)), splat(0u32 as u32));
				v31 = v130;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = ib5232b63358e96e9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `merge_encruns`'s chunk of every lane.
pub(super) unsafe fn i6c5825e3dfe13caa(cx: Cx) {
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
	ibeb744b69d0cfdd3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `delta_start`, called.
pub(super) unsafe fn i6ca5b742c39cf374(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v36: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = false;
		v16 = (l64(a0)[first(&v6)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v6, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v6, a1, splat(if v15 { u32::MAX } else { 0 }), splat(0u32 as u32), splat(v11 as u32), v9, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32));
			'l3: loop {
				'b9: {
					v36 = any(&v27);
					if v36 {
						v42 = cne_r(v28, splat(4294967295u32 as u32));
						v43 = and_r(v27, v42);
						v44 = any(&v43);
						if v44 {
							'b12: {
								v47 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a0, v28);
								v49 = lda_u32(add64(v47, splat64(328u64 as u64)), v43);
								v51 = bsl_r(v43, ceq_r(v49, splat(810440018u32 as u32)), v29);
								v53 = ceq_r(v51, R([vdupq_n_u32(0); 2]));
								v54 = and_r(v43, v53);
								v55 = any(&v54);
								if v55 {
									v58 = i6336cf74805ee103(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v54, v47);
									v60 = bsl_r(v54, add_r(v30, v58), v31);
									v61 = orr_r(v32, v54);
									(v64, v65) = (v61, v60);
									break 'b12;
								} else {
									(v64, v65) = (v32, v31);
									break 'b12;
								}
							}
							v66 = bic_r(v43, v64);
							v67 = any(&v66);
							if v67 {
								v70 = lda_u32(add64(v47, splat64(336u64 as u64)), v66);
								v72 = lda_u32(add64(v47, splat64(332u64 as u64)), v66);
								v74 = clt_r(v70, v72);
								v75 = and_r(v66, v74);
								v76 = bic_r(v66, v74);
								v78 = bsl_r(v76, v72, bsl_r(v75, v70, v33));
								v79 = bsl_r(v66, v78, v34);
								v81 = bsl_r(v66, add_r(v30, v79), v30);
								v83 = lda_u32(add64(v47, splat64(64u64 as u64)), v66);
								v84 = ceq_r(v83, splat(809911634u32 as u32));
								v85 = v84;
								v86 = and_r(v66, v85);
								v88 = lda_u32(add64(v47, splat64(68u64 as u64)), v86);
								v91 = and_r(v84, cgt_r(v88, splat(0u32 as u32)));
								v92 = and_r(v66, v91);
								v93 = bic_r(v66, v91);
								v95 = lda_u32(add64(v47, splat64(72u64 as u64)), v92);
								v97 = bsl_r(v93, splat(4294967295u32 as u32), bsl_r(v92, v95, v35));
								v98 = bsl_r(v66, v97, v28);
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v98, v51, v81, v65, v64, v78, v79, v97);
								continue 'l3;
							} else {
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v28, v51, v30, v65, v64, v33, v34, v35);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v38 = bic_r(v6, v32);
				v39 = bsl_r(v38, v30, v31);
				v25 = v39;
				break 'b4;
			}
		} else {
			v23 = i5c89057480834200(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v16, a1);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `phase_encruns`, called.
pub(super) unsafe fn i6ccbbd68b7b32905(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v19: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v97: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<4>;
	let mut v179: R<4>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v195: R<2>;
	v1 = k;
	v19 = 0i64;
	v20 = (l64(a0)[first(&v1)] as u64);
	v22 = eq64(a0, splat64(v20 as u64));
	v23 = bic_r(v1, v22);
	v24 = any(&v23);
	if v24 {
		'b5: {
			v26 = add64(a0, splat64(328u64 as u64));
			v27 = lda_u32(v26, v1);
			v29 = cgt_r(v27, splat(1u32 as u32));
			v30 = and_r(v1, v29);
			v31 = bic_r(v1, v29);
			v32 = lda_u32(v26, v30);
			v33 = bsl_r(v31, splat(1u32 as u32), v32);
			v34 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v33); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v35 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v33); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v36 = fla(cx.fp as u64 + 12288, 32);
			v37 = add64(a0, splat64(240u64 as u64));
			v38 = add64(a0, splat64(308u64 as u64));
			v39 = lda_u32(v38, v1);
			v40 = add_r(v39, v34);
			v41 = fla(cx.fp as u64 + 13312, 32);
			v42 = (l64(v37)[first(&v1)] as u64);
			v44 = eq64(v37, splat64(v42 as u64));
			v45 = bic_r(v1, v44);
			v46 = any(&v45);
			if v46 {
				idfd494c3d0492fde(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v37, v40, splat(0u32 as u32), splat(0u32 as u32));
				v51 = fla(cx.fp as u64 + 22016, 32);
				cpy(at((cx.fp as u64 + 13312), iota(0), 32), at((cx.fp as u64 + 22016), iota(0), 32), &v1, 32);
				break 'b5;
			} else {
				ifea37ccd88070bce(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v42, v40, 0u32, 0u32);
				v55 = fla(cx.fp as u64 + 22016, 32);
				cpy(at((cx.fp as u64 + 13312), iota(0), 32), at((cx.fp as u64 + 22016), iota(0), 32), &v1, 32);
				break 'b5;
			}
		}
		'b8: {
			cpy(at((cx.fp as u64 + 12288), iota(0), 32), at((cx.fp as u64 + 13312), iota(0), 32), &v1, 32);
			v60 = lda_u32(add64(a0, splat64(292u64 as u64)), v1);
			v61 = mul_r(splat(4u32 as u32), v34);
			v62 = add64(a0, splat64(304u64 as u64));
			v63 = lda_u32(v62, v1);
			v66 = add_r(v60, mul_r(v61, add_r(v63, splat(1u32 as u32))));
			v68 = lda_u32(add64(a0, splat64(296u64 as u64)), v1);
			v69 = mul_r(splat(8u32 as u32), v34);
			v70 = lda_u32(v62, v1);
			v72 = add_r(v68, mul_r(v69, v70));
			v74 = ceq_r(v35, splat(0u32 as u32));
			v75 = and_r(v1, v74);
			v76 = any(&v75);
			if v76 {
				v78 = lda_u64(v37, v75);
				v79 = lda_u64(v37, v75);
				v80 = lda_u32(v38, v75);
				v81 = add_r(v80, v34);
				v82 = fla(cx.fp as u64 + 16896, 104);
				cpy(at((cx.fp as u64 + 16896), iota(0), 104), l64(v37), &v75, 104);
				v84 = fla(cx.fp as u64 + 16936, 104);
				v85 = ld_u32(((cx.fp as u64 + 16936)) as *const u8, iota(0), 104);
				v86 = fla(cx.fp as u64 + 16992, 104);
				v87 = ld_u32(((cx.fp as u64 + 16992)) as *const u8, iota(0), 104);
				v97 = lda_u32(add64(v79, cat_w(add_r(add_r(v85, mul_r(add_r(mul_r(add_r(mul_r(v81, v87), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v75);
				v101 = add64(v78, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 2])));
				v102 = lda_u32(v62, v75);
				sta_u32(v101, v75, v102);
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v106 = mul_r(v35, splat(128u32 as u32));
		v107 = lda_u32(v62, v1);
		v108 = add_r(v106, splat(128u32 as u32));
		v110 = clt_r(v107, v108);
		v111 = bic_r(v1, v110);
		v112 = bsl_r(v111, v108, v107);
		v114 = cge_r(v106, v112);
		v115 = and_r(v1, v114);
		v116 = bic_r(v1, v115);
		v117 = any(&v116);
		if v117 {
			'b13: {
				v119 = lda_u64(v37, v116);
				v120 = lda_u32(v38, v116);
				v121 = add_r(v120, v34);
				v122 = fla(cx.fp as u64 + 16896, 104);
				cpy(at((cx.fp as u64 + 16896), iota(0), 104), l64(v37), &v116, 104);
				v124 = fla(cx.fp as u64 + 16932, 104);
				v125 = ld_u32(((cx.fp as u64 + 16932)) as *const u8, iota(0), 104);
				v126 = fla(cx.fp as u64 + 16984, 104);
				v127 = ld_u32(((cx.fp as u64 + 16984)) as *const u8, iota(0), 104);
				v137 = lda_u32(add64(v119, cat_w(add_r(add_r(v125, mul_r(add_r(mul_r(add_r(mul_r(v121, v127), v35), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v116);
				v139 = cgt_r(v106, splat(0u32 as u32));
				v140 = and_r(v116, v139);
				v141 = bic_r(v116, v139);
				v142 = any(&v140);
				if v142 {
					v146 = ia5bcf248f981b5c2(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v36, sub_r(v106, splat(1u32 as u32)));
					v149 = v146;
					break 'b13;
				} else {
					v149 = splat64(v19 as u64);
					break 'b13;
				}
			}
			v150 = bsl_w(v141, splat64((0i64 as i64) as u64), v149);
			(v152, v153, v154, v155) = (v116, v106, v150, v137);
			'l14: loop {
				v156 = any(&v152);
				if v156 {
					v159 = clt_r(v153, v112);
					v160 = and_r(v152, v159);
					v161 = any(&v160);
					if v161 {
						'b21: {
							v164 = ia5bcf248f981b5c2(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v160, a0, v36, v153);
							v165 = ceq_r(v153, splat(0u32 as u32));
							v168 = orr_r(v165, ne64(v164, v154));
							v169 = and_r(v160, v168);
							v170 = any(&v169);
							if v170 {
								v173 = lda_u64(v37, v169);
								sta_u32(add64(v173, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v155)), R([vdupq_n_u32(0); 2]))), v169, v153);
								v179 = lda_u64(v37, v169);
								sta_u64(add64(v179, cat_w(add_r(v72, mul_r(splat(8u32 as u32), v155)), R([vdupq_n_u32(0); 2]))), v169, v164);
								v186 = bsl_r(v169, add_r(v155, splat(1u32 as u32)), v155);
								v189 = v186;
								break 'b21;
							} else {
								v189 = v155;
								break 'b21;
							}
						}
						v190 = bsl_w(v160, v164, v154);
						v191 = bic_r(v160, v115);
						v192 = any(&v191);
						if v192 {
							v195 = bsl_r(v191, add_r(v153, splat(1u32 as u32)), v153);
							(v152, v153, v154, v155) = (v191, v195, v190, v189);
							continue 'l14;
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
		i4e31d83412bab539(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, a1);
		return ;
	}
}

/// `consolidate_ranges_items_n`, called.
pub(super) unsafe fn i6cfb168f4bb6faab(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v71: u64;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v78: R<4>;
	let mut v82: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	'b3: {
		v2 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 58880, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v19, v21);
			v33 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v37);
		v39 = fla(cx.fp as u64 + 39424, 64);
		cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v41 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v2);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = fla(cx.fp as u64 + 39424, 208);
				cpy(at((cx.fp as u64 + 39424), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v46, 208);
				v51 = fla(cx.fp as u64 + 39608, 208);
				v52 = ld_u64(((cx.fp as u64 + 39608)) as *const u8, iota(0), 208);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v46);
				v55 = add_r(v54, splat(8u32 as u32));
				v56 = fla(cx.fp as u64 + 25088, 216);
				v57 = (l64(v10)[first(&v46)] as u64);
				v59 = eq64(v10, splat64(v57 as u64));
				v60 = bic_r(v46, v59);
				v61 = any(&v60);
				if v61 {
					i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
					v67 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b9;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v57);
					v71 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v71 as u64); 8], &v46, 216);
					break 'b9;
				}
			}
			'b12: {
				v74 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v75 = fla(cx.fp as u64 + 32000, 216);
				if v61 {
					i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
					v78 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b12;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v57);
					v82 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v82 as u64); 8], &v46, 216);
					break 'b12;
				}
			}
			v86 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v87 = add_r(v74, v86);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v46, 64);
			v89 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v91 = lda_u32(add64(v89, splat64(4u64 as u64)), v46);
			v92 = mul_r(v87, v91);
			v94 = cgt_r(v55, v92);
			v95 = bic_r(v46, v94);
			v97 = bsl_r(v46, bsl_r(v95, v92, v55), splat(0u32 as u32));
			v64 = v97;
			break 'b8;
		} else {
			v64 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v64;
}

/// `wv_key_hash`, called.
pub(super) unsafe fn i6cfb881123c68b45(cx: Cx, k: R<2>, a0: R<2>, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v19: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, splat(0u32 as u32), v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(v15, a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v25, v15), 8);
					v33 = v32;
					v37 = bsl_r(v25, mul_r(eor_r(v16, (lo::<2, 4>(v33))), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, (lo::<2, 4>(shr64(v33, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v16);
					if v26 {
						v46 = bsl_r(v25, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16) = (v25, v46, v42);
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
		return eor_r(v19, R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `clif_col_at`, called.
pub(super) unsafe fn i6d111386b919ba5f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v68: R<2>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 2]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
			v29 = add64(shrv64(v25, and_r(lo::<2, 4>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<2, 4>(shrv64(v38, and_r(lo::<2, 4>(cat_w(v42, R([vdupq_n_u32(0); 2]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<2, 4>(v38)), v55);
			v63 = lda_u32(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = iafcad3172f383bf4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `wave_filter_scan_items_inner`, called.
pub(super) unsafe fn i6d48079e25623c8c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_sketch_items_n`, called.
pub(super) unsafe fn i6d5579e735116e7a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v3 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v3, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v17);
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v18, v20);
			v32 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v36);
		v38 = fla(cx.fp as u64 + 25600, 64);
		cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
		v40 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
		v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v3);
		v44 = cne_r(v42, splat(0u32 as u32));
		v45 = bic_r(v3, v44);
		v46 = any(&v45);
		if v46 {
			v48 = fla(cx.fp as u64 + 25600, 208);
			cpy(at((cx.fp as u64 + 25600), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v45, 208);
			v50 = fla(cx.fp as u64 + 25784, 208);
			v51 = ld_u64(((cx.fp as u64 + 25784)) as *const u8, iota(0), 208);
			v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v45);
			v54 = bsl_r(v45, v53, splat(0u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `enc_slope`, called.
pub(super) unsafe fn i6dae0164186af02d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v53: R<4>;
	let mut v57: u64;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v70: u64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<4>;
	let mut v86: u64;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v134: R<4>;
	'b5: {
		v6 = k;
		v14 = clt_r(a2, splat(2u32 as u32));
		v15 = and_r(v6, v14);
		v16 = bic_r(v6, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = fla(cx.fp as u64 + 768, 16);
				v20 = fla(cx.fp as u64 + 7424, 16);
				{ let i = words2(iota(0)); stj_u64(v16, a1, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v23 = fla(cx.fp as u64 + 7432, 16);
				{ let i = words2(iota(0)); stj_u64(v16, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v26 = fla(cx.fp as u64 + 8192, 16);
				cpy(at((cx.fp as u64 + 8192), iota(0), 16), at((cx.fp as u64 + 7424), iota(0), 16), &v16, 16);
				v28 = fla(cx.fp as u64 + 1792, 16);
				cpy(at((cx.fp as u64 + 1792), iota(0), 16), at((cx.fp as u64 + 8192), iota(0), 16), &v16, 16);
				{ let i = words2(iota(0)); stj_u64(v16, a0, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				{ let i = words2(iota(0)); stj_u64(v16, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				cpy(at((cx.fp as u64 + 8192), iota(0), 16), at((cx.fp as u64 + 7424), iota(0), 16), &v16, 16);
				v35 = fla(cx.fp as u64 + 2304, 16);
				cpy(at((cx.fp as u64 + 2304), iota(0), 16), at((cx.fp as u64 + 8192), iota(0), 16), &v16, 16);
				v37 = fla(cx.fp as u64 + 1280, 16);
				v38 = (l64(v28)[first(&v16)] as u64);
				v40 = eq64(v28, splat64(v38 as u64));
				v41 = bic_r(v16, v40);
				v42 = (l64(v35)[first(&v16)] as u64);
				v44 = eq64(v35, splat64(v42 as u64));
				v45 = bic_r(v16, v44);
				v46 = orr_r(v41, v45);
				v47 = any(&v46);
				if v47 {
					ib1e89630b36be985(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v28, v35);
					v53 = fla(cx.fp as u64 + 8704, 16);
					cpy(at((cx.fp as u64 + 1280), iota(0), 16), at((cx.fp as u64 + 8704), iota(0), 16), &v16, 16);
					break 'b6;
				} else {
					iaa1a8fc5fd27ffab(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v38, v42);
					v57 = (cx.fp as u64 + 8704);
					cpy(at((cx.fp as u64 + 1280), iota(0), 16), [(v57 as u64); 8], &v16, 16);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 768), iota(0), 16), at((cx.fp as u64 + 1280), iota(0), 16), &v16, 16);
				v61 = fla(cx.fp as u64 + 776, 16);
				v62 = ld_u64(((cx.fp as u64 + 776)) as *const u8, iota(0), 16);
				v63 = lt64s(v62, splat64((0i64 as i64) as u64));
				{ let i = words2(iota(0)); stj_u64(v16, splat64(0u64 as u64), |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				{ let i = words2(iota(0)); stj_u64(v16, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				cpy(at((cx.fp as u64 + 8192), iota(0), 16), at((cx.fp as u64 + 7424), iota(0), 16), &v16, 16);
				v67 = fla(cx.fp as u64 + 4096, 16);
				cpy(at((cx.fp as u64 + 4096), iota(0), 16), at((cx.fp as u64 + 8192), iota(0), 16), &v16, 16);
				v69 = fla(cx.fp as u64 + 3584, 16);
				v70 = (l64(v67)[first(&v16)] as u64);
				v72 = eq64(v67, splat64(v70 as u64));
				v73 = bic_r(v16, v72);
				v74 = (l64(v19)[first(&v16)] as u64);
				v76 = eq64(v19, splat64(v74 as u64));
				v77 = bic_r(v16, v76);
				v78 = orr_r(v73, v77);
				v79 = any(&v78);
				if v79 {
					ib1e89630b36be985(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v67, v19);
					v82 = fla(cx.fp as u64 + 8704, 16);
					cpy(at((cx.fp as u64 + 3584), iota(0), 16), at((cx.fp as u64 + 8704), iota(0), 16), &v16, 16);
					break 'b9;
				} else {
					iaa1a8fc5fd27ffab(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v16, v70, v74);
					v86 = (cx.fp as u64 + 8704);
					cpy(at((cx.fp as u64 + 3584), iota(0), 16), [(v86 as u64); 8], &v16, 16);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 16), at((cx.fp as u64 + 3584), iota(0), 16), &v16, 16);
			v90 = fla(cx.fp as u64 + 7936, 16);
			cpy(at((cx.fp as u64 + 7936), iota(0), 16), at((cx.fp as u64 + 768), iota(0), 16), &v16, 16);
			v92 = fla(cx.fp as u64 + 8448, 16);
			v93 = v63;
			v94 = and_r(v16, v93);
			v95 = bic_r(v16, v93);
			v96 = ld_u64(((cx.fp as u64 + 7424)) as *const u8, iota(0), 16);
			v97 = ld_u64(((cx.fp as u64 + 7936)) as *const u8, iota(0), 16);
			{ let i = words2(iota(0)); stj_u64(v16, bsl_w(v95, v97, v96), |j| (((cx.fp as u64 + 8448)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v100 = fla(cx.fp as u64 + 8456, 16);
			v101 = ld_u64(((cx.fp as u64 + 7432)) as *const u8, iota(0), 16);
			v102 = fla(cx.fp as u64 + 7944, 16);
			v103 = ld_u64(((cx.fp as u64 + 7944)) as *const u8, iota(0), 16);
			{ let i = words2(iota(0)); stj_u64(v16, bsl_w(v95, v103, v101), |j| (((cx.fp as u64 + 8456)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v106 = fla(cx.fp as u64 + 9216, 16);
			cpy(at((cx.fp as u64 + 9216), iota(0), 16), at((cx.fp as u64 + 8448), iota(0), 16), &v16, 16);
			v108 = fla(cx.fp as u64 + 3072, 16);
			cpy(at((cx.fp as u64 + 3072), iota(0), 16), at((cx.fp as u64 + 9216), iota(0), 16), &v16, 16);
			cpy(at((cx.fp as u64 + 768), iota(0), 16), at((cx.fp as u64 + 3072), iota(0), 16), &v16, 16);
			v112 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
			v113 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 16);
			v114 = shl64(v113, (16u64 as u32) % 64);
			v115 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 16);
			v116 = shr64(v115, (48u64 as u32) % 64);
			v118 = shl64(bsl_w(v16, { let w0 = l64(v116); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), (32u64 as u32) % 64);
			v120 = orr_r(v118, shr64(v114, (32u64 as u32) % 64));
			v121 = bsl_w(v16, { let w0 = l64(v120); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4]));
			v123 = shl64(bsl_w(v16, { let w0 = l64(v120); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), (32u64 as u32) % 64);
			v126 = orr_r(v123, and_r(v114, splat64(((4294967295u32 as u64)) as u64)));
			v127 = shl64(v121, (32u64 as u32) % 64);
			v129 = orr_r(v127, bsl_w(v16, { let w0 = l64(v126); let w1 = l64(v112); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
			v131 = sub64(splat64(0u64 as u64), v129);
			v134 = bsl_w(v16, bsl_w(v95, v129, v131), splat64((0i64 as i64) as u64));
			v50 = v134;
			break 'b5;
		} else {
			v50 = splat64((0i64 as i64) as u64);
			break 'b5;
		}
	}
	return v50;
}

/// `wave_seed_open_items_inner`, called.
pub(super) unsafe fn i6dafb4520b67de6c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 2])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words2(v156)[first(&v94)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i8f96f4d4df12d7c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_lost`, called.
pub(super) unsafe fn i6dd503bbb2aeaea8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i00621187db4ab9eb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
			v25 = ceq_r(v24, splat(4294967295u32 as u32));
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat(if v22 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v28;
}

/// `wv_row_hash`, called.
pub(super) unsafe fn i6de5c23e16c9d2f9(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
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
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v66: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v68: R<2>;
	let mut v83: u32;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v70: R<2>;
	let mut v98: R<2>;
	'b4: {
		v1 = k;
		v13 = 0u32;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v1)] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a3)[first(&v1)] as u64);
		v36 = eq64(a3, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a4)[first(&v1)] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v1, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v1)] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v1, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a6)[first(&v1)] as u64);
		v51 = eq64(a6, splat64(v49 as u64));
		v52 = bic_r(v1, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			v56 = eor_r(splat(2654435769u32 as u32), a9);
			(v62, v63, v64, v65) = (v1, splat(0u32 as u32), splat(v13 as u32), v56);
			'l3: loop {
				'b9: {
					v66 = any(&v62);
					if v66 {
						v75 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
						v76 = bsl_r(v62, v75, v64);
						v78 = clt_r(v63, v76);
						v79 = and_r(v62, v78);
						v80 = any(&v79);
						if v80 {
							v83 = (words2(v63)[first(&v79)] as u32);
							v84 = i826b43006a407f4c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v79, a0, a1, a2, a3, a4, a5, a6, a7, a8, v83);
							v85 = v84;
							v89 = bsl_r(v79, mul_r(eor_r(v65, (lo::<2, 4>(v85))), splat(2246822519u32 as u32)), v65);
							v94 = bsl_r(v79, mul_r(eor_r(v89, (lo::<2, 4>(shr64(v85, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v65);
							if v80 {
								v98 = bsl_r(v79, add_r(v63, splat(1u32 as u32)), v63);
								(v62, v63, v64, v65) = (v79, v98, v76, v94);
								continue 'l3;
							} else {
								v68 = v94;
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
				v70 = eor_r(v68, R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v60 = v70;
				break 'b4;
			}
		} else {
			v58 = i11e1cdbd360dd473(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9);
			v60 = v58;
			break 'b4;
		}
	}
	return v60;
}

