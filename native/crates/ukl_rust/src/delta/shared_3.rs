//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_raw`, called.
pub(super) unsafe fn i0567b101fde3b9c6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v8: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0i64;
		v20 = (l64(a0)[first(&v0)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = (l64(a1)[first(&v0)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = lda_u32(a1, v0);
				v33 = ceq_r(v31, splat(0u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v42 = lda_u32(add64(a1, splat64(16u64 as u64)), v34);
					v43 = add_r(v42, a2);
					v45 = lda_u32(add64(a1, splat64(4u64 as u64)), v34);
					v46 = iad5b6de3ce349c22(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v34, a0, v43, v45);
					(v49, v50) = (v34, v46);
					break 'b6;
				} else {
					(v49, v50) = (v4, splat64(v8 as u64));
					break 'b6;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = lda_u32(a1, v51);
					v56 = ceq_r(v54, splat(1u32 as u32));
					v57 = and_r(v51, v56);
					v58 = any(&v57);
					if v58 {
						v61 = add64(a1, splat64(12u64 as u64));
						v62 = lda_u32(v61, v57);
						v63 = id3a181562643f4ba(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v57, a0, v62, a2);
						v65 = lda_u64(add64(a0, splat64(216u64 as u64)), v57);
						v66 = lda_u32(v61, v57);
						v67 = i110ea30c6984e83b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v57, v65, v66);
						v68 = iad5b6de3ce349c22(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v57, a0, v63, v67);
						v69 = bsl_w(v57, v68, v50);
						v70 = orr_r(v49, v57);
						(v73, v74) = (v70, v69);
						break 'b11;
					} else {
						(v73, v74) = (v49, v50);
						break 'b11;
					}
				}
				v75 = bic_r(v51, v73);
				v76 = any(&v75);
				if v76 {
					'b16: {
						v78 = lda_u32(a1, v75);
						v80 = ceq_r(v78, splat(2u32 as u32));
						v81 = and_r(v75, v80);
						v82 = any(&v81);
						if v82 {
							v86 = lda_u32(add64(a1, splat64(12u64 as u64)), v81);
							v87 = id3a181562643f4ba(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v81, a0, v86, a2);
							v89 = bsl_w(v81, cat_w(v87, R([vdupq_n_u32(0); 2])), v74);
							v90 = orr_r(v73, v81);
							(v93, v94) = (v90, v89);
							break 'b16;
						} else {
							(v93, v94) = (v73, v74);
							break 'b16;
						}
					}
					v95 = bic_r(v75, v93);
					v96 = any(&v95);
					if v96 {
						'b21: {
							v98 = lda_u32(a1, v95);
							v100 = ceq_r(v98, splat(3u32 as u32));
							v101 = and_r(v95, v100);
							v102 = any(&v101);
							if v102 {
								v106 = lda_u64(add64(a0, splat64(248u64 as u64)), v101);
								v108 = lda_u32(add64(a0, splat64(304u64 as u64)), v101);
								v110 = lda_u32(add64(a1, splat64(12u64 as u64)), v101);
								v112 = lda_u32(add64(a0, splat64(312u64 as u64)), v101);
								v119 = lda_u64(add64(v106, cat_w(add_r(v108, mul_r(splat(8u32 as u32), add_r(mul_r(v110, v112), a2))), R([vdupq_n_u32(0); 2]))), v101);
								v120 = bsl_w(v101, v119, v94);
								v121 = orr_r(v93, v101);
								(v124, v125) = (v121, v120);
								break 'b21;
							} else {
								(v124, v125) = (v93, v94);
								break 'b21;
							}
						}
						v126 = bic_r(v95, v124);
						v127 = any(&v126);
						if v127 {
							v130 = lda_u64(add64(a0, splat64(248u64 as u64)), v126);
							v132 = lda_u32(add64(a0, splat64(300u64 as u64)), v126);
							v134 = lda_u32(add64(a1, splat64(12u64 as u64)), v126);
							v136 = lda_u32(add64(a0, splat64(312u64 as u64)), v126);
							v144 = lda_u32(add64(v130, cat_w(add_r(v132, mul_r(splat(4u32 as u32), add_r(mul_r(v134, add_r(v136, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 2]))), v126);
							v146 = bsl_w(v126, cat_w(v144, R([vdupq_n_u32(0); 2])), v125);
							v39 = v146;
							break 'b5;
						} else {
							v39 = v125;
							break 'b5;
						}
					} else {
						v39 = v94;
						break 'b5;
					}
				} else {
					v39 = v74;
					break 'b5;
				}
			} else {
				v39 = v50;
				break 'b5;
			}
		} else {
			v37 = i2e5891f788a43a9d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v20, v24, a2);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `house_header_inner`, called.
pub(super) unsafe fn i057baa511ea57c87(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v116: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v165: u64;
	let mut v166: u64;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v231: R<2>;
	let mut v232: R<4>;
	let mut v235: R<2>;
	let mut v236: R<4>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v275: R<2>;
	let mut v276: R<4>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v283: R<2>;
	let mut v284: R<4>;
	let mut v287: R<2>;
	let mut v288: R<4>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v295: R<2>;
	let mut v296: R<4>;
	let mut v299: R<2>;
	let mut v300: R<4>;
	let mut v303: R<2>;
	let mut v304: R<4>;
	let mut v307: R<2>;
	let mut v308: R<4>;
	let mut v309: u64;
	let mut v310: R<2>;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v314: u64;
	let mut v315: u64;
	v36 = k;
	v81 = (l64(a3)[first(&v36)] as u64);
	v83 = eq64(a3, splat64(v81 as u64));
	v84 = bic_r(v36, v83);
	v85 = any(&v84);
	if v85 {
		v87 = (cx.fp as u64 + 7936);
		v88 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v90 = (cx.fp as u64 + 37376);
		{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v88 as u64) as *mut u8, 176); }
		{ let f = [(v88 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v87 as u64) as *mut u8, 176); }
		v93 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
		v95 = ceq_r(v93, splat(4294967295u32 as u32));
		v96 = and_r(v36, v95);
		v97 = bic_r(v36, v96);
		v98 = any(&v97);
		if v98 {
			'b7: {
				v102 = (words2(v93)[first(&v97)] as u32);
				v103 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, a5, a3, v102);
				v105 = lda_u32(add64(a3, splat64(12u64 as u64)), v97);
				v110 = bsl_w(v97, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v93, v105), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v112 = lda_u32(add64(a3, splat64(16u64 as u64)), v97);
				v116 = bsl_w(v97, add64(splat64(a2 as u64), cat_w(mul_r(v93, v112), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v122 = mul64(cat_w(mul_r(v93, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v124 = bsl_w(v97, add64(splat64(a4 as u64), v122), splat64(a4 as u64));
				v126 = bsl_w(v97, add64(splat64(a5 as u64), v122), splat64(a5 as u64));
				v129 = add_r(mul_r(sub_r(splat(a27 as u32), v103), splat(8u32 as u32)), a28);
				v130 = lda_u32(a3, v97);
				v135 = lda_u32(add64(v124, mul64(cat_w(add_r(splat(0u32 as u32), v130), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v97);
				v136 = cge_r(v129, v135);
				v137 = v136;
				v138 = bic_r(v97, v137);
				v139 = any(&v138);
				if v139 {
					v143 = lda_u32(add64(v126, splat64(360u64 as u64)), v138);
					v144 = cne_r(v143, splat(0u32 as u32));
					v145 = v144;
					v146 = bic_r(v138, v145);
					v148 = lda_u32(add64(v126, splat64(364u64 as u64)), v146);
					v151 = bsl_r(v138, orr_r(v144, cne_r(v148, splat(0u32 as u32))), v136);
					v154 = v151;
					break 'b7;
				} else {
					v154 = v136;
					break 'b7;
				}
			}
			v155 = v154;
			v156 = and_r(v97, v155);
			v157 = orr_r(v96, v156);
			v158 = bic_r(v97, v157);
			v159 = any(&v158);
			if v159 {
				v162 = lda_u32(add64(v110, splat64(12u64 as u64)), v158);
				v163 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v158, v87, v162);
				v164 = add64(v116, splat64(16u64 as u64));
				v165 = (l64(v163)[first(&v158)] as u64);
				v166 = (l64(v164)[first(&v158)] as u64);
				i474d9280e17233c0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v158, v165, v166, 16u32);
				v169 = lda_u32(add64(v116, splat64(144u64 as u64)), v158);
				v173 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
				v174 = and_r(v158, v173);
				v175 = any(&v174);
				if v175 {
					v178 = add64(v110, splat64(8u64 as u64));
					v179 = lda_u32(v178, v174);
					v180 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v179);
					sta_u32(add64(v180, splat64(344u64 as u64)), v174, splat(7u32 as u32));
					v183 = lda_u32(v178, v174);
					v184 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v183);
					sta_u32(add64(v184, splat64(348u64 as u64)), v174, splat(4294967295u32 as u32));
					v187 = lda_u32(v178, v174);
					v188 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v187);
					sta_u32(add64(v188, splat64(352u64 as u64)), v174, splat(0u32 as u32));
					v191 = lda_u32(v178, v174);
					v192 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v191);
					sta_u32(add64(v192, splat64(356u64 as u64)), v174, splat(0u32 as u32));
					v195 = lda_u32(v178, v174);
					v196 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v195);
					sta_u32(add64(v196, splat64(360u64 as u64)), v174, splat(0u32 as u32));
					v199 = lda_u32(v178, v174);
					v200 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v199);
					sta_u32(add64(v200, splat64(364u64 as u64)), v174, splat(0u32 as u32));
					v203 = lda_u32(v178, v174);
					v204 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v203);
					sta_u32(add64(v204, splat64(368u64 as u64)), v174, splat(0u32 as u32));
					v207 = lda_u32(v178, v174);
					v208 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v207);
					sta_u32(add64(v208, splat64(372u64 as u64)), v174, splat(0u32 as u32));
					v211 = lda_u32(v178, v174);
					v212 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v211);
					sta_u32(add64(v212, splat64(376u64 as u64)), v174, splat(16843009u32 as u32));
					v215 = lda_u32(v178, v174);
					v216 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v215);
					sta_u32(add64(v216, splat64(380u64 as u64)), v174, splat(65792u32 as u32));
					v219 = lda_u32(v178, v174);
					v220 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v219);
					sta_u32(add64(v220, splat64(384u64 as u64)), v174, splat(0u32 as u32));
					v223 = lda_u32(v178, v174);
					v224 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v223);
					sta_u32(add64(v224, splat64(388u64 as u64)), v174, splat(0u32 as u32));
					v227 = lda_u32(v178, v174);
					v228 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v227);
					sta_u32(add64(v228, splat64(392u64 as u64)), v174, splat(50462976u32 as u32));
					v231 = lda_u32(v178, v174);
					v232 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v231);
					sta_u32(add64(v232, splat64(396u64 as u64)), v174, splat(394500u32 as u32));
					v235 = lda_u32(v178, v174);
					v236 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v235);
					sta_u32(add64(v236, splat64(400u64 as u64)), v174, splat(0u32 as u32));
					v239 = lda_u32(v178, v174);
					v240 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v239);
					sta_u32(add64(v240, splat64(404u64 as u64)), v174, splat(0u32 as u32));
					v243 = lda_u32(v178, v174);
					v244 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v243);
					sta_u32(add64(v244, splat64(408u64 as u64)), v174, splat(0u32 as u32));
					v247 = lda_u32(v178, v174);
					v248 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v247);
					sta_u32(add64(v248, splat64(412u64 as u64)), v174, splat(0u32 as u32));
					v251 = lda_u32(v178, v174);
					v252 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v251);
					sta_u32(add64(v252, splat64(416u64 as u64)), v174, splat(0u32 as u32));
					v255 = lda_u32(v178, v174);
					v256 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v255);
					sta_u32(add64(v256, splat64(420u64 as u64)), v174, splat(0u32 as u32));
					v259 = lda_u32(v178, v174);
					v260 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v259);
					sta_u32(add64(v260, splat64(424u64 as u64)), v174, splat(0u32 as u32));
					v263 = lda_u32(v178, v174);
					v264 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v263);
					sta_u32(add64(v264, splat64(428u64 as u64)), v174, splat(0u32 as u32));
					v267 = lda_u32(v178, v174);
					v268 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v267);
					sta_u32(add64(v268, splat64(432u64 as u64)), v174, splat(0u32 as u32));
					v271 = lda_u32(v178, v174);
					v272 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v271);
					sta_u32(add64(v272, splat64(436u64 as u64)), v174, splat(0u32 as u32));
					v275 = lda_u32(v178, v174);
					v276 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v275);
					sta_u32(add64(v276, splat64(440u64 as u64)), v174, splat(0u32 as u32));
					v279 = lda_u32(v178, v174);
					v280 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v279);
					sta_u32(add64(v280, splat64(444u64 as u64)), v174, splat(0u32 as u32));
					v283 = lda_u32(v178, v174);
					v284 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v283);
					sta_u32(add64(v284, splat64(448u64 as u64)), v174, splat(0u32 as u32));
					v287 = lda_u32(v178, v174);
					v288 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v287);
					sta_u32(add64(v288, splat64(452u64 as u64)), v174, splat(0u32 as u32));
					v291 = lda_u32(v178, v174);
					v292 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v291);
					sta_u32(add64(v292, splat64(456u64 as u64)), v174, splat(0u32 as u32));
					v295 = lda_u32(v178, v174);
					v296 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v295);
					sta_u32(add64(v296, splat64(460u64 as u64)), v174, splat(0u32 as u32));
					v299 = lda_u32(v178, v174);
					v300 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v299);
					sta_u32(add64(v300, splat64(464u64 as u64)), v174, splat(0u32 as u32));
					v303 = lda_u32(v178, v174);
					v304 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v303);
					sta_u32(add64(v304, splat64(468u64 as u64)), v174, splat(0u32 as u32));
					v307 = lda_u32(v178, v174);
					v308 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v87, v307);
					v309 = (((v87 as u64)) as *const u64).read_unaligned();
					v310 = lda_u32(v178, v174);
					v311 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v309, v310);
					v313 = lda_u64(add64(v311, splat64(24u64 as u64)), v174);
					v314 = (l64(v308)[first(&v174)] as u64);
					v315 = (l64(v313)[first(&v174)] as u64);
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v174, v314, v315);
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
		i30d031dca12a4a3d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v36, a0, a1, a2, v81, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `delta_batch_in_inner`, called.
