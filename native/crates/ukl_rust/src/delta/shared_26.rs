//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `semi_change_header_inner`, called.
pub(super) unsafe fn i4075aa226f00cefb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
	let mut v75: u64;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v110: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: u64;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v248: R<2>;
	let mut v249: R<4>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v256: R<2>;
	let mut v257: R<4>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v264: R<2>;
	let mut v265: R<4>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v272: R<2>;
	let mut v273: R<4>;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v288: R<2>;
	let mut v289: R<4>;
	let mut v292: R<2>;
	let mut v293: R<4>;
	let mut v296: R<2>;
	let mut v297: R<4>;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v304: R<2>;
	let mut v305: R<4>;
	let mut v308: R<2>;
	let mut v309: R<4>;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v316: R<2>;
	let mut v317: R<4>;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v324: R<2>;
	let mut v325: R<4>;
	let mut v326: u64;
	let mut v327: R<2>;
	let mut v328: R<4>;
	let mut v330: R<4>;
	let mut v331: u64;
	let mut v332: u64;
	v36 = k;
	v75 = (l64(a3)[first(&v36)] as u64);
	v77 = eq64(a3, splat64(v75 as u64));
	v78 = bic_r(v36, v77);
	v79 = any(&v78);
	if v79 {
		v81 = (cx.fp as u64 + 7936);
		v82 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v84 = (cx.fp as u64 + 37376);
		{ let f = [(v84 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v82 as u64) as *mut u8, 176); }
		{ let f = [(v82 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v81 as u64) as *mut u8, 176); }
		v87 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
		v89 = ceq_r(v87, splat(4294967295u32 as u32));
		v90 = and_r(v36, v89);
		v91 = bic_r(v36, v90);
		v92 = any(&v91);
		if v92 {
			'b7: {
				v96 = (words2(v87)[first(&v91)] as u32);
				v97 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v91, a5, a3, v96);
				v99 = lda_u32(add64(a3, splat64(12u64 as u64)), v91);
				v104 = bsl_w(v91, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v87, v99), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v106 = lda_u32(add64(a3, splat64(16u64 as u64)), v91);
				v110 = bsl_w(v91, add64(splat64(a2 as u64), cat_w(mul_r(v87, v106), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v116 = mul64(cat_w(mul_r(v87, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v118 = bsl_w(v91, add64(splat64(a4 as u64), v116), splat64(a4 as u64));
				v120 = bsl_w(v91, add64(splat64(a5 as u64), v116), splat64(a5 as u64));
				v123 = add_r(mul_r(sub_r(splat(a27 as u32), v97), splat(8u32 as u32)), a28);
				v124 = lda_u32(a3, v91);
				v129 = lda_u32(add64(v118, mul64(cat_w(add_r(splat(0u32 as u32), v124), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v91);
				v130 = cge_r(v123, v129);
				v131 = v130;
				v132 = bic_r(v91, v131);
				v133 = any(&v132);
				if v133 {
					v137 = lda_u32(add64(v120, splat64(360u64 as u64)), v132);
					v138 = cne_r(v137, splat(0u32 as u32));
					v139 = v138;
					v140 = bic_r(v132, v139);
					v142 = lda_u32(add64(v120, splat64(364u64 as u64)), v140);
					v145 = bsl_r(v132, orr_r(v138, cne_r(v142, splat(0u32 as u32))), v130);
					v148 = v145;
					break 'b7;
				} else {
					v148 = v130;
					break 'b7;
				}
			}
			v149 = v148;
			v150 = and_r(v91, v149);
			v151 = orr_r(v90, v150);
			v152 = bic_r(v91, v151);
			v153 = any(&v152);
			if v153 {
				'b12: {
					v155 = add64(v110, splat64(56u64 as u64));
					v156 = lda_u32(v155, v152);
					v160 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v161 = and_r(v152, v160);
					v162 = any(&v161);
					if v162 {
						v165 = add64(v104, splat64(8u64 as u64));
						v166 = lda_u32(v165, v161);
						v167 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, v166);
						v169 = lda_u64(add64(v110, splat64(8u64 as u64)), v161);
						v171 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, (lo::<2, 4>(v169)));
						v172 = (l64(v167)[first(&v161)] as u64);
						v173 = (l64(v171)[first(&v161)] as u64);
						ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v172, v173);
						v175 = lda_u32(v165, v161);
						v176 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, v175);
						v177 = (((v81 as u64)) as *const u64).read_unaligned();
						v178 = lda_u32(v165, v161);
						v179 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v177, v178);
						v181 = lda_u64(add64(v179, splat64(24u64 as u64)), v161);
						v182 = (l64(v176)[first(&v161)] as u64);
						v183 = (l64(v181)[first(&v161)] as u64);
						i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v182, v183);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v187 = lda_u32(v155, v152);
				v191 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v187.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
				v192 = and_r(v152, v191);
				v193 = any(&v192);
				if v193 {
					v195 = add64(v104, splat64(16u64 as u64));
					v196 = lda_u32(v195, v192);
					v197 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v196);
					sta_u32(add64(v197, splat64(344u64 as u64)), v192, splat(1u32 as u32));
					v200 = lda_u32(v195, v192);
					v201 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v200);
					sta_u32(add64(v201, splat64(348u64 as u64)), v192, splat(0u32 as u32));
					v204 = lda_u32(v195, v192);
					v205 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v204);
					sta_u32(add64(v205, splat64(352u64 as u64)), v192, splat(0u32 as u32));
					v208 = lda_u32(v195, v192);
					v209 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v208);
					sta_u32(add64(v209, splat64(356u64 as u64)), v192, splat(0u32 as u32));
					v212 = lda_u32(v195, v192);
					v213 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v212);
					sta_u32(add64(v213, splat64(360u64 as u64)), v192, splat(0u32 as u32));
					v216 = lda_u32(v195, v192);
					v217 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v216);
					sta_u32(add64(v217, splat64(364u64 as u64)), v192, splat(0u32 as u32));
					v220 = lda_u32(v195, v192);
					v221 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v220);
					sta_u32(add64(v221, splat64(368u64 as u64)), v192, splat(0u32 as u32));
					v224 = lda_u32(v195, v192);
					v225 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v224);
					sta_u32(add64(v225, splat64(372u64 as u64)), v192, splat(0u32 as u32));
					v228 = lda_u32(v195, v192);
					v229 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v228);
					sta_u32(add64(v229, splat64(376u64 as u64)), v192, splat(0u32 as u32));
					v232 = lda_u32(v195, v192);
					v233 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v232);
					sta_u32(add64(v233, splat64(380u64 as u64)), v192, splat(0u32 as u32));
					v236 = lda_u32(v195, v192);
					v237 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v236);
					sta_u32(add64(v237, splat64(384u64 as u64)), v192, splat(0u32 as u32));
					v240 = lda_u32(v195, v192);
					v241 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v240);
					sta_u32(add64(v241, splat64(388u64 as u64)), v192, splat(0u32 as u32));
					v244 = lda_u32(v195, v192);
					v245 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v244);
					sta_u32(add64(v245, splat64(392u64 as u64)), v192, splat(0u32 as u32));
					v248 = lda_u32(v195, v192);
					v249 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v248);
					sta_u32(add64(v249, splat64(396u64 as u64)), v192, splat(0u32 as u32));
					v252 = lda_u32(v195, v192);
					v253 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v252);
					sta_u32(add64(v253, splat64(400u64 as u64)), v192, splat(0u32 as u32));
					v256 = lda_u32(v195, v192);
					v257 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v256);
					sta_u32(add64(v257, splat64(404u64 as u64)), v192, splat(0u32 as u32));
					v260 = lda_u32(v195, v192);
					v261 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v260);
					sta_u32(add64(v261, splat64(408u64 as u64)), v192, splat(0u32 as u32));
					v264 = lda_u32(v195, v192);
					v265 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v264);
					sta_u32(add64(v265, splat64(412u64 as u64)), v192, splat(0u32 as u32));
					v268 = lda_u32(v195, v192);
					v269 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v268);
					sta_u32(add64(v269, splat64(416u64 as u64)), v192, splat(0u32 as u32));
					v272 = lda_u32(v195, v192);
					v273 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v272);
					sta_u32(add64(v273, splat64(420u64 as u64)), v192, splat(0u32 as u32));
					v276 = lda_u32(v195, v192);
					v277 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v276);
					sta_u32(add64(v277, splat64(424u64 as u64)), v192, splat(0u32 as u32));
					v280 = lda_u32(v195, v192);
					v281 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v280);
					sta_u32(add64(v281, splat64(428u64 as u64)), v192, splat(0u32 as u32));
					v284 = lda_u32(v195, v192);
					v285 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v284);
					sta_u32(add64(v285, splat64(432u64 as u64)), v192, splat(0u32 as u32));
					v288 = lda_u32(v195, v192);
					v289 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v288);
					sta_u32(add64(v289, splat64(436u64 as u64)), v192, splat(0u32 as u32));
					v292 = lda_u32(v195, v192);
					v293 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v292);
					sta_u32(add64(v293, splat64(440u64 as u64)), v192, splat(0u32 as u32));
					v296 = lda_u32(v195, v192);
					v297 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v296);
					sta_u32(add64(v297, splat64(444u64 as u64)), v192, splat(0u32 as u32));
					v300 = lda_u32(v195, v192);
					v301 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v300);
					sta_u32(add64(v301, splat64(448u64 as u64)), v192, splat(0u32 as u32));
					v304 = lda_u32(v195, v192);
					v305 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v304);
					sta_u32(add64(v305, splat64(452u64 as u64)), v192, splat(0u32 as u32));
					v308 = lda_u32(v195, v192);
					v309 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v308);
					sta_u32(add64(v309, splat64(456u64 as u64)), v192, splat(0u32 as u32));
					v312 = lda_u32(v195, v192);
					v313 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v312);
					sta_u32(add64(v313, splat64(460u64 as u64)), v192, splat(0u32 as u32));
					v316 = lda_u32(v195, v192);
					v317 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v316);
					sta_u32(add64(v317, splat64(464u64 as u64)), v192, splat(0u32 as u32));
					v320 = lda_u32(v195, v192);
					v321 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v320);
					sta_u32(add64(v321, splat64(468u64 as u64)), v192, splat(0u32 as u32));
					v324 = lda_u32(v195, v192);
					v325 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v324);
					v326 = (((v81 as u64)) as *const u64).read_unaligned();
					v327 = lda_u32(v195, v192);
					v328 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v326, v327);
					v330 = lda_u64(add64(v328, splat64(24u64 as u64)), v192);
					v331 = (l64(v325)[first(&v192)] as u64);
					v332 = (l64(v330)[first(&v192)] as u64);
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v331, v332);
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
		i6133db56c08ecc8d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v36, a0, a1, a2, v75, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_retract_write_items_inner`, called.
pub(super) unsafe fn i409cf8efb6c5a20c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
		ia3ade99626ba08a3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `k0_pass_place_items_n`, called.
pub(super) unsafe fn i40a50401bc304df2(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v5: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<4>;
	let mut v33: u32;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: u32;
	let mut v47: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	'b5: {
		v5 = k;
		v15 = (l64(a0)[first(&v5)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v5, v17);
		v19 = (l64(a3)[first(&v5)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v5, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v27 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v28 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, splat(v27 as u32));
			v29 = (((a2 as u64)) as *const u64).read_unaligned();
			v31 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v5, a0, splat(((v29 as u32)) as u32));
			v33 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v34 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, splat(v33 as u32));
			v36 = lda_u64(add64(v31, splat64(328u64 as u64)), v5);
			v37 = lo::<2, 4>(v36);
			v39 = lda_u64(add64(v28, splat64(320u64 as u64)), v5);
			v41 = ne64(v39, splat64(18446744073709551615u64 as u64));
			v42 = bic_r(v5, v41);
			v43 = any(&v42);
			if v43 {
				v53 = lda_u32(add64(v28, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v37)), R([vdupq_n_u32(0); 2]))), v42);
				v54 = bsl_r(v42, v53, splat(0u32 as u32));
				v47 = v54;
				break 'b5;
			} else {
				v47 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v45 = i36e66592074a9474(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v15, a1, a2, v19, a4, a5);
			v47 = splat(v45 as u32);
			break 'b5;
		}
	}
	return v47;
}

/// `live_row`, called.
pub(super) unsafe fn i40fe0b6c57641404(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v5: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v14: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 2]);
	(v8, v9, v10, v11) = (v0, splat(a1 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					'b9: {
						v23 = fla(cx.fp as u64 + 7424, 80);
						v24 = fla(cx.fp as u64 + 9984, 80);
						ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, a0, v9);
						v26 = fla(cx.fp as u64 + 22016, 80);
						cpy(at((cx.fp as u64 + 9984), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v19, 80);
						cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 9984), iota(0), 80), &v19, 80);
						v29 = i4adb9edd45d6bbfc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v19, splat64(a0 as u64), v23, a2);
						v30 = cne_r(v29, splat(4294967295u32 as u32));
						v31 = v30;
						v32 = and_r(v19, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i56c6c5838fdb2dd0(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v32, a0, a1, v29);
							v37 = bsl_r(v32, v36, v30);
							v40 = v37;
							break 'b9;
						} else {
							v40 = v30;
							break 'b9;
						}
					}
					v41 = v40;
					v42 = and_r(v19, v41);
					v43 = bsl_r(v42, v29, v10);
					v44 = orr_r(v11, v42);
					v45 = bic_r(v19, v44);
					v46 = fla(cx.fp as u64 + 7476, 80);
					v47 = ld_u32(((cx.fp as u64 + 7476)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11) = (v45, v48, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `merge_ranges`'s chunk of every lane.
pub(super) unsafe fn i4144fdd71e7f1c9f(cx: Cx) {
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
	i6e500f532b718e36(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ic_runs`, called.