pub(super) unsafe fn i0586aa4f98b03d5d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v6: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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

/// `merge_places_items_n`, called.
pub(super) unsafe fn i05dbd4992012bf0e(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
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
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<4>;
	let mut v93: R<4>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v100: R<4>;
	let mut v104: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v122: R<4>;
	let mut v126: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<4>;
	let mut v143: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	'b5: {
		v2 = k;
		v14 = (l64(a0)[first(&v2)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = (l64(a3)[first(&v2)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 216);
				v26 = fla(cx.fp as u64 + 14336, 216);
				v27 = any(&v17);
				if v27 {
					i8b684ae52a7876f5(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, a1, a2, false);
					v34 = fla(cx.fp as u64 + 82432, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 82432), iota(0), 216), &v2, 216);
					break 'b6;
				} else {
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v14, a1, a2, false);
					v38 = fla(cx.fp as u64 + 82432, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 82432), iota(0), 216), &v2, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
				v42 = fla(cx.fp as u64 + 21248, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7636, 216);
				v47 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v48 = fla(cx.fp as u64 + 23296, 64);
				v49 = (l64(v45)[first(&v2)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v2, v51);
				v53 = any(&v52);
				if v53 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v45, v47);
					v56 = fla(cx.fp as u64 + 65536, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v49, v47);
					v60 = fla(cx.fp as u64 + 65536, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 62464, 64);
			cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
			v68 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v2, v72);
			v74 = any(&v73);
			if v74 {
				'b14: {
					cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v73, 64);
					v77 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
					v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v73);
					v80 = fla(cx.fp as u64 + 25600, 216);
					v81 = (l64(v25)[first(&v73)] as u64);
					v83 = eq64(v25, splat64(v81 as u64));
					v84 = bic_r(v73, v83);
					v85 = any(&v84);
					if v85 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v25);
						v89 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b14;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v81);
						v93 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b14;
					}
				}
				'b17: {
					v96 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v97 = fla(cx.fp as u64 + 32512, 216);
					if v85 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v25);
						v100 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b17;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v81);
						v104 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b17;
					}
				}
				'b20: {
					v108 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v109 = add_r(v96, v108);
					cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v73, 64);
					v111 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
					v113 = lda_u32(add64(v111, splat64(4u64 as u64)), v73);
					v114 = mul_r(v109, v113);
					v116 = cgt_r(v79, v114);
					v117 = bic_r(v73, v116);
					v118 = bsl_r(v117, v114, v79);
					v119 = fla(cx.fp as u64 + 39424, 216);
					if v85 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v25);
						v122 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b20;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v81);
						v126 = fla(cx.fp as u64 + 78336, 216);
						cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v73, 216);
						break 'b20;
					}
				}
				'b23: {
					v129 = ld_u32(((cx.fp as u64 + 39424)) as *const u8, iota(0), 216);
					v130 = fla(cx.fp as u64 + 46336, 480);
					v131 = (l64(v65)[first(&v73)] as u64);
					v133 = eq64(v65, splat64(v131 as u64));
					v134 = bic_r(v73, v133);
					v135 = orr_r(v84, v134);
					v136 = any(&v135);
					if v136 {
						i115eab290ae24c7d(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v25, v65);
						v139 = fla(cx.fp as u64 + 99840, 480);
						cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v73, 480);
						break 'b23;
					} else {
						i9df5c39976b94d92(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v81, v131);
						v143 = fla(cx.fp as u64 + 99840, 480);
						cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v73, 480);
						break 'b23;
					}
				}
				v147 = ld_u32(((cx.fp as u64 + 46336).wrapping_add(228u64)) as *const u8, iota(0), 480);
				v149 = mul_r(v129, add_r(v147, splat(1u32 as u32)));
				v151 = cgt_r(v118, v149);
				v152 = bic_r(v73, v151);
				v153 = bsl_r(v152, v149, v118);
				v154 = fla(cx.fp as u64 + 7608, 216);
				v155 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 216);
				v156 = i7df0cbc09f811e47(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v73, v155);
				cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v73, 64);
				v158 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
				v160 = lda_u32(add64(v158, splat64(4u64 as u64)), v73);
				v161 = mul_r(v156, v160);
				v163 = cgt_r(v153, v161);
				v164 = bic_r(v73, v163);
				v166 = bsl_r(v73, bsl_r(v164, v161, v153), splat(0u32 as u32));
				v31 = v166;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i027ad6c3f49e30b6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `probe_cmp`, called.
pub(super) unsafe fn i05dbf895502c022e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v14: i32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v37: u64;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: u32;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v27: R<2>;
	let mut v63: R<2>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v14 = 0i32;
	(v17, v18, v19, v20, v21, v22) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(v14 as u32), splat(v14 as u32), v8);
	'l1: loop {
		'b6: {
			v23 = any(&v17);
			if v23 {
				v31 = clt_r(v18, a3);
				v32 = and_r(v17, v31);
				v33 = any(&v32);
				if v33 {
					v37 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v43 = bsl_r(v32, and_r((lo::<2, 4>(shrv64(splat64(v37 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v18), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v19);
					v44 = i981c8ff89e08eace(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v32, a1, a2, v43);
					v45 = (words2(v18)[first(&v32)] as u32);
					v46 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v32, splat64(a0 as u64), v45);
					v48 = ne64(v44, v46);
					v49 = and_r(v32, v48);
					v51 = lt64s(v44, v46);
					v52 = and_r(v49, v51);
					v53 = bic_r(v49, v51);
					v55 = bsl_r(v53, splat((1i64 as i32) as u32), bsl_r(v52, splat((-1i64 as i32) as u32), v20));
					v56 = bsl_r(v49, v55, v21);
					v57 = orr_r(v22, v49);
					v58 = bic_r(v32, v57);
					v59 = any(&v58);
					if v59 {
						v63 = bsl_r(v58, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20, v21, v22) = (v58, v63, v43, v55, v56, v57);
						continue 'l1;
					} else {
						(v25, v26) = (v57, v56);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v1, v25);
		return bsl_r(v27, splat((0i64 as i32) as u32), v26);
	}
}

/// `wv_below`, called.
pub(super) unsafe fn i05e3f42d6f64cdbf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u64;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: i64;
	'b3: {
		v1 = k;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v20 = cne_r(a3, splat(4294967295u32 as u32));
		v21 = v20;
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v25 = a0.wrapping_add(208u64);
			v26 = fla(cx.fp as u64 + 10240, 48);
			cpy(at((cx.fp as u64 + 10240), iota(0), 48), [(v25 as u64); 8], &v22, 48);
			v28 = fla(cx.fp as u64 + 10284, 48);
			v29 = ld_u32(((cx.fp as u64 + 10284)) as *const u8, iota(0), 48);
			v30 = ceq_r(v29, splat(4u32 as u32));
			v31 = v30;
			v32 = and_r(v22, v31);
			v33 = fla(cx.fp as u64 + 10276, 48);
			v34 = ld_u32(((cx.fp as u64 + 10276)) as *const u8, iota(0), 48);
			v37 = bsl_r(v22, and_r(v30, ceq_r(v34, splat(1u32 as u32))), v20);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v20;
			break 'b3;
		}
	}
	v41 = v40;
	v42 = and_r(v1, v41);
	v43 = any(&v42);
	if v43 {
		v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(1u32 as u32))));
		v51 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v42, v48), 1);
		v52 = sub_r(v51, splat(1u32 as u32));
		v54 = ((v19 as i64)).wrapping_add((1i64 as i64));
		(((a1.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned((words2(v52)[last(&v42)] as u32));
		(((a1.wrapping_add(360u64) as u64)) as *mut i64).write_unaligned(v54);
		return ;
	} else {
		return ;
	}
}

/// `gone_one`, called.
pub(super) unsafe fn i06001d323e202840(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<4>, a4: u32, a5: u32, a6: R<4>, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	'b5: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a3)[first(&v0)] as u64);
		v17 = eq64(a3, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a6)[first(&v0)] as u64);
		v22 = eq64(a6, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			if ((a5 != 0u32)) {
				v34 = ifde0adcac9f6dcb6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a5.wrapping_sub(1u32), a6, a7);
				v31 = v34;
				break 'b5;
			} else {
				v36 = i2a1246f2fd1eda68(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a6, a7);
				v31 = v36;
				break 'b5;
			}
		} else {
			v29 = i26f934287fc10a16(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2, v15, a4, a5, v20, a7);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `text_ascii`, called.
pub(super) unsafe fn i0610da27e7a723f5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v24: R<2>;
	let mut v47: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, splat(a2 as u32));
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, splat(a2 as u32), v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `own_len`, called.
pub(super) unsafe fn i06192742d3c87aba(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v9: bool;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v17: u32;
	let mut v25: u32;
	let mut v23: u32;
	'b3: {
		v1 = k;
		v9 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v9 {
			v17 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v25 = v17;
			break 'b3;
		} else {
			v23 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `wave_semi_count_inner`, called.
pub(super) unsafe fn i061b73e012fe19bd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<4>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: u32;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v157: R<4>;
	let mut v161: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: R<2>;
	let mut v177: u32;
	let mut v181: R<2>;
	let mut v183: R<4>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64 + 7936);
	v57 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64 + 41472);
	{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v56 as u64) as *mut u8, 176); }
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			v116 = (((v70.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v117 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v116);
			v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v119);
			v121 = v70.wrapping_add(20u64);
			v122 = (((v121 as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v122);
			v124 = (((v73 as u64)) as *const u32).read_unaligned();
			v125 = i36e9aaa82034b0f9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, splat64(v117 as u64), splat64(v123 as u64), splat64(v120 as u64), v84, v124, 3u32);
			v127 = ceq_r(v125, splat(4294967295u32 as u32));
			v128 = and_r(v103, v127);
			v129 = orr_r(v102, v128);
			v130 = bic_r(v103, v129);
			v131 = any(&v130);
			if v131 {
				'b15: {
					v134 = fla(cx.fp as u64 + 20736, 48);
					v135 = v70.wrapping_add(24u64);
					v136 = (((v135 as u64)) as *const u32).read_unaligned();
					v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v136);
					v139 = (((v70.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v139);
					v142 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v144 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v145 = fla(cx.fp as u64 + 22272, 48);
					v147 = splat(if ((v137 == v137)) { u32::MAX } else { 0 });
					v148 = bic_r(v130, v147);
					v150 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
					v151 = bic_r(v130, v150);
					v152 = orr_r(v148, v151);
					v153 = any(&v152);
					if v153 {
						i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v70, splat64(v137 as u64), splat64(v140 as u64), 8u32, v142, v144);
						v157 = fla(cx.fp as u64 + 27648, 48);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v130, 48);
						break 'b15;
					} else {
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v70, v137, v140, 8u32, v142, v144);
						v161 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v161 as u64); 8], &v130, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v130, 48);
				v166 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v166);
				v169 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v170 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v169);
				v171 = (((v121 as u64)) as *const u32).read_unaligned();
				v172 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v171);
				v173 = (((v135 as u64)) as *const u32).read_unaligned();
				v174 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v173);
				v175 = i540fc0ba7e3bd0b8(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, splat64(v56 as u64), splat64(v117 as u64), splat64(v167 as u64), splat64(v170 as u64), splat64(v172 as u64), splat64(v174 as u64), v134, splat64(v120 as u64), v84, v125, 3u32);
				v177 = (((v120.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v181 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v177 as u32), v84), splat(3u32 as u32))));
				v183 = add64(splat64(v120 as u64), cat_w(v181, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v181); stj_u32(v130, orr_r(splat(805306368u32 as u32), v175), |j| ((0u64.wrapping_add((v120 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_item`, called.
pub(super) unsafe fn i0626a6c46d654ea9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<2> {
	let mut v11: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v43: u64;
	let mut v45: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: u32;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v81: R<4>;
	let mut v85: u64;
	let mut v86: u32;
	let mut v93: u64;
	let mut v96: u64;
	let mut v98: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v140: R<2>;
	let mut v143: R<2>;
	'b3: {
		v11 = k;
		v36 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v37 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v36);
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v11, a0, ((v38 as u32)));
		v42 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v43 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v42);
		v45 = (((v40.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v46 = (v45 as u32);
		v49 = 420u32.wrapping_add(4u32.wrapping_mul(v46.wrapping_add(1u32)));
		v53 = v37.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v46)) as u64)));
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		v56 = v49.wrapping_add(36u32.wrapping_mul(v54));
		v57 = mul_r(splat(2u32 as u32), a3);
		v60 = add_r(splat(v56 as u32), mul_r(splat(4u32 as u32), add_r(v57, splat(0u32 as u32))));
		v63 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v11, v60), 1);
		(((a5 as u64)) as *mut u32).write_unaligned((words2(v63)[last(&v11)] as u32));
		v65 = (((a5 as u64)) as *const u32).read_unaligned();
		v66 = fla(cx.fp as u64 + 7936, 168);
		v68 = splat(if ((v40 == v40)) { u32::MAX } else { 0 });
		v69 = bic_r(v11, v68);
		v71 = splat(if ((v43 == v43)) { u32::MAX } else { 0 });
		v72 = bic_r(v11, v71);
		v73 = orr_r(v69, v72);
		v74 = any(&v73);
		if v74 {
			ie70b6eb1e960f57d(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, splat64(a0 as u64), splat64(v40 as u64), splat64(v43 as u64), splat(v65 as u32));
			v77 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7936), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v11, 168);
			break 'b3;
		} else {
			i66f303ba4375c33f(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v40, v43, v65);
			v81 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7936), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v11, 168);
			break 'b3;
		}
	}
	{ let f = at((cx.fp as u64 + 7936), iota(0), 168); core::ptr::copy(f[first(&v11)] as *const u8, (a4 as u64) as *mut u8, 168); }
	v85 = a4.wrapping_add(168u64);
	v86 = (((a5 as u64)) as *const u32).read_unaligned();
	v93 = (((v40.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v86).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v85 as u64)) as *mut i64).write_unaligned(((v93 as i64)));
	v96 = a4.wrapping_add(176u64);
	v98 = (((v37.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v96 as u64)) as *mut i64).write_unaligned(((v98 as i64)));
	v101 = a4.wrapping_add(184u64);
	v103 = (((v37.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v101 as u64)) as *mut i64).write_unaligned(((v103 as i64)));
	v106 = a4.wrapping_add(192u64);
	v108 = (((v37.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
	(((v106 as u64)) as *mut i64).write_unaligned(((v108 as i64)));
	v111 = a4.wrapping_add(200u64);
	v113 = (((v37.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
	(((v111 as u64)) as *mut i64).write_unaligned(((v113 as i64)));
	v116 = a4.wrapping_add(208u64);
	v118 = (((v37.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
	(((v116 as u64)) as *mut i64).write_unaligned(((v118 as i64)));
	v121 = a4.wrapping_add(216u64);
	v123 = (((v37.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
	(((v121 as u64)) as *mut i64).write_unaligned(((v123 as i64)));
	(((a4.wrapping_add(224u64) as u64)) as *mut u64).write_unaligned(v37);
	(((a4.wrapping_add(232u64) as u64)) as *mut u32).write_unaligned(v46);
	(((a4.wrapping_add(236u64) as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v11)] as u32));
	v132 = a4.wrapping_add(240u64);
	v133 = (((a5 as u64)) as *const u32).read_unaligned();
	(((v132 as u64)) as *mut u32).write_unaligned(v133);
	v135 = (((v53 as u64)) as *const u32).read_unaligned();
	v137 = v49.wrapping_add(36u32.wrapping_mul(v135));
	v140 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), add_r(v57, splat(1u32 as u32))));
	v143 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v11, v140), 1);
	return v143;
}

/// `k0_atom`, called.
pub(super) unsafe fn i0645be189218e06a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>, a6: u64) -> R<2> {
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
		v13 = fla(cx.fp as u64 + 1792, 8);
		v14 = ie8fd468321002e1e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v13, splat64(a6 as u64));
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
				v23 = cat_w(a2, R([vdupq_n_u32(0); 2]));
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64 + 1792) as u64);
				ia0f4daf13bf03501(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, v22, v23, v24, v25, a4, v26);
				v28 = i954b75713a03b28b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = id5a4516a1e58d4f3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, a2, a3, v28, a6);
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

/// `chains_finish_inner`, called.
pub(super) unsafe fn i06486de310f55c1f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v26: R<2>;
	let mut v56: R<2>;
	let mut v57: u32;
	let mut v69: bool;
	let mut v83: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v118: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v165: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v173: R<4>;
	let mut v177: u64;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v266: bool;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: bool;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v240: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v275: R<2>;
	let mut v278: R<4>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v329: bool;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v289: R<2>;
	let mut v294: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u32;
	let mut v303: u32;
	let mut v304: bool;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v338: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v349: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v388: bool;
	let mut v314: R<2>;
	let mut v358: u64;
	let mut v359: u32;
	let mut v360: u32;
	let mut v361: u32;
	let mut v362: bool;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v397: R<2>;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v431: bool;
	let mut v323: R<2>;
	let mut v373: R<4>;
	let mut v374: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v446: R<2>;
	let mut v449: R<2>;
	let mut v453: R<2>;
	let mut v457: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v383: R<2>;
	let mut v419: R<2>;
	let mut v466: u64;
	let mut v467: u32;
	let mut v468: u32;
	let mut v469: u32;
	let mut v470: bool;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v619: R<2>;
	let mut v621: R<2>;
	let mut v623: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v492: bool;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v641: bool;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v615: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: bool;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v505: R<2>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v657: R<2>;
	let mut v660: R<2>;
	let mut v664: R<2>;
	let mut v668: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: bool;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v676: R<2>;
	let mut v677: R<4>;
	let mut v678: R<2>;
	let mut v679: R<4>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<4>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v1027: R<4>;
	let mut v1028: u64;
	let mut v1029: u32;
	let mut v1030: u32;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: bool;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: bool;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v550: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v707: u64;
	let mut v708: u32;
	let mut v709: u32;
	let mut v710: u32;
	let mut v711: bool;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v1069: R<4>;
	let mut v1071: R<2>;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1077: bool;
	let mut v581: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v592: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v737: bool;
	let mut v723: R<2>;
	let mut v724: bool;
	let mut v1079: R<4>;
	let mut v598: u64;
	let mut v599: u32;
	let mut v600: u32;
	let mut v601: u32;
	let mut v602: u32;
	let mut v603: bool;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v611: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: bool;
	let mut v1024: R<2>;
	let mut v608: R<2>;
	let mut v745: R<2>;
	let mut v750: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v759: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v774: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v785: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: bool;
	let mut v797: R<4>;
	let mut v798: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v814: bool;
	let mut v808: R<2>;
	let mut v809: bool;
	let mut v842: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v847: bool;
	let mut v816: R<2>;
	let mut v1020: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v858: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: bool;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v827: R<2>;
	let mut v830: R<4>;
	let mut v831: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: bool;
	let mut v869: R<2>;
	let mut v873: R<2>;
	let mut v881: R<2>;
	let mut v882: bool;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: bool;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v897: R<2>;
	let mut v905: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v906: bool;
	let mut v984: bool;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: bool;
	let mut v989: R<2>;
	let mut v990: R<2>;
	let mut v991: bool;
	let mut v986: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v925: R<2>;
	let mut v997: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: bool;
	let mut v931: u64;
	let mut v932: u32;
	let mut v933: u32;
	let mut v934: u32;
	let mut v935: u32;
	let mut v936: bool;
	let mut v937: R<2>;
	let mut v940: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: bool;
	let mut v1008: R<2>;
	let mut v1013: R<4>;
	let mut v1014: R<2>;
	let mut v941: R<2>;
	let mut v944: R<2>;
	let mut v952: R<2>;
	let mut v953: bool;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: bool;
	let mut v961: R<2>;
	let mut v969: R<2>;
	let mut v970: bool;
	let mut v973: R<2>;
	v26 = k;
	v56 = R([vdupq_n_u32(0); 2]);
	v57 = 0u32;
	v69 = false;
	v83 = (l64(a3)[first(&v26)] as u64);
	v85 = eq64(a3, splat64(v83 as u64));
	v86 = bic_r(v26, v85);
	v87 = any(&v86);
	if v87 {
		v89 = (cx.fp as u64 + 7936);
		v90 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v92 = (cx.fp as u64 + 60928);
		{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v26)] as *const u8, (v90 as u64) as *mut u8, 176); }
		{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v26)] as *const u8, (v89 as u64) as *mut u8, 176); }
		v95 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, a27);
		v97 = ceq_r(v95, splat(4294967295u32 as u32));
		v98 = and_r(v26, v97);
		v99 = bic_r(v26, v98);
		v100 = any(&v99);
		if v100 {
			'b7: {
				v104 = (words2(v95)[first(&v99)] as u32);
				v105 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v99, a5, a3, v104);
				v107 = lda_u32(add64(a3, splat64(12u64 as u64)), v99);
				v112 = bsl_w(v99, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v95, v107), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v114 = lda_u32(add64(a3, splat64(16u64 as u64)), v99);
				v118 = bsl_w(v99, add64(splat64(a2 as u64), cat_w(mul_r(v95, v114), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v124 = mul64(cat_w(mul_r(v95, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v126 = bsl_w(v99, add64(splat64(a4 as u64), v124), splat64(a4 as u64));
				v128 = bsl_w(v99, add64(splat64(a5 as u64), v124), splat64(a5 as u64));
				v131 = add_r(mul_r(sub_r(splat(a27 as u32), v105), splat(8u32 as u32)), a28);
				v132 = lda_u32(a3, v99);
				v137 = lda_u32(add64(v126, mul64(cat_w(add_r(splat(0u32 as u32), v132), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v99);
				v138 = cge_r(v131, v137);
				v139 = v138;
				v140 = bic_r(v99, v139);
				v141 = any(&v140);
				if v141 {
					v145 = lda_u32(add64(v128, splat64(360u64 as u64)), v140);
					v146 = cne_r(v145, splat(0u32 as u32));
					v147 = v146;
					v148 = bic_r(v140, v147);
					v150 = lda_u32(add64(v128, splat64(364u64 as u64)), v148);
					v153 = bsl_r(v140, orr_r(v146, cne_r(v150, splat(0u32 as u32))), v138);
					v156 = v153;
					break 'b7;
				} else {
					v156 = v138;
					break 'b7;
				}
			}
			v157 = v156;
			v158 = and_r(v99, v157);
			v159 = orr_r(v98, v158);
			v160 = bic_r(v99, v159);
			v161 = any(&v160);
			if v161 {
				'b12: {
					v163 = fla(cx.fp as u64 + 19968, 216);
					v164 = fla(cx.fp as u64 + 26880, 216);
					v165 = (l64(v118)[first(&v160)] as u64);
					v167 = eq64(v118, splat64(v165 as u64));
					v168 = bic_r(v160, v167);
					v169 = any(&v168);
					if v169 {
						icc1c96fb7c114f1a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, splat64(v89 as u64), v118);
						v173 = fla(cx.fp as u64 + 58880, 216);
						cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v160, 216);
						break 'b12;
					} else {
						i74f2f68da8a17572(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, v89, v165);
						v177 = (cx.fp as u64 + 58880);
						cpy(at((cx.fp as u64 + 26880), iota(0), 216), [(v177 as u64); 8], &v160, 216);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v160, 216);
				v182 = lda_u32(add64(v112, splat64(44u64 as u64)), v160);
				v183 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, v89, v182);
				v184 = i20cba64ea634c54d(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, splat64(v89 as u64), v118);
				v186 = lda_u32(add64(v183, splat64(488u64 as u64)), v160);
				v187 = add64(v183, splat64(504u64 as u64));
				v188 = lda_u32(v187, v160);
				(v190, v191, v192) = (v160, splat(0u32 as u32), splat(v57 as u32));
				'l13: loop {
					'b18: {
						v193 = any(&v190);
						if v193 {
							v196 = clt_r(v191, v184);
							v197 = and_r(v190, v196);
							v198 = any(&v197);
							if v198 {
								'b25: {
									v202 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v191));
									v205 = lda_u32(add64(v183, cat_w(v202, R([vdupq_n_u32(0); 2]))), v197);
									v209 = lda_u32(add64(v183, cat_w(add_r(v202, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v197);
									v213 = lda_u32(add64(v183, cat_w(add_r(v202, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v197);
									v214 = ceq_r(v213, splat(0u32 as u32));
									v217 = and_r(v214, cgt_r(v209, splat(0u32 as u32)));
									v218 = and_r(v197, v217);
									v219 = any(&v218);
									if v219 {
										'b29: {
											v226 = lda_u32(add64(v183, cat_w(add_r(v186, mul_r(splat(4u32 as u32), v205)), R([vdupq_n_u32(0); 2]))), v218);
											v230 = lda_u32(add64(v183, cat_w(add_r(v226, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v218);
											v231 = cne_r(v230, splat(0u32 as u32));
											v232 = v231;
											v233 = and_r(v218, v232);
											v234 = any(&v233);
											if v234 {
												v250 = (l64(v183)[first(&v233)] as u64);
												v251 = (words2(v226)[first(&v233)] as u32);
												v252 = i3ede2ae22d452afb(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v233, v250, v251);
												v253 = bsl_r(v233, splat(if v252 { u32::MAX } else { 0 }), v231);
												v256 = v253;
												break 'b29;
											} else {
												v256 = v231;
												break 'b29;
											}
										}
										v257 = bsl_r(v218, v256, splat(if false { u32::MAX } else { 0 }));
										v237 = v257;
										break 'b25;
									} else {
										v237 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v240 = add64(v183, cat_w(add_r(v202, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
								v241 = v237;
								v242 = and_r(v197, v241);
								v243 = bic_r(v197, v241);
								v245 = bsl_r(v243, splat(0u32 as u32), bsl_r(v242, splat(1u32 as u32), v192));
								sta_u32(v240, v197, v245);
								v247 = bic_r(v197, v159);
								v248 = any(&v247);
								if v248 {
									v260 = bsl_r(v247, add_r(v191, splat(1u32 as u32)), v191);
									(v190, v191, v192) = (v247, v260, v245);
									continue 'l13;
								} else {
									(v263, v264, v265) = (v160, splat(0u32 as u32), splat(v57 as u32));
									break 'b18;
								}
							} else {
								(v263, v264, v265) = (v160, splat(0u32 as u32), splat(v57 as u32));
								break 'b18;
							}
						} else {
							(v263, v264, v265) = (v160, splat(0u32 as u32), splat(v57 as u32));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v266 = any(&v263);
							if v266 {
								v269 = clt_r(v264, v184);
								v270 = and_r(v263, v269);
								v271 = any(&v270);
								if v271 {
									'b36: {
										v275 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v264));
										v278 = add64(v183, cat_w(add_r(v275, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
										v279 = lda_u32(v278, v270);
										v281 = cne_r(and_r(v279, splat(1u32 as u32)), splat(0u32 as u32));
										v282 = v281;
										v283 = and_r(v270, v282);
										v284 = any(&v283);
										if v284 {
											v289 = lda_u32(add64(v183, cat_w(v275, R([vdupq_n_u32(0); 2]))), v283);
											v294 = lda_u32(add64(v183, cat_w(add_r(v186, mul_r(splat(4u32 as u32), v289)), R([vdupq_n_u32(0); 2]))), v283);
											v298 = lda_u32(add64(v183, cat_w(add_r(v294, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v283);
											v299 = bsl_r(v283, v298, v265);
											v300 = (l64(v183)[first(&v283)] as u64);
											v301 = (words2(v184)[first(&v283)] as u32);
											v302 = (words2(v186)[first(&v283)] as u32);
											v303 = (words2(v299)[first(&v283)] as u32);
											v304 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v283, v300, v301, v302, v303, v303);
											v305 = bsl_r(v283, splat(if v304 { u32::MAX } else { 0 }), v281);
											(v308, v309) = (v305, v299);
											break 'b36;
										} else {
											(v308, v309) = (v281, v265);
											break 'b36;
										}
									}
									'b46: {
										v310 = v308;
										v311 = and_r(v270, v310);
										v312 = any(&v311);
										if v312 {
											v314 = lda_u32(v278, v311);
											sta_u32(v278, v311, orr_r(v314, splat(2u32 as u32)));
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v319 = bic_r(v270, v159);
									v320 = any(&v319);
									if v320 {
										v323 = bsl_r(v319, add_r(v264, splat(1u32 as u32)), v264);
										(v263, v264, v265) = (v319, v323, v309);
										continue 'l18;
									} else {
										(v326, v327, v328) = (v160, splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }));
										break 'b28;
									}
								} else {
									(v326, v327, v328) = (v160, splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }));
									break 'b28;
								}
							} else {
								(v326, v327, v328) = (v160, splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v329 = any(&v326);
								if v329 {
									v332 = clt_r(v327, v184);
									v333 = and_r(v326, v332);
									v334 = any(&v333);
									if v334 {
										'b47: {
											v338 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v327));
											v342 = lda_u32(add64(v183, cat_w(add_r(v338, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v333);
											v343 = ceq_r(v342, splat(0u32 as u32));
											v344 = v343;
											v345 = and_r(v333, v344);
											v349 = lda_u32(add64(v183, cat_w(add_r(v338, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v345);
											v352 = bsl_r(v333, and_r(v343, cgt_r(v349, splat(0u32 as u32))), v328);
											v353 = v352;
											v354 = and_r(v333, v353);
											v355 = any(&v354);
											if v355 {
												v358 = (l64(v183)[first(&v354)] as u64);
												v359 = (words2(v184)[first(&v354)] as u32);
												v360 = (words2(v186)[first(&v354)] as u32);
												v361 = (words2(v327)[first(&v354)] as u32);
												v362 = i6b8c6bbf330ee88f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v354, v358, v359, v360, v361);
												v363 = bsl_r(v354, splat(if v362 { u32::MAX } else { 0 }), v352);
												v366 = v363;
												break 'b47;
											} else {
												v366 = v352;
												break 'b47;
											}
										}
										'b59: {
											v367 = v366;
											v368 = and_r(v333, v367);
											v369 = any(&v368);
											if v369 {
												v373 = add64(v183, cat_w(add_r(v338, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
												v374 = lda_u32(v373, v368);
												sta_u32(v373, v368, orr_r(v374, splat(8u32 as u32)));
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v379 = bic_r(v333, v159);
										v380 = any(&v379);
										if v380 {
											v383 = bsl_r(v379, add_r(v327, splat(1u32 as u32)), v327);
											(v326, v327, v328) = (v379, v383, v352);
											continue 'l28;
										} else {
											(v386, v387) = (v160, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v386, v387) = (v160, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v386, v387) = (v160, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v388 = any(&v386);
									if v388 {
										v391 = clt_r(v387, v184);
										v392 = and_r(v386, v391);
										v393 = any(&v392);
										if v393 {
											'b60: {
												v397 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v387));
												v401 = lda_u32(add64(v183, cat_w(add_r(v397, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v392);
												v404 = cne_r(and_r(v401, splat(8u32 as u32)), splat(0u32 as u32));
												v405 = and_r(v392, v404);
												v406 = any(&v405);
												if v406 {
													sta_u32(add64(v183, cat_w(add_r(v397, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v405, splat(9u32 as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v415 = bic_r(v392, v159);
											v416 = any(&v415);
											if v416 {
												v419 = bsl_r(v415, add_r(v387, splat(1u32 as u32)), v387);
												(v386, v387) = (v415, v419);
												continue 'l39;
											} else {
												(v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v160, splat(0u32 as u32), splat(v57 as u32), splat(v57 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v160, splat(0u32 as u32), splat(v57 as u32), splat(v57 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v160, splat(0u32 as u32), splat(v57 as u32), splat(v57 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v431 = any(&v422);
										if v431 {
											v440 = clt_r(v423, v184);
											v441 = and_r(v422, v440);
											v442 = any(&v441);
											if v442 {
												'b73: {
													v446 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v423));
													v449 = lda_u32(add64(v183, cat_w(v446, R([vdupq_n_u32(0); 2]))), v441);
													v453 = lda_u32(add64(v183, cat_w(add_r(v446, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v441);
													v457 = lda_u32(add64(v183, cat_w(add_r(v446, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v441);
													v459 = cne_r(v457, splat(0u32 as u32));
													v460 = and_r(v441, v459);
													v461 = bic_r(v441, v460);
													v462 = bic_r(v461, v159);
													v463 = any(&v462);
													if v463 {
														v466 = (l64(v183)[first(&v462)] as u64);
														v467 = (words2(v184)[first(&v462)] as u32);
														v468 = (words2(v186)[first(&v462)] as u32);
														v469 = (words2(v423)[first(&v462)] as u32);
														v470 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v462, v466, v467, v468, v469);
														(v483, v484, v485, v486, v487, v488, v489, v490, v491) = (v462, splat(0u32 as u32), v424, v425, v426, v427, v428, v429, v430);
														'l72: loop {
															v492 = any(&v483);
															if v492 {
																v495 = clt_r(v484, v453);
																v496 = and_r(v483, v495);
																v497 = any(&v496);
																if v497 {
																	'b92: {
																		v505 = lda_u32(add64(v183, cat_w(add_r(v186, mul_r(splat(4u32 as u32), add_r(v449, v484))), R([vdupq_n_u32(0); 2]))), v496);
																		v509 = lda_u32(add64(v183, cat_w(add_r(v505, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v496);
																		v511 = ceq_r(v509, splat(0u32 as u32));
																		v512 = and_r(v496, v511);
																		v513 = bsl_r(v512, splat(0u32 as u32), v485);
																		v514 = bic_r(v496, v512);
																		v516 = ceq_r(v509, splat(2u32 as u32));
																		v517 = and_r(v514, v516);
																		v518 = bsl_r(v517, splat(3u32 as u32), v513);
																		v519 = orr_r(v512, v517);
																		v520 = bic_r(v514, v519);
																		v524 = lda_u32(add64(v183, cat_w(add_r(v505, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v520);
																		v526 = ceq_r(v524, splat(4294967295u32 as u32));
																		v527 = and_r(v520, v526);
																		v528 = bic_r(v520, v526);
																		v530 = bsl_r(v528, splat(2u32 as u32), bsl_r(v527, splat(1u32 as u32), v486));
																		v531 = bsl_r(v520, v530, v518);
																		if v470 {
																			v535 = bsl_r(v496, ceq_r(v531, splat(3u32 as u32)), splat(if v470 { u32::MAX } else { 0 }));
																			v538 = v535;
																			break 'b92;
																		} else {
																			v538 = splat(if v470 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b103: {
																		v539 = v538;
																		v540 = and_r(v496, v539);
																		v541 = bic_r(v496, v540);
																		v542 = bic_r(v541, v159);
																		v543 = any(&v542);
																		if v543 {
																			'b110: {
																				v546 = ceq_r(v531, splat(0u32 as u32));
																				v547 = and_r(v542, v546);
																				v548 = bic_r(v542, v546);
																				v550 = bsl_r(v547, add_r(v487, splat(1u32 as u32)), v487);
																				v552 = ceq_r(v531, splat(1u32 as u32));
																				v553 = and_r(v548, v552);
																				v554 = bic_r(v548, v552);
																				v556 = bsl_r(v553, add_r(v488, splat(1u32 as u32)), v488);
																				v557 = ceq_r(v531, splat(2u32 as u32));
																				v558 = v557;
																				v559 = and_r(v554, v558);
																				v560 = bic_r(v554, v558);
																				v562 = bsl_r(v559, add_r(v489, splat(1u32 as u32)), v489);
																				v564 = bsl_r(v560, add_r(v490, splat(1u32 as u32)), v490);
																				v565 = and_r(v542, v558);
																				v566 = any(&v565);
																				if v566 {
																					'b117: {
																						v581 = lda_u32(add64(v183, cat_w(add_r(add_r(v505, splat(48u32 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v565);
																						v585 = lda_u32(add64(v183, cat_w(add_r(v505, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v565);
																						v586 = ceq_r(v581, v585);
																						v587 = v586;
																						v588 = bic_r(v565, v587);
																						v589 = any(&v588);
																						if v589 {
																							v598 = (l64(v183)[first(&v588)] as u64);
																							v599 = (words2(v184)[first(&v588)] as u32);
																							v600 = (words2(v186)[first(&v588)] as u32);
																							v601 = (words2(v581)[first(&v588)] as u32);
																							v602 = (words2(v585)[first(&v588)] as u32);
																							v603 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v588, v598, v599, v600, v601, v602);
																							v604 = bsl_r(v588, splat(if v603 { u32::MAX } else { 0 }), v586);
																							v607 = v604;
																							break 'b117;
																						} else {
																							v607 = v586;
																							break 'b117;
																						}
																					}
																					v608 = bsl_r(v565, v607, v557);
																					v592 = v608;
																					break 'b110;
																				} else {
																					v592 = v557;
																					break 'b110;
																				}
																			}
																			v593 = v592;
																			v594 = and_r(v542, v593);
																			v596 = bsl_r(v594, add_r(v491, splat(1u32 as u32)), v491);
																			(v569, v570, v571, v572, v573) = (v550, v556, v562, v564, v596);
																			break 'b103;
																		} else {
																			(v569, v570, v571, v572, v573) = (v487, v488, v489, v490, v491);
																			break 'b103;
																		}
																	}
																	v574 = bic_r(v496, v159);
																	v575 = any(&v574);
																	if v575 {
																		v611 = bsl_r(v574, add_r(v484, splat(1u32 as u32)), v484);
																		(v483, v484, v485, v486, v487, v488, v489, v490, v491) = (v574, v611, v531, v530, v569, v570, v571, v572, v573);
																		continue 'l72;
																	} else {
																		(v473, v474, v475, v476, v477, v478, v479) = (v531, v530, v569, v570, v571, v572, v573);
																		break 'b73;
																	}
																} else {
																	(v473, v474, v475, v476, v477, v478, v479) = (v485, v486, v487, v488, v489, v490, v491);
																	break 'b73;
																}
															} else {
																(v473, v474, v475, v476, v477, v478, v479) = (v485, v486, v487, v488, v489, v490, v491);
																break 'b73;
															}
														}
													} else {
														(v473, v474, v475, v476, v477, v478, v479) = (v424, v425, v426, v427, v428, v429, v430);
														break 'b73;
													}
												}
												v480 = bic_r(v441, v159);
												v481 = any(&v480);
												if v481 {
													v615 = bsl_r(v480, add_r(v423, splat(1u32 as u32)), v423);
													(v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v480, v615, v473, v474, v475, v476, v477, v478, v479);
													continue 'l50;
												} else {
													(v433, v434, v435, v436, v437) = (v475, v476, v477, v479, v478);
													break 'b63;
												}
											} else {
												(v433, v434, v435, v436, v437) = (v426, v427, v428, v430, v429);
												break 'b63;
											}
										} else {
											(v433, v434, v435, v436, v437) = (v426, v427, v428, v430, v429);
											break 'b63;
										}
									}
									if v161 {
										v619 = add_r(v188, mul_r(splat(4u32 as u32), v433));
										v621 = add_r(v619, mul_r(splat(4u32 as u32), v434));
										v623 = add_r(v621, mul_r(splat(4u32 as u32), v435));
										(v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v160, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v57 as u32), splat(v57 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v436, splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v641 = any(&v626);
												if v641 {
													v651 = clt_r(v627, v184);
													v652 = and_r(v626, v651);
													v653 = any(&v652);
													if v653 {
														'b93: {
															v657 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v627));
															v660 = lda_u32(add64(v183, cat_w(v657, R([vdupq_n_u32(0); 2]))), v652);
															v664 = lda_u32(add64(v183, cat_w(add_r(v657, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v652);
															v668 = lda_u32(add64(v183, cat_w(add_r(v657, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v652);
															v670 = cne_r(v668, splat(0u32 as u32));
															v671 = and_r(v652, v670);
															v672 = any(&v671);
															if v672 {
																v676 = bsl_r(v671, add_r(v628, splat(1u32 as u32)), v628);
																v677 = fla(cx.fp as u64 + 20144, 216);
																v678 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
																v679 = iebb45c87ceb2f918(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v671, v89, v678, v627, 0u32);
																v680 = lo::<2, 4>(v679);
																v681 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
																v682 = iebb45c87ceb2f918(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v671, v89, v681, v627, 1u32);
																v683 = lo::<2, 4>(v682);
																v684 = ceq_r(v629, splat(0u32 as u32));
																v686 = orr_r(v684, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v680.0[r]), vreinterpretq_s32_u32(v630.0[r])))));
																v687 = ceq_r(v680, v630);
																v691 = orr_r(v686, and_r(v687, clt_r(v683, v631)));
																v692 = and_r(v671, v691);
																v693 = bsl_r(v692, v680, v630);
																v694 = bsl_r(v692, v683, v631);
																v695 = bsl_r(v692, v668, v629);
																(v698, v699, v700, v701, v702) = (v671, v676, v695, v693, v694);
																break 'b93;
															} else {
																(v698, v699, v700, v701, v702) = (v56, v628, v629, v630, v631);
																break 'b93;
															}
														}
														'b105: {
															v703 = bic_r(v652, v698);
															v704 = bic_r(v703, v159);
															v705 = any(&v704);
															if v705 {
																v707 = (l64(v183)[first(&v704)] as u64);
																v708 = (words2(v184)[first(&v704)] as u32);
																v709 = (words2(v186)[first(&v704)] as u32);
																v710 = (words2(v627)[first(&v704)] as u32);
																v711 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v704, v707, v708, v709, v710);
																(v726, v727, v728, v729, v730, v731, v732, v733, v734, v735, v736) = (v704, splat(0u32 as u32), v632, v633, v634, v635, v636, v637, v638, v639, v640);
																'l104: loop {
																	v737 = any(&v726);
																	if v737 {
																		v740 = clt_r(v727, v664);
																		v741 = and_r(v726, v740);
																		v742 = any(&v741);
																		if v742 {
																			'b122: {
																				v745 = add_r(v660, v727);
																				v750 = lda_u32(add64(v183, cat_w(add_r(v186, mul_r(splat(4u32 as u32), v745)), R([vdupq_n_u32(0); 2]))), v741);
																				v754 = lda_u32(add64(v183, cat_w(add_r(v750, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v741);
																				v755 = add_r(v750, splat(48u32 as u32));
																				v759 = lda_u32(add64(v183, cat_w(add_r(v750, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v741);
																				v761 = ceq_r(v759, splat(0u32 as u32));
																				v762 = and_r(v741, v761);
																				v763 = bsl_r(v762, splat(0u32 as u32), v728);
																				v764 = bic_r(v741, v762);
																				v766 = ceq_r(v759, splat(2u32 as u32));
																				v767 = and_r(v764, v766);
																				v768 = bsl_r(v767, splat(3u32 as u32), v763);
																				v769 = orr_r(v762, v767);
																				v770 = bic_r(v764, v769);
																				v774 = lda_u32(add64(v183, cat_w(add_r(v750, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v770);
																				v776 = ceq_r(v774, splat(4294967295u32 as u32));
																				v777 = and_r(v770, v776);
																				v778 = bic_r(v770, v776);
																				v780 = bsl_r(v778, splat(2u32 as u32), bsl_r(v777, splat(1u32 as u32), v729));
																				v781 = bsl_r(v770, v780, v768);
																				if v711 {
																					v785 = bsl_r(v741, ceq_r(v781, splat(3u32 as u32)), splat(if v711 { u32::MAX } else { 0 }));
																					v788 = v785;
																					break 'b122;
																				} else {
																					v788 = splat(if v711 { u32::MAX } else { 0 });
																					break 'b122;
																				}
																			}
																			'b126: {
																				v789 = v788;
																				v790 = and_r(v741, v789);
																				v791 = bic_r(v741, v790);
																				v792 = bic_r(v791, v159);
																				v793 = any(&v792);
																				if v793 {
																					v797 = add64(v183, cat_w(add_r(v750, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																					v798 = lda_u32(v797, v792);
																					(v811, v812, v813) = (v792, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l125: loop {
																						'b133: {
																							v814 = any(&v811);
																							if v814 {
																								v842 = clt_r(v812, splat(8u32 as u32));
																								v845 = and_r(v842, ceq_r(v813, splat(4294967295u32 as u32)));
																								v846 = and_r(v811, v845);
																								v847 = any(&v846);
																								if v847 {
																									v850 = cne_r(v798, splat(0u32 as u32));
																									v851 = v850;
																									v852 = and_r(v846, v851);
																									v858 = lda_u32(add64(v183, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v812))), R([vdupq_n_u32(0); 2]))), v852);
																									v861 = and_r(v850, ceq_r(v858, v798));
																									v862 = and_r(v846, v861);
																									v863 = bsl_r(v862, v812, v813);
																									v864 = bic_r(v846, v159);
																									v865 = any(&v864);
																									if v865 {
																										v869 = bsl_r(v864, add_r(v812, splat(1u32 as u32)), v812);
																										(v811, v812, v813) = (v864, v869, v863);
																										continue 'l125;
																									} else {
																										v816 = v863;
																										break 'b133;
																									}
																								} else {
																									v816 = v813;
																									break 'b133;
																								}
																							} else {
																								v816 = v813;
																								break 'b133;
																							}
																						}
																						'b138: {
																							sta_u32(add64(v183, cat_w(add_r(v750, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v792, v816);
																							v821 = ceq_r(v816, splat(4294967295u32 as u32));
																							v822 = ceq_r(v781, splat(0u32 as u32));
																							v824 = and_r(v821, v822);
																							v825 = and_r(v792, v824);
																							v827 = bsl_r(v825, add_r(v730, splat(1u32 as u32)), v730);
																							v830 = add64(v183, cat_w(add_r(v750, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
																							v831 = lda_u32(v830, v792);
																							v833 = cgt_r(v831, v731);
																							v834 = and_r(v792, v833);
																							v835 = lda_u32(v830, v834);
																							v836 = bsl_r(v834, v835, v731);
																							v837 = v822;
																							v838 = and_r(v792, v837);
																							v839 = bic_r(v792, v837);
																							v840 = any(&v838);
																							if v840 {
																								v873 = bsl_r(v838, add_r(v732, splat(1u32 as u32)), v732);
																								sta_u32(add64(v183, cat_w(add_r(v188, mul_r(splat(4u32 as u32), v732)), R([vdupq_n_u32(0); 2]))), v838, v745);
																								v881 = v873;
																								break 'b138;
																							} else {
																								v881 = v732;
																								break 'b138;
																							}
																						}
																						'b143: {
																							v882 = any(&v839);
																							if v882 {
																								'b144: {
																									v885 = ceq_r(v781, splat(1u32 as u32));
																									v886 = and_r(v839, v885);
																									v887 = bic_r(v839, v885);
																									v888 = any(&v886);
																									if v888 {
																										v897 = bsl_r(v886, add_r(v733, splat(1u32 as u32)), v733);
																										sta_u32(add64(v183, cat_w(add_r(v619, mul_r(splat(4u32 as u32), v733)), R([vdupq_n_u32(0); 2]))), v886, v745);
																										v905 = v897;
																										break 'b144;
																									} else {
																										v905 = v733;
																										break 'b144;
																									}
																								}
																								v906 = any(&v887);
																								if v906 {
																									'b157: {
																										v908 = ceq_r(v781, splat(2u32 as u32));
																										v909 = v908;
																										v910 = and_r(v887, v909);
																										v911 = any(&v910);
																										if v911 {
																											'b162: {
																												v917 = lda_u32(add64(v183, cat_w(add_r(v755, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v910);
																												v918 = lda_u32(v797, v910);
																												v919 = ceq_r(v917, v918);
																												v920 = v919;
																												v921 = bic_r(v910, v920);
																												v922 = any(&v921);
																												if v922 {
																													v931 = (l64(v183)[first(&v921)] as u64);
																													v932 = (words2(v184)[first(&v921)] as u32);
																													v933 = (words2(v186)[first(&v921)] as u32);
																													v934 = (words2(v917)[first(&v921)] as u32);
																													v935 = (words2(v918)[first(&v921)] as u32);
																													v936 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v921, v931, v932, v933, v934, v935);
																													v937 = bsl_r(v921, splat(if v936 { u32::MAX } else { 0 }), v919);
																													v940 = v937;
																													break 'b162;
																												} else {
																													v940 = v919;
																													break 'b162;
																												}
																											}
																											v941 = bsl_r(v910, v940, v908);
																											v925 = v941;
																											break 'b157;
																										} else {
																											v925 = v908;
																											break 'b157;
																										}
																									}
																									'b165: {
																										v926 = v925;
																										v927 = and_r(v887, v926);
																										v928 = bic_r(v887, v926);
																										v929 = any(&v927);
																										if v929 {
																											v944 = bsl_r(v927, add_r(v734, splat(1u32 as u32)), v734);
																											sta_u32(add64(v183, cat_w(add_r(v621, mul_r(splat(4u32 as u32), v734)), R([vdupq_n_u32(0); 2]))), v927, v745);
																											v952 = v944;
																											break 'b165;
																										} else {
																											v952 = v734;
																											break 'b165;
																										}
																									}
																									v953 = any(&v928);
																									if v953 {
																										'b170: {
																											v955 = and_r(v928, v909);
																											v956 = bic_r(v928, v909);
																											v957 = any(&v955);
																											if v957 {
																												v961 = bsl_r(v955, add_r(v735, splat(1u32 as u32)), v735);
																												sta_u32(add64(v183, cat_w(add_r(v621, mul_r(splat(4u32 as u32), v735)), R([vdupq_n_u32(0); 2]))), v955, v745);
																												v969 = v961;
																												break 'b170;
																											} else {
																												v969 = v735;
																												break 'b170;
																											}
																										}
																										v970 = any(&v956);
																										if v970 {
																											v973 = bsl_r(v956, add_r(v736, splat(1u32 as u32)), v736);
																											sta_u32(add64(v183, cat_w(add_r(v623, mul_r(splat(4u32 as u32), v736)), R([vdupq_n_u32(0); 2]))), v956, v745);
																											(v891, v892, v893, v894) = (v905, v952, v969, v973);
																											break 'b143;
																										} else {
																											(v891, v892, v893, v894) = (v905, v952, v969, v736);
																											break 'b143;
																										}
																									} else {
																										(v891, v892, v893, v894) = (v905, v952, v735, v736);
																										break 'b143;
																									}
																								} else {
																									(v891, v892, v893, v894) = (v905, v734, v735, v736);
																									break 'b143;
																								}
																							} else {
																								(v891, v892, v893, v894) = (v733, v734, v735, v736);
																								break 'b143;
																							}
																						}
																						(v981, v982, v983) = (v792, splat(0u32 as u32), v755);
																						'l145: loop {
																							'b154: {
																								v984 = any(&v981);
																								if v984 {
																									v989 = clt_r(v982, v754);
																									v990 = and_r(v981, v989);
																									v991 = any(&v990);
																									if v991 {
																										v997 = lda_u32(add64(v183, cat_w(add_r(v983, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v990);
																										v1002 = bsl_r(v990, add_r(v983, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v997)))), v983);
																										v1003 = bic_r(v990, v159);
																										v1004 = any(&v1003);
																										if v1004 {
																											v1008 = bsl_r(v1003, add_r(v982, splat(1u32 as u32)), v982);
																											(v981, v982, v983) = (v1003, v1008, v1002);
																											continue 'l145;
																										} else {
																											v986 = v1002;
																											break 'b154;
																										}
																									} else {
																										v986 = v983;
																										break 'b154;
																									}
																								} else {
																									v986 = v983;
																									break 'b154;
																								}
																							}
																							if v711 {
																								v1013 = add64(v183, cat_w(add_r(v986, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
																								v1014 = lda_u32(v1013, v792);
																								sta_u32(v1013, v792, orr_r(v1014, splat(16777216u32 as u32)));
																								(v801, v802, v803, v804, v805, v806, v807) = (v827, v836, v881, v891, v892, v893, v894);
																								break 'b126;
																							} else {
																								(v801, v802, v803, v804, v805, v806, v807) = (v827, v836, v881, v891, v892, v893, v894);
																								break 'b126;
																							}
																						}
																					}
																				} else {
																					(v801, v802, v803, v804, v805, v806, v807) = (v730, v731, v732, v733, v734, v735, v736);
																					break 'b126;
																				}
																			}
																			v808 = bic_r(v741, v159);
																			v809 = any(&v808);
																			if v809 {
																				v1020 = bsl_r(v808, add_r(v727, splat(1u32 as u32)), v727);
																				(v726, v727, v728, v729, v730, v731, v732, v733, v734, v735, v736) = (v808, v1020, v781, v780, v801, v802, v803, v804, v805, v806, v807);
																				continue 'l104;
																			} else {
																				(v714, v715, v716, v717, v718, v719, v720, v721, v722) = (v781, v780, v801, v802, v803, v804, v805, v806, v807);
																				break 'b105;
																			}
																		} else {
																			(v714, v715, v716, v717, v718, v719, v720, v721, v722) = (v728, v729, v730, v731, v732, v733, v734, v735, v736);
																			break 'b105;
																		}
																	} else {
																		(v714, v715, v716, v717, v718, v719, v720, v721, v722) = (v728, v729, v730, v731, v732, v733, v734, v735, v736);
																		break 'b105;
																	}
																}
															} else {
																(v714, v715, v716, v717, v718, v719, v720, v721, v722) = (v632, v633, v634, v635, v636, v637, v638, v639, v640);
																break 'b105;
															}
														}
														v723 = bic_r(v652, v159);
														v724 = any(&v723);
														if v724 {
															v1024 = bsl_r(v723, add_r(v627, splat(1u32 as u32)), v627);
															(v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v723, v1024, v699, v700, v701, v702, v714, v715, v716, v717, v718, v719, v720, v721, v722);
															continue 'l74;
														} else {
															(v643, v644, v645, v646, v647, v648) = (v699, v717, v716, v700, v701, v702);
															break 'b85;
														}
													} else {
														(v643, v644, v645, v646, v647, v648) = (v628, v635, v634, v629, v630, v631);
														break 'b85;
													}
												} else {
													(v643, v644, v645, v646, v647, v648) = (v628, v635, v634, v629, v630, v631);
													break 'b85;
												}
											}
											if v161 {
												'b100: {
													v1027 = add64(v183, splat64(476u64 as u64));
													v1028 = (l64(v183)[first(&v160)] as u64);
													v1029 = (words2(v184)[first(&v160)] as u32);
													v1030 = ib171b242c20e8e4a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, v1028, v1029);
													sta_u32(v1027, v160, splat(v1030 as u32));
													sta_u32(add64(v183, splat64(460u64 as u64)), v160, v643);
													sta_u32(add64(v183, splat64(496u64 as u64)), v160, v644);
													sta_u32(add64(v183, splat64(500u64 as u64)), v160, v433);
													sta_u32(v187, v160, v188);
													sta_u32(add64(v183, splat64(512u64 as u64)), v160, v434);
													sta_u32(add64(v183, splat64(516u64 as u64)), v160, v619);
													sta_u32(add64(v183, splat64(520u64 as u64)), v160, v435);
													sta_u32(add64(v183, splat64(524u64 as u64)), v160, v621);
													sta_u32(add64(v183, splat64(528u64 as u64)), v160, v437);
													sta_u32(add64(v183, splat64(532u64 as u64)), v160, v623);
													sta_u32(add64(v183, splat64(508u64 as u64)), v160, v645);
													sta_u32(add64(v183, splat64(536u64 as u64)), v160, v436);
													v1056 = cne_r(v646, splat(0u32 as u32));
													v1057 = and_r(v160, v1056);
													v1058 = any(&v1057);
													if v1058 {
														sta_u32(add64(v183, splat64(464u64 as u64)), v1057, v646);
														sta_u32(add64(v183, splat64(468u64 as u64)), v1057, v647);
														sta_u32(add64(v183, splat64(472u64 as u64)), v1057, v648);
														break 'b100;
													} else {
														break 'b100;
													}
												}
												v1069 = add64(v128, splat64(412u64 as u64));
												v1071 = lda_u32(add64(v183, splat64(492u64 as u64)), v160);
												sta_u32(v1069, v160, sub_r(v1071, splat(320u32 as u32)));
												v1075 = cne_r(v643, splat(0u32 as u32));
												v1076 = and_r(v160, v1075);
												v1077 = any(&v1076);
												if v1077 {
													v1079 = add64(v128, splat64(360u64 as u64));
													sta_u32(v1079, v1076, orr_r(splat(2147483648u32 as u32), v646));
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
	} else {
		i221413b0bafbe94e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v26, a0, a1, a2, v83, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_step`, called.
pub(super) unsafe fn i068f508edfe86a40(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, splat(0u32 as u32), v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(v25, a2);
				v34 = and_r(v31, clt_r(v25, v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v51 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v35, v51, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `merge_encruns_items`'s chunk of every lane.
pub(super) unsafe fn i06918d6149ceeaca(cx: Cx) {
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
	ie3196884399efb26(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