#[inline]
pub(super) unsafe fn i41532665ed449ef5(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `wave_semi_scan_inner`, called.
pub(super) unsafe fn i415698d144aebf69(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
	let mut v42: u32;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v92: R<4>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v105: R<2>;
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
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v211: R<2>;
	let mut v231: R<4>;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v240: R<4>;
	let mut v241: u64;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v253: R<4>;
	let mut v254: u64;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v295: R<4>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v315: u32;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v383: R<4>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v338: R<2>;
	let mut v340: R<4>;
	let mut v345: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v351: bool;
	let mut v370: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v359: R<2>;
	let mut v361: R<4>;
	let mut v366: R<2>;
	v12 = k;
	v42 = 0u32;
	v57 = (l64(a3)[first(&v12)] as u64);
	v59 = eq64(a3, splat64(v57 as u64));
	v60 = bic_r(v12, v59);
	v61 = any(&v60);
	if v61 {
		v63 = (cx.fp as u64 + 7936);
		v64 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v66 = (cx.fp as u64 + 41984);
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v64 as u64) as *mut u8, 176); }
		{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v63 as u64) as *mut u8, 176); }
		v69 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
		v71 = ceq_r(v69, splat(4294967295u32 as u32));
		v72 = and_r(v12, v71);
		v73 = bic_r(v12, v72);
		v74 = any(&v73);
		if v74 {
			'b7: {
				v78 = (words2(v69)[first(&v73)] as u32);
				v79 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v73, a5, a3, v78);
				v81 = lda_u32(add64(a3, splat64(12u64 as u64)), v73);
				v86 = bsl_w(v73, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v69, v81), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v88 = lda_u32(add64(a3, splat64(16u64 as u64)), v73);
				v92 = bsl_w(v73, add64(splat64(a2 as u64), cat_w(mul_r(v69, v88), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v98 = mul64(cat_w(mul_r(v69, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v100 = bsl_w(v73, add64(splat64(a4 as u64), v98), splat64(a4 as u64));
				v102 = bsl_w(v73, add64(splat64(a5 as u64), v98), splat64(a5 as u64));
				v105 = add_r(mul_r(sub_r(splat(a27 as u32), v79), splat(8u32 as u32)), a28);
				v106 = lda_u32(a3, v73);
				v111 = lda_u32(add64(v100, mul64(cat_w(add_r(splat(0u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v73);
				v112 = cge_r(v105, v111);
				v113 = v112;
				v114 = bic_r(v73, v113);
				v115 = any(&v114);
				if v115 {
					v119 = lda_u32(add64(v102, splat64(360u64 as u64)), v114);
					v120 = cne_r(v119, splat(0u32 as u32));
					v121 = v120;
					v122 = bic_r(v114, v121);
					v124 = lda_u32(add64(v102, splat64(364u64 as u64)), v122);
					v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v112);
					v130 = v127;
					break 'b7;
				} else {
					v130 = v112;
					break 'b7;
				}
			}
			v131 = v130;
			v132 = and_r(v73, v131);
			v133 = orr_r(v72, v132);
			v134 = bic_r(v73, v133);
			v135 = any(&v134);
			if v135 {
				v138 = lda_u32(add64(v86, splat64(0u64 as u64)), v134);
				v139 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v63, v138);
				v141 = lda_u32(add64(v86, splat64(4u64 as u64)), v134);
				v142 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v63, v141);
				v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v134);
				v146 = lda_u32(add64(v139, splat64(496u64 as u64)), v134);
				v147 = add_r(splat(4u32 as u32), v146);
				v148 = lda_u32(v92, v134);
				(v151, v152, v153, v154, v155, v156, v157) = (v134, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v158 = any(&v151);
						if v158 {
							v165 = clt_r(v152, v144);
							v166 = and_r(v151, v165);
							v167 = any(&v166);
							if v167 {
								'b20: {
									v171 = lda_u32(add64(v142, splat64(324u64 as u64)), v166);
									v172 = bsl_r(v166, v171, v153);
									v177 = bsl_r(v166, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v172, v152), splat(3u32 as u32)))), v154);
									v180 = lda_u32(add64(v142, cat_w(v177, R([vdupq_n_u32(0); 2]))), v166);
									v183 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v180.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
									v184 = and_r(v166, v183);
									v185 = bic_r(v166, v184);
									v186 = bic_r(v185, v133);
									v187 = any(&v186);
									if v187 {
										v190 = (words2(v148)[first(&v186)] as u32);
										v191 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v186, v139, v142, v152, v190);
										v192 = v191;
										v193 = and_r(v186, v192);
										v194 = bic_r(v186, v192);
										v195 = and_r(v180, splat(268435455u32 as u32));
										v197 = bsl_r(v193, add_r(v155, v195), v155);
										v199 = bsl_r(v194, add_r(v156, v195), v156);
										v201 = bsl_r(v194, add_r(v157, splat(1u32 as u32)), v157);
										(v204, v205, v206) = (v197, v199, v201);
										break 'b20;
									} else {
										(v204, v205, v206) = (v155, v156, v157);
										break 'b20;
									}
								}
								v207 = bic_r(v166, v133);
								v208 = any(&v207);
								if v208 {
									v211 = bsl_r(v207, add_r(v152, splat(1u32 as u32)), v152);
									(v151, v152, v153, v154, v155, v156, v157) = (v207, v211, v172, v177, v204, v205, v206);
									continue 'l10;
								} else {
									(v160, v161, v162) = (v205, v204, v206);
									break 'b15;
								}
							} else {
								(v160, v161, v162) = (v156, v155, v157);
								break 'b15;
							}
						} else {
							(v160, v161, v162) = (v156, v155, v157);
							break 'b15;
						}
					}
					if v135 {
						'b25: {
							v215 = lda_u32(add64(v92, splat64(4u64 as u64)), v134);
							v217 = cne_r(v215, splat(0u32 as u32));
							v218 = bic_r(v134, v217);
							v219 = any(&v218);
							if v219 {
								v223 = lda_u32(add64(v86, splat64(16u64 as u64)), v218);
								v224 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v218, v63, v223);
								v226 = lda_u32(add64(v224, splat64(320u64 as u64)), v218);
								v227 = bsl_r(v218, v226, splat(0u32 as u32));
								v230 = v227;
								break 'b25;
							} else {
								v230 = splat(0u32 as u32);
								break 'b25;
							}
						}
						v231 = add64(v86, splat64(28u64 as u64));
						v232 = lda_u32(v231, v134);
						v233 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v63, v232);
						v235 = lda_u32(add64(v233, splat64(320u64 as u64)), v134);
						v236 = mul_r(splat(4u32 as u32), v147);
						v240 = cat_w(add_r(splat(384u32 as u32), mul_r(v236, add_r(v230, v160))), R([vdupq_n_u32(0); 2]));
						v241 = (l64(v102)[first(&v134)] as u64);
						v242 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v241, 4u32, v240);
						v244 = ceq_r(v242, R([vdupq_n_u32(0); 2]));
						v245 = and_r(v134, v244);
						v246 = orr_r(v133, v245);
						v247 = bic_r(v134, v246);
						v248 = any(&v247);
						if v248 {
							v253 = cat_w(add_r(splat(384u32 as u32), mul_r(v236, add_r(v235, v161))), R([vdupq_n_u32(0); 2]));
							v254 = (l64(v102)[first(&v247)] as u64);
							v255 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v247, v254, 7u32, v253);
							v257 = ceq_r(v255, R([vdupq_n_u32(0); 2]));
							v258 = and_r(v247, v257);
							v259 = orr_r(v246, v258);
							v260 = bic_r(v247, v259);
							v261 = any(&v260);
							if v261 {
								v265 = lda_u32(add64(v86, splat64(16u64 as u64)), v260);
								v266 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v260, v63, v265);
								v267 = lda_u32(v231, v260);
								v268 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v260, v63, v267);
								v270 = lda_u32(add64(v86, splat64(24u64 as u64)), v260);
								v271 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v260, v63, v270);
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283) = (v260, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), v235, splat(v42 as u32), splat(v42 as u32), v230);
								'l30: loop {
									'b35: {
										v284 = any(&v274);
										if v284 {
											v290 = clt_r(v275, v144);
											v291 = and_r(v274, v290);
											v292 = any(&v291);
											if v292 {
												'b42: {
													v295 = add64(v142, splat64(324u64 as u64));
													v296 = lda_u32(v295, v291);
													v297 = bsl_r(v291, v296, v276);
													v302 = bsl_r(v291, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v297, v275), splat(3u32 as u32)))), v277);
													v305 = lda_u32(add64(v142, cat_w(v302, R([vdupq_n_u32(0); 2]))), v291);
													v308 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v305.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
													v309 = and_r(v291, v308);
													v310 = bic_r(v291, v309);
													v311 = bic_r(v310, v259);
													v312 = any(&v311);
													if v312 {
														'b43: {
															v315 = (words2(v148)[first(&v311)] as u32);
															v316 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v311, v139, v142, v275, v315);
															v317 = v316;
															v318 = and_r(v311, v317);
															v319 = bic_r(v311, v317);
															v320 = any(&v318);
															if v320 {
																v332 = lda_u32(v295, v318);
																v333 = bsl_r(v318, v332, v278);
																v338 = bsl_r(v318, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v333, v275), splat(3u32 as u32)))), v279);
																v340 = add64(v142, cat_w(v338, R([vdupq_n_u32(0); 2])));
																sta_u32(v340, v318, orr_r(splat(805306368u32 as u32), v280));
																v345 = bsl_r(v318, add_r(v280, and_r(v305, splat(268435455u32 as u32))), v280);
																(v348, v349, v350) = (v333, v338, v345);
																break 'b43;
															} else {
																(v348, v349, v350) = (v278, v279, v280);
																break 'b43;
															}
														}
														v351 = any(&v319);
														if v351 {
															v353 = lda_u32(v295, v319);
															v354 = bsl_r(v319, v353, v281);
															v359 = bsl_r(v319, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v354, v275), splat(3u32 as u32)))), v282);
															v361 = add64(v142, cat_w(v359, R([vdupq_n_u32(0); 2])));
															sta_u32(v361, v319, orr_r(splat(805306368u32 as u32), v283));
															v366 = bsl_r(v319, add_r(v283, and_r(v305, splat(268435455u32 as u32))), v283);
															(v323, v324, v325, v326, v327, v328) = (v348, v349, v350, v354, v359, v366);
															break 'b42;
														} else {
															(v323, v324, v325, v326, v327, v328) = (v348, v349, v350, v281, v282, v283);
															break 'b42;
														}
													} else {
														(v323, v324, v325, v326, v327, v328) = (v278, v279, v280, v281, v282, v283);
														break 'b42;
													}
												}
												v329 = bic_r(v291, v259);
												v330 = any(&v329);
												if v330 {
													v370 = bsl_r(v329, add_r(v275, splat(1u32 as u32)), v275);
													(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283) = (v329, v370, v297, v302, v323, v324, v325, v326, v327, v328);
													continue 'l30;
												} else {
													(v286, v287) = (v328, v325);
													break 'b35;
												}
											} else {
												(v286, v287) = (v283, v280);
												break 'b35;
											}
										} else {
											(v286, v287) = (v283, v280);
											break 'b35;
										}
									}
									if v261 {
										sta_u32(add64(v266, splat64(320u64 as u64)), v260, v286);
										sta_u32(add64(v266, splat64(324u64 as u64)), v260, v147);
										sta_u32(add64(v268, splat64(320u64 as u64)), v260, v287);
										sta_u32(add64(v268, splat64(324u64 as u64)), v260, v147);
										v381 = add64(v271, splat64(336u64 as u64));
										v382 = cat_w(v162, R([vdupq_n_u32(0); 2]));
										v383 = lda_u64(v381, v260);
										sta_u64(v381, v260, add64(v383, v382));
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
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i96a6783504a53964(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v12, a0, a1, a2, v57, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_seed_seed_items`'s chunk of every lane.
pub(super) unsafe fn i41a5ca550ee58d8d(cx: Cx) {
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
	i5d55bea51ae0a650(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_hash_items_n`, called.
pub(super) unsafe fn i4220bb25c7159b4f(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v36: u32;
	'b3: {
		v3 = k;
		v10 = (l64(a0)[first(&v3)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v3, v12);
		v14 = (l64(a3)[first(&v3)] as u64);
		v16 = eq64(a3, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v23 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, splat(v22 as u32));
			v24 = (((a2 as u64)) as *const u64).read_unaligned();
			v26 = add64(v23, splat64(((v24 as u64)) as u64));
			v28 = lda_u32(add64(v26, splat64(336u64 as u64)), v3);
			v30 = lda_u32(add64(v26, splat64(332u64 as u64)), v3);
			v32 = clt_r(v28, v30);
			v33 = bic_r(v3, v32);
			v34 = bsl_r(v33, v30, v28);
			v38 = v34;
			break 'b3;
		} else {
			v36 = i4708ef3adaf0928f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v10, a1, a2, v14, a4, a5);
			v38 = splat(v36 as u32);
			break 'b3;
		}
	}
	return v38;
}

/// `consolidate_enckeys_inner`, called.
pub(super) unsafe fn i425f26cdfa8e735f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<4>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v161: R<4>;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v183: R<4>;
	let mut v187: R<4>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73216);
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 208);
				v107 = fla(cx.fp as u64 + 26624, 208);
				ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 75776, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v94, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v94, 208);
				v112 = fla(cx.fp as u64 + 33280, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20172, 208);
				v117 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v118 = fla(cx.fp as u64 + 35328, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v94, 64);
				v134 = (((v113 as u64)) as *const u32).read_unaligned();
				v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v134);
				v136 = fla(cx.fp as u64 + 37632, 104);
				v138 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v138);
				v140 = fla(cx.fp as u64 + 56320, 64);
				cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v94, 64);
				v142 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v94);
				v145 = fla(cx.fp as u64 + 40960, 104);
				v147 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
				v148 = bic_r(v94, v147);
				v149 = (l64(v106)[first(&v94)] as u64);
				v151 = eq64(v106, splat64(v149 as u64));
				v152 = bic_r(v94, v151);
				v153 = orr_r(v148, v152);
				v154 = any(&v153);
				if v154 {
					i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, splat64(v139 as u64), v106, v144);
					v157 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v139, v149, v144);
					v161 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v94, 104);
				v165 = fla(cx.fp as u64 + 44288, 352);
				v166 = (l64(v112)[first(&v94)] as u64);
				v168 = eq64(v112, splat64(v166 as u64));
				v169 = bic_r(v94, v168);
				v170 = orr_r(v152, v169);
				v172 = splat(if ((v135 == v135)) { u32::MAX } else { 0 });
				v173 = bic_r(v94, v172);
				v174 = orr_r(v170, v173);
				v175 = (l64(v136)[first(&v94)] as u64);
				v177 = eq64(v136, splat64(v175 as u64));
				v178 = bic_r(v94, v177);
				v179 = orr_r(v174, v178);
				v180 = any(&v179);
				if v180 {
					i2dadc20eebcbb797(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, splat64(v135 as u64), v136);
					v183 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v94, 352);
					break 'b19;
				} else {
					i4b2fd6d3d94f708c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v149, v166, v135, v175);
					v187 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v94, 352);
					break 'b19;
				}
			}
			ie42b4c820dc005b7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v165, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_level`, called.
pub(super) unsafe fn i429e708e847049f2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v12: R<2>;
	let mut v16: u32;
	let mut v19: i64;
	let mut v32: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v130: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v132: R<4>;
	let mut v141: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v133: R<4>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v431: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v297: R<4>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<4>;
	let mut v338: R<2>;
	let mut v343: R<2>;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<4>;
	let mut v351: R<4>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v366: R<4>;
	let mut v367: R<4>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v378: R<4>;
	let mut v380: R<2>;
	let mut v385: R<2>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v392: R<4>;
	let mut v393: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v399: bool;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	'b4: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v19 = 0i64;
		v32 = false;
		v33 = 0u64;
		v34 = (l64(a0)[first(&v5)] as u64);
		v36 = eq64(a0, splat64(v34 as u64));
		v37 = bic_r(v5, v36);
		v38 = (l64(a1)[first(&v5)] as u64);
		v40 = eq64(a1, splat64(v38 as u64));
		v41 = bic_r(v5, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a2)[first(&v5)] as u64);
		v45 = eq64(a2, splat64(v43 as u64));
		v46 = bic_r(v5, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a3)[first(&v5)] as u64);
		v50 = eq64(a3, splat64(v48 as u64));
		v51 = bic_r(v5, v50);
		v52 = orr_r(v47, v51);
		v53 = (l64(a4)[first(&v5)] as u64);
		v55 = eq64(a4, splat64(v53 as u64));
		v56 = bic_r(v5, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			v60 = add64(a4, splat64(324u64 as u64));
			v61 = lda_u32(v60, v5);
			v68 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v5);
			v70 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
			v75 = lda_u32(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 2]))), v5);
			v79 = lda_u32(add64(a1, cat_w(add_r(v75, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v5);
			v80 = fla(cx.fp as u64 + 8704, 256);
			v81 = fla(cx.fp as u64 + 35840, 256);
			cpy(at((cx.fp as u64 + 35840), iota(0), 256), l64(a0), &v5, 176);
			v83 = fla(cx.fp as u64 + 36016, 256);
			{ let i = words2(iota(0)); stj_u64(v5, a1, |j| (((cx.fp as u64 + 36016)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v85 = fla(cx.fp as u64 + 36024, 256);
			{ let i = words2(iota(0)); stj_u64(v5, a2, |j| (((cx.fp as u64 + 36024)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v87 = fla(cx.fp as u64 + 36032, 256);
			{ let i = words2(iota(0)); stj_u64(v5, a4, |j| (((cx.fp as u64 + 36032)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v89 = fla(cx.fp as u64 + 36040, 256);
			{ let i = words2(iota(0)); stj_u32(v5, a5, |j| (((cx.fp as u64 + 36040)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			cpy(at((cx.fp as u64 + 35840).wrapping_add(208u64), iota(0), 256), l64(a3), &v5, 48);
			v93 = fla(cx.fp as u64 + 44032, 256);
			cpy(at((cx.fp as u64 + 44032), iota(0), 256), at((cx.fp as u64 + 35840), iota(0), 256), &v5, 256);
			v95 = fla(cx.fp as u64 + 16896, 256);
			cpy(at((cx.fp as u64 + 16896), iota(0), 256), at((cx.fp as u64 + 44032), iota(0), 256), &v5, 256);
			cpy(at((cx.fp as u64 + 8704), iota(0), 256), at((cx.fp as u64 + 16896), iota(0), 256), &v5, 256);
			(v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129) = (v5, splat(0u32 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), v12, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v33 as u64), splat(v16 as u32), splat64(v19 as u64), splat64(v33 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v130 = any(&v103);
					if v130 {
						v136 = clt_r(v104, v79);
						v137 = and_r(v103, v136);
						v138 = any(&v137);
						if v138 {
							'b14: {
								v141 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v137, a1, v68, v104);
								v143 = add64(a1, cat_w(v141, R([vdupq_n_u32(0); 2])));
								v144 = lda_u32(v143, v137);
								v145 = bsl_r(v137, v144, v105);
								v146 = ceq_r(v145, splat(6u32 as u32));
								v149 = bsl_r(v137, orr_r(v146, ceq_r(v145, splat(8u32 as u32))), v106);
								v150 = v149;
								v151 = and_r(v137, v150);
								v152 = orr_r(v107, v151);
								v153 = bic_r(v137, v152);
								v154 = any(&v153);
								if v154 {
									'b15: {
										v159 = add64(a1, cat_w(add_r(v141, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
										v160 = lda_u32(v159, v153);
										v161 = bsl_r(v153, v160, v108);
										v162 = ceq_r(v161, splat(4294967295u32 as u32));
										v163 = v162;
										v164 = bic_r(v153, v163);
										v165 = any(&v164);
										if v165 {
											v194 = lda_u32(add64(a1, cat_w(add_r(v141, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v164);
											v196 = bsl_r(v164, and_r(v194, splat(255u32 as u32)), v109);
											v198 = bsl_r(v164, cne_r(v196, splat(255u32 as u32)), v162);
											(v201, v202) = (v198, v196);
											break 'b15;
										} else {
											(v201, v202) = (v162, v109);
											break 'b15;
										}
									}
									'b20: {
										v203 = v201;
										v204 = bic_r(v153, v203);
										v205 = any(&v204);
										if v205 {
											v207 = lda_u32(v143, v204);
											v208 = bsl_r(v204, v207, v110);
											v210 = bsl_r(v204, ceq_r(v208, splat(7u32 as u32)), v201);
											(v213, v214) = (v210, v208);
											break 'b20;
										} else {
											(v213, v214) = (v201, v110);
											break 'b20;
										}
									}
									v215 = v213;
									v216 = and_r(v153, v215);
									v217 = bic_r(v153, v216);
									v218 = any(&v217);
									if v218 {
										'b25: {
											v223 = lda_u32(add64(a1, cat_w(add_r(v141, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v217);
											v224 = bsl_r(v217, v223, v111);
											v225 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v217, a2, v224);
											v226 = ceq_r(v225, splat(4294967295u32 as u32));
											v227 = v226;
											v228 = bic_r(v217, v227);
											v229 = any(&v228);
											if v229 {
												v238 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v228);
												v239 = bsl_r(v228, v238, v112);
												v241 = bsl_r(v228, ceq_r(v239, splat(4294967295u32 as u32)), v226);
												(v244, v245) = (v241, v239);
												break 'b25;
											} else {
												(v244, v245) = (v226, v112);
												break 'b25;
											}
										}
										'b28: {
											v246 = v244;
											v247 = bic_r(v217, v246);
											v248 = any(&v247);
											if v248 {
												v256 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v247);
												v257 = bsl_r(v247, v256, v113);
												v259 = lda_u32(add64(a2, splat64(324u64 as u64)), v247);
												v265 = lda_u32(add64(a2, cat_w(add_r(add_r(v259, mul_r(splat(128u32 as u32), v257)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v247);
												v267 = bsl_r(v247, cne_r(v265, splat(0u32 as u32)), v114);
												v269 = bsl_r(v247, ceq_r(v267, R([vdupq_n_u32(0); 2])), v244);
												(v272, v273, v274) = (v269, v257, v267);
												break 'b28;
											} else {
												(v272, v273, v274) = (v244, v113, v114);
												break 'b28;
											}
										}
										v275 = v272;
										v276 = and_r(v217, v275);
										v277 = orr_r(v216, v276);
										v278 = bic_r(v217, v152);
										v279 = bic_r(v278, v277);
										v280 = any(&v279);
										if v280 {
											'b33: {
												v282 = lda_u32(v159, v279);
												v283 = bsl_r(v279, v282, v115);
												v284 = add_r(splat(4u32 as u32), v283);
												v285 = lda_u32(v60, v279);
												v286 = bsl_r(v279, v285, v116);
												v291 = bsl_r(v279, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v286, a5), v284))), v117);
												v294 = lda_u32(add64(a4, cat_w(v291, R([vdupq_n_u32(0); 2]))), v279);
												v297 = add64(a1, cat_w(add_r(v141, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
												v298 = lda_u32(v297, v279);
												v301 = bsl_r(v279, and_r(R(core::array::from_fn(|r| vshlq_u32(v298.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v118);
												v303 = ceq_r(v301, splat(2u32 as u32));
												v304 = and_r(v279, v303);
												v305 = bic_r(v279, v303);
												v306 = any(&v304);
												if v306 {
													v309 = i0a3ab903eff28b43(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v304, a2, a3, v225);
													v310 = bsl_r(v304, v309, v119);
													v313 = v310;
													break 'b33;
												} else {
													v313 = v119;
													break 'b33;
												}
											}
											'b36: {
												v314 = bsl_r(v305, splat(4294967295u32 as u32), v313);
												v315 = ceq_r(v314, splat(4294967295u32 as u32));
												v318 = and_r(v315, cne_r(and_r(v294, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v319 = v318;
												v320 = and_r(v279, v319);
												v321 = any(&v320);
												if v321 {
													v323 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v320, a2, a3, v225);
													v325 = bsl_r(v320, cne_r(v323, splat(4294967295u32 as u32)), v318);
													v328 = v325;
													break 'b36;
												} else {
													v328 = v318;
													break 'b36;
												}
											}
											'b39: {
												v329 = v328;
												v330 = and_r(v279, v329);
												v331 = bic_r(v279, v329);
												v332 = any(&v330);
												if v332 {
													v334 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a2, a3, v225);
													v335 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a2, a3, v225);
													v336 = lda_u64(a3, v330);
													v338 = lda_u32(add64(a3, splat64(24u64 as u64)), v330);
													v343 = lda_u32(add64(v336, mul64(cat_w(add_r(v338, v335), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v330);
													v344 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v330, a0, v343);
													v345 = bsl_w(v330, v344, v120);
													v347 = lda_u32(add64(v345, splat64(344u64 as u64)), v330);
													v348 = bsl_r(v330, v347, v121);
													v350 = i6eb1a00775c1b1a0(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a0, a3, v334, v294, sub_r(v348, splat(1u32 as u32)));
													v351 = bsl_w(v330, v350, v122);
													(v354, v355, v356) = (v351, v345, v348);
													break 'b39;
												} else {
													(v354, v355, v356) = (v122, v120, v121);
													break 'b39;
												}
											}
											'b44: {
												v357 = any(&v331);
												if v357 {
													'b45: {
														v360 = cne_r(v314, splat(4294967295u32 as u32));
														v361 = and_r(v331, v360);
														v362 = bic_r(v331, v360);
														v363 = any(&v361);
														if v363 {
															v378 = lda_u64(a3, v361);
															v380 = lda_u32(add64(a3, splat64(24u64 as u64)), v361);
															v385 = lda_u32(add64(v378, mul64(cat_w(add_r(v380, v314), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v361);
															v386 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v361, a0, v385);
															v387 = bsl_w(v361, v386, v123);
															v389 = lda_u32(add64(v387, splat64(344u64 as u64)), v361);
															v390 = bsl_r(v361, v389, v124);
															v392 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v361, v387, v294, sub_r(v390, splat(1u32 as u32)));
															v393 = bsl_w(v361, v392, v354);
															(v396, v397, v398) = (v393, v387, v390);
															break 'b45;
														} else {
															(v396, v397, v398) = (v354, v123, v124);
															break 'b45;
														}
													}
													v399 = any(&v362);
													if v399 {
														v401 = lda_u32(v297, v362);
														v404 = bsl_r(v362, and_r(R(core::array::from_fn(|r| vshlq_u32(v401.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v125);
														v405 = lda_u32(v60, v362);
														v406 = bsl_r(v362, v405, v126);
														v411 = bsl_r(v362, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v406, a5), splat(2u32 as u32)))), v127);
														v414 = lda_u32(add64(a4, cat_w(v411, R([vdupq_n_u32(0); 2]))), v362);
														v416 = id03f18c1142af2b3(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v362, v80, v225, v404, v414);
														v423 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v362);
														v424 = bsl_r(v362, v423, v128);
														v426 = i19dd36c2aed36a67(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v362, a0, v416, v294, sub_r(v424, splat(1u32 as u32)));
														v427 = bsl_w(v362, v426, v396);
														(v366, v367, v368, v369, v370, v371, v372) = (v427, v397, v398, v404, v406, v411, v424);
														break 'b44;
													} else {
														(v366, v367, v368, v369, v370, v371, v372) = (v396, v397, v398, v125, v126, v127, v128);
														break 'b44;
													}
												} else {
													(v366, v367, v368, v369, v370, v371, v372) = (v354, v123, v124, v125, v126, v127, v128);
													break 'b44;
												}
											}
											v374 = lt64s(v129, v366);
											v375 = and_r(v279, v374);
											v376 = bsl_w(v375, v366, v129);
											(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v224, v245, v273, v274, v283, v286, v291, v301, v314, v355, v356, v366, v367, v368, v369, v370, v371, v372, v376);
											break 'b14;
										} else {
											(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v224, v245, v273, v274, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
											break 'b14;
										}
									} else {
										(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
										break 'b14;
									}
								} else {
									(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
									break 'b14;
								}
							}
							if v154 {
								v431 = bsl_r(v153, add_r(v104, splat(1u32 as u32)), v104);
								(v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129) = (v153, v431, v145, v149, v152, v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189);
								continue 'l3;
							} else {
								v132 = v189;
								break 'b9;
							}
						} else {
							v132 = v129;
							break 'b9;
						}
					} else {
						v132 = v129;
						break 'b9;
					}
				}
				v133 = add64(v132, splat64((1i64 as i64) as u64));
				v101 = v133;
				break 'b4;
			}
		} else {
			v99 = i9154531e57067b69(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v34, v38, v43, v48, v53, a5);
			v101 = v99;
			break 'b4;
		}
	}
	return v101;
}

/// `merge_encwords_items_n`, called.
pub(super) unsafe fn i42f89c155a55305a(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v66: u32;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v90: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i5f2bca0c2161aa43(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				} else {
					i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
			cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla(cx.fp as u64 + 25188, 104);
				v104 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
				v106 = cne_r(v104, splat(0u32 as u32));
				v107 = and_r(v100, v106);
				v108 = bic_r(v100, v106);
				v109 = ld_u64(((cx.fp as u64 + 25088)) as *const u8, iota(0), 104);
				v110 = fla(cx.fp as u64 + 25148, 104);
				v111 = ld_u32(((cx.fp as u64 + 25148)) as *const u8, iota(0), 104);
				v115 = lda_u32(add64(v109, cat_w(add_r(v111, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
				v117 = bsl_r(v100, bsl_r(v108, splat(0u32 as u32), v115), splat(0u32 as u32));
				v29 = v117;
				break 'b5;
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i52016036c37416b5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `wave_join_write_items`'s chunk of every lane.
pub(super) unsafe fn i43342acce963e271(cx: Cx) {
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
	i30e33613819e2ab0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_get`, called.
pub(super) unsafe fn i43a07b67cb6eb116(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `member_kills`, called.
pub(super) unsafe fn i43b3f2d657594e52(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: bool;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v17: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = id0fd7c0fd1185a36(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1, a3);
			v12 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v10.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
			v17 = v12;
			break 'b3;
		} else {
			v14 = i4831fa2f42e61f88(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a2, a3);
			v15 = and_r(v14, splat(1));
			v17 = v15;
			break 'b3;
		}
	}
	return cne_r(v17, R([vdupq_n_u32(0); 2]));
}

/// `wave_retract_scan`'s chunk of every lane.
pub(super) unsafe fn i43e38da6167198f0(cx: Cx) {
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
	i2ec6d55ff13271bc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_ends_here`, called.
pub(super) unsafe fn i440bdfa0b58b7f57(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v39: R<2>;
	'b3: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = lda_u32(add64(a1, splat64(324u64 as u64)), v1);
			v30 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v23, a2), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
			v31 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v30, splat(a3 as u32));
			v34 = lda_u32(add64(a0, cat_w(v31, R([vdupq_n_u32(0); 2]))), v1);
			v35 = ceq_r(v34, splat(6u32 as u32));
			v37 = orr_r(v35, ceq_r(v34, splat(8u32 as u32)));
			v41 = v37;
			break 'b3;
		} else {
			v39 = i44c8b7749dbb4dc5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2, a3);
			v41 = v39;
			break 'b3;
		}
	}
	return v41;
}

/// `consolidate_count_items`'s chunk of every lane.
pub(super) unsafe fn i440e94eb4d03cafd(cx: Cx) {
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
	ida665d12cf7ba300(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_encsum_inner`, called.
pub(super) unsafe fn i442444b5e2e30064(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: u64;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v145: R<4>;
	let mut v149: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<4>;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v186: u64;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<4>;
	let mut v208: R<4>;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 73216);
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words2(v54)[first(&v58)] as u32);
				v64 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(8u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v58);
				v97 = cge_r(v90, v96);
				v98 = v97;
				v99 = bic_r(v58, v98);
				v100 = any(&v99);
				if v100 {
					v104 = lda_u32(add64(v87, splat64(360u64 as u64)), v99);
					v105 = cne_r(v104, splat(0u32 as u32));
					v106 = v105;
					v107 = bic_r(v99, v106);
					v109 = lda_u32(add64(v87, splat64(364u64 as u64)), v107);
					v112 = bsl_r(v99, orr_r(v105, cne_r(v109, splat(0u32 as u32))), v97);
					v115 = v112;
					break 'b7;
				} else {
					v115 = v97;
					break 'b7;
				}
			}
			v116 = v115;
			v117 = and_r(v58, v116);
			v118 = orr_r(v57, v117);
			v119 = bic_r(v58, v118);
			v120 = any(&v119);
			if v120 {
				'b12: {
					v122 = fla(cx.fp as u64 + 19968, 208);
					v123 = fla(cx.fp as u64 + 26624, 208);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 75776, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v119, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v119, 208);
					v130 = fla(cx.fp as u64 + 33280, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20172, 208);
					v135 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v136 = fla(cx.fp as u64 + 35328, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v119, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v119, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v119, 64);
					v153 = lda_u32(v131, v119);
					v154 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v153);
					v155 = fla(cx.fp as u64 + 37632, 104);
					v157 = lda_u32(add64(v71, splat64(12u64 as u64)), v119);
					v158 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v157);
					v159 = fla(cx.fp as u64 + 56320, 64);
					cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v119, 64);
					v161 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v163 = lda_u32(add64(v161, splat64(4u64 as u64)), v119);
					v164 = fla(cx.fp as u64 + 40960, 104);
					v165 = (l64(v158)[first(&v119)] as u64);
					v167 = eq64(v158, splat64(v165 as u64));
					v168 = bic_r(v119, v167);
					v169 = (l64(v122)[first(&v119)] as u64);
					v171 = eq64(v122, splat64(v169 as u64));
					v172 = bic_r(v119, v171);
					v173 = orr_r(v168, v172);
					v174 = any(&v173);
					if v174 {
						i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v158, v122, v163);
						v177 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v119, 104);
						break 'b15;
					} else {
						i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v165, v169, v163);
						v181 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v119, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v119, 104);
					v185 = fla(cx.fp as u64 + 44288, 352);
					v186 = (l64(v130)[first(&v119)] as u64);
					v188 = eq64(v130, splat64(v186 as u64));
					v189 = bic_r(v119, v188);
					v190 = orr_r(v172, v189);
					v191 = (l64(v154)[first(&v119)] as u64);
					v193 = eq64(v154, splat64(v191 as u64));
					v194 = bic_r(v119, v193);
					v195 = orr_r(v190, v194);
					v196 = (l64(v155)[first(&v119)] as u64);
					v198 = eq64(v155, splat64(v196 as u64));
					v199 = bic_r(v119, v198);
					v200 = orr_r(v195, v199);
					v201 = any(&v200);
					if v201 {
						i2dadc20eebcbb797(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v122, v130, v154, v155);
						v204 = fla(cx.fp as u64 + 87552, 352);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v119, 352);
						break 'b18;
					} else {
						i4b2fd6d3d94f708c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v169, v186, v191, v196);
						v208 = fla(cx.fp as u64 + 87552, 352);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v119, 352);
						break 'b18;
					}
				}
				i801b1abc577687a6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v185, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i54570cb1aaeec98a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `enc_b`, called.
pub(super) unsafe fn i4456a3b5a32563f7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: bool) -> R<4> {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v10: u32;
	let mut v12: bool;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v21: R<4>;
	'b3: {
		v1 = k;
		v8 = (((a1 as u64)) as *const u32).read_unaligned();
		v10 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if a3 {
			v12 = (v8 == 0u32);
			v15 = v12;
			break 'b3;
		} else {
			v15 = a3;
			break 'b3;
		}
	}
	'b6: {
		if v15 {
			v18 = i6b4efcad0fc6ec8d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, a0, add_r(splat(v10 as u32), a2), 0u32);
			v21 = v18;
			break 'b6;
		} else {
			v21 = splat64((0i64 as i64) as u64);
			break 'b6;
		}
	}
	return v21;
}

/// `runs_net_at`, called.
pub(super) unsafe fn i448849481e07b5be(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i608a6bcb7616946d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `clif_f16_parent_step`, called.
pub(super) unsafe fn i44aa9fca68e7f38a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	'b5: {
		v4 = k;
		v12 = (l64(a0)[first(&v4)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v4, v14);
		v16 = (l64(a1)[first(&v4)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v4)] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v29 = ceq_r(a3, splat(0u32 as u32));
			v30 = and_r(v4, v29);
			v31 = (4294967295u32 as u64);
			v32 = bic_r(v4, v30);
			v33 = any(&v32);
			if v33 {
				v39 = sub_r(a3, splat(1u32 as u32));
				v40 = id7c7493e0227625b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v32, a0, a1, a2, 0u32, v39);
				v43 = eq64(and_r(v40, splat64(1u64 as u64)), splat64(0u64 as u64));
				v44 = and_r(v32, v43);
				v46 = bsl_w(v44, cat_w(v39, R([vdupq_n_u32(0); 2])), splat64(v31 as u64));
				v47 = orr_r(v30, v44);
				v48 = bic_r(v32, v47);
				v49 = any(&v48);
				if v49 {
					v53 = lo::<2, 4>(shr64(v40, (2u64 as u32) % 64));
					v56 = cge_r(sub_r(v53, splat(1u32 as u32)), a3);
					v57 = and_r(v48, v56);
					v58 = bsl_w(v57, splat64(v31 as u64), v46);
					v59 = orr_r(v47, v57);
					v60 = bic_r(v48, v59);
					v61 = any(&v60);
					if v61 {
						v64 = sub_r(a3, v53);
						v67 = ne64(and_r(v40, splat64(2u64 as u64)), splat64(0u64 as u64));
						v68 = and_r(v60, v67);
						v69 = cat_w(v64, R([vdupq_n_u32(0); 2]));
						v70 = bsl_w(v68, v69, v58);
						v71 = orr_r(v59, v68);
						v72 = bic_r(v60, v71);
						v74 = ceq_r(v64, splat(0u32 as u32));
						v75 = and_r(v72, v74);
						v76 = bsl_w(v75, splat64(v31 as u64), v70);
						v77 = orr_r(v71, v75);
						v78 = bic_r(v72, v77);
						v81 = bsl_w(v78, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v69), v76);
						v37 = v81;
						break 'b5;
					} else {
						v37 = v58;
						break 'b5;
					}
				} else {
					v37 = v46;
					break 'b5;
				}
			} else {
				v37 = splat64(v31 as u64);
				break 'b5;
			}
		} else {
			v35 = i944fa7b9bee3562a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v12, v16, v21, a3);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `wv_ends_here`, called.
pub(super) unsafe fn i44c8b7749dbb4dc5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
	v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

