//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `house_header_inner`, called.
pub(super) unsafe fn i099b8f1ade8639b4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v142: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v143: R<2>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v151: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v288: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v292: u64;
	v36 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v92 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(8u32) as u32), a28);
			v119 = (((v110.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v114, splat(v119 as u32));
			v121 = v120;
			v122 = bic_r(v36, v121);
			v123 = any(&v122);
			if v123 {
				'b8: {
					v126 = (((v111.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v127 = (v126 != 0u32);
					if v127 {
						v142 = splat(if v127 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v138 = (((v111.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v140 = bsl_r(v122, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v142 = v140;
						break 'b8;
					}
				}
				v143 = bsl_r(v122, v142, v120);
				v130 = v143;
				break 'b7;
			} else {
				v130 = v120;
				break 'b7;
			}
		}
		v131 = v130;
		v132 = and_r(v36, v131);
		v133 = bic_r(v36, v132);
		v134 = any(&v133);
		if v134 {
			v146 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v146);
			i474d9280e17233c0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v147, v103.wrapping_add(16u64), 16u32);
			v151 = (((v103.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
			if ((((v151.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v157 = v100.wrapping_add(8u64);
				v158 = (((v157 as u64)) as *const u32).read_unaligned();
				v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v158);
				(((v159.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
				v162 = (((v157 as u64)) as *const u32).read_unaligned();
				v163 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v162);
				(((v163.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
				v166 = (((v157 as u64)) as *const u32).read_unaligned();
				v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v166);
				(((v167.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v170 = (((v157 as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v170);
				(((v171.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v174 = (((v157 as u64)) as *const u32).read_unaligned();
				v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v174);
				(((v175.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v178 = (((v157 as u64)) as *const u32).read_unaligned();
				v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v178);
				(((v179.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v182 = (((v157 as u64)) as *const u32).read_unaligned();
				v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v182);
				(((v183.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v186 = (((v157 as u64)) as *const u32).read_unaligned();
				v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v186);
				(((v187.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v190 = (((v157 as u64)) as *const u32).read_unaligned();
				v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v190);
				(((v191.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
				v194 = (((v157 as u64)) as *const u32).read_unaligned();
				v195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v194);
				(((v195.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
				v198 = (((v157 as u64)) as *const u32).read_unaligned();
				v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v198);
				(((v199.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v202 = (((v157 as u64)) as *const u32).read_unaligned();
				v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v202);
				(((v203.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v206 = (((v157 as u64)) as *const u32).read_unaligned();
				v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v206);
				(((v207.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v210 = (((v157 as u64)) as *const u32).read_unaligned();
				v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v210);
				(((v211.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
				v214 = (((v157 as u64)) as *const u32).read_unaligned();
				v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v214);
				(((v215.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v218 = (((v157 as u64)) as *const u32).read_unaligned();
				v219 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v218);
				(((v219.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v222 = (((v157 as u64)) as *const u32).read_unaligned();
				v223 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v222);
				(((v223.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v226 = (((v157 as u64)) as *const u32).read_unaligned();
				v227 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v226);
				(((v227.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = (((v157 as u64)) as *const u32).read_unaligned();
				v231 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v230);
				(((v231.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v234 = (((v157 as u64)) as *const u32).read_unaligned();
				v235 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v234);
				(((v235.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v238 = (((v157 as u64)) as *const u32).read_unaligned();
				v239 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v238);
				(((v239.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v242 = (((v157 as u64)) as *const u32).read_unaligned();
				v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v242);
				(((v243.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v246 = (((v157 as u64)) as *const u32).read_unaligned();
				v247 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v246);
				(((v247.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v250 = (((v157 as u64)) as *const u32).read_unaligned();
				v251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v250);
				(((v251.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v254 = (((v157 as u64)) as *const u32).read_unaligned();
				v255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v254);
				(((v255.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v258 = (((v157 as u64)) as *const u32).read_unaligned();
				v259 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v258);
				(((v259.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v262 = (((v157 as u64)) as *const u32).read_unaligned();
				v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v262);
				(((v263.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v266 = (((v157 as u64)) as *const u32).read_unaligned();
				v267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v266);
				(((v267.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v270 = (((v157 as u64)) as *const u32).read_unaligned();
				v271 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v270);
				(((v271.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v274 = (((v157 as u64)) as *const u32).read_unaligned();
				v275 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v274);
				(((v275.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v278 = (((v157 as u64)) as *const u32).read_unaligned();
				v279 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v278);
				(((v279.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v282 = (((v157 as u64)) as *const u32).read_unaligned();
				v283 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v282);
				(((v283.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v286 = (((v157 as u64)) as *const u32).read_unaligned();
				v287 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v86, v286);
				v288 = (((v86 as u64)) as *const u64).read_unaligned();
				v289 = (((v157 as u64)) as *const u32).read_unaligned();
				v290 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v288, v289);
				v292 = (((v290.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v287, v292);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_tape_first_child`, called.
pub(super) unsafe fn i0a2cd4c5ec659fee(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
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
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i48a12f6dd3c69d66(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i280270999b9ea18c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i7caff1996d8e4284(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `runs_same`, called.
pub(super) unsafe fn i0a3c009a254365c0(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v22: R<2>;
	let mut v43: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v10 = false;
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(v14, v15, v16, v17) = (v3, splat(0u32 as u32), splat(if v10 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, splat(v12 as u32));
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, a1, v15);
					v32 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, a2, v15);
					v34 = ne64(v31, v32);
					v35 = and_r(v27, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v16);
					v37 = orr_r(v17, v35);
					v38 = bic_r(v27, v37);
					v39 = any(&v38);
					if v39 {
						v43 = bsl_r(v38, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v38, v43, v36, v37);
						continue 'l1;
					} else {
						(v20, v21) = (v37, v36);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `k0_atom`, called.
pub(super) unsafe fn i0a59a910d40f05da(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: i64, a5: R<2>, a6: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v23: i64;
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
		v14 = if71b4c5839afa797(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v13, splat64(a6 as u64));
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
				v23 = (a2 as i64);
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
				i85dc4cf0dfd209ca(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, splat64(v22 as u64), splat64(v23 as u64), v24, v25, splat64(a4 as u64), v26);
				v28 = i2df99613bb5a6aed(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = ib2ba877f08f066ba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, splat(a2 as u32), a3, v28, a6);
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

/// `cache_is_key`, called.
pub(super) unsafe fn i0a72cb8b1571c115(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v83: R<2>;
	'b5: {
		v3 = k;
		v11 = 0u32;
		v15 = (l64(a4)[first(&v3) & 7] as u64);
		v17 = eq64(a4, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v22 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
			v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
			v24 = cne_r(v23, a2);
			v25 = v24;
			v26 = bic_r(v3, v25);
			v27 = add_r(a1, splat(4u32 as u32));
			v30 = ld_u32(base_on(&v26, 0u64.wrapping_add((a0 as u64))), ix_on(v26, v27), 1);
			v33 = orr_r(v24, cne_r(v30, splat(a3 as u32)));
			v34 = and_r(v3, v33);
			v35 = bic_r(v3, v34);
			v36 = any(&v35);
			if v36 {
				(v44, v45, v46, v47, v48) = (v35, splat(0u32 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v34);
				'l6: loop {
					'b11: {
						v49 = any(&v44);
						if v49 {
							v57 = clt_r(v45, splat(a3 as u32));
							v58 = and_r(v44, v57);
							v59 = any(&v58);
							if v59 {
								v62 = add64(v22, splat64(8u64 as u64));
								v66 = lda_u16(add64(v62, cat_w(mul_r(splat(2u32 as u32), v45), R([vdupq_n_u32(0); 2]))), v58);
								v68 = bsl_r(v58, v66, v46);
								v72 = lda_u32(add64(a4, mul64(cat_w(v45, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v58);
								v74 = cne_r(v68, v72);
								v75 = and_r(v58, v74);
								v76 = bsl_r(v75, splat(if false { u32::MAX } else { 0 }), v47);
								v77 = orr_r(v48, v75);
								v78 = bic_r(v58, v77);
								v79 = any(&v78);
								if v79 {
									v83 = bsl_r(v78, add_r(v45, splat(1u32 as u32)), v45);
									(v44, v45, v46, v47, v48) = (v78, v83, v68, v76, v77);
									continue 'l6;
								} else {
									(v51, v52) = (v77, v76);
									break 'b11;
								}
							} else {
								(v51, v52) = (v48, v47);
								break 'b11;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b11;
						}
					}
					v53 = bic_r(v35, v51);
					v54 = bsl_r(v53, splat(if true { u32::MAX } else { 0 }), v52);
					v40 = v54;
					break 'b5;
				}
			} else {
				v40 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v38 = i23bbddd1d09a7882(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, a0, a1, a2, a3, v15);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `own_get`, called.
pub(super) unsafe fn i0aae232a5a31e4b8(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: i64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	'b5: {
		v0 = k;
		v9 = 0i64;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v19 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
				v20 = v19;
				v21 = and_r(v0, v20);
				v22 = bic_r(v0, v20);
				v23 = any(&v21);
				if v23 {
					v29 = add64(a0, splat64(32u64 as u64));
					v31 = lda_u64(add64(a0, splat64(8u64 as u64)), v21);
					v33 = lda_u32(add64(a0, splat64(20u64 as u64)), v21);
					v38 = lda_u32(add64(v31, cat_w(add_r(v33, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v21);
					v39 = ib032ede969fb31e4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v21, v29, v38, a2);
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v43 = any(&v22);
			if v43 {
				v45 = lda_u64(a0, v22);
				v47 = lda_u32(add64(a0, splat64(16u64 as u64)), v22);
				v49 = i2f94043841dfe238(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v22, v45, add_r(v47, splat(40u32 as u32)), a1, a2);
				v51 = bsl_w(v22, v49, v42);
				v27 = v51;
				break 'b5;
			} else {
				v27 = v42;
				break 'b5;
			}
		} else {
			v25 = i83588618e830b65d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `clif_f16_columns`, called.
pub(super) unsafe fn i0affef1396504908(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v30 = lda_u32(add64(a1, splat64((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i62aec9a94da93022(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe fn i0b12af8cc09235ac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v20: R<4>;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = ibf19862febecc379(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
		v15 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
		v20 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v13 as u32)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return and_r(v20, splat64(v30 as u64));
}

/// `merge_xpasses`'s chunk of every lane.
pub(super) unsafe fn i0b3831cd2cfdd4df(cx: Cx) {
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
	i7b76112323f2c019(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `blooms_n`, called.
pub(super) unsafe fn i0b4bfaabadba1270(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: u32;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	'b4: {
		v1 = k;
		v4 = 0u32;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			(v19, v20, v21, v22, v23) = (v1, splat(0u32 as u32), splat(v4 as u32), splat(v4 as u32), splat(0u32 as u32));
			'l3: loop {
				v24 = any(&v19);
				if v24 {
					v27 = lda_u32(add64(a0, splat64(24u64 as u64)), v19);
					v29 = clt_r(v20, v27);
					v30 = and_r(v19, v29);
					v31 = any(&v30);
					if v31 {
						v38 = lda_u32(add64(a0, cat_w(add_r(splat(64u32 as u32), mul_r(v20, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v30);
						v39 = bsl_r(v30, v38, v21);
						v41 = ceq_r(v39, splat(16u32 as u32));
						v42 = and_r(v30, v41);
						v43 = bic_r(v30, v41);
						v45 = bsl_r(v43, splat(0u32 as u32), bsl_r(v42, splat(1u32 as u32), v22));
						v47 = bsl_r(v30, add_r(v23, v45), v23);
						if v31 {
							v51 = bsl_r(v30, add_r(v20, splat(1u32 as u32)), v20);
							(v19, v20, v21, v22, v23) = (v30, v51, v39, v45, v47);
							continue 'l3;
						} else {
							v17 = v47;
							break 'b4;
						}
					} else {
						v17 = v23;
						break 'b4;
					}
				} else {
					v17 = v23;
					break 'b4;
				}
			}
		} else {
			v15 = i7ca2e0a95151121e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8);
			v17 = splat(v15 as u32);
			break 'b4;
		}
	}
	return v17;
}

/// `wv_level`, called.
pub(super) unsafe fn i0b6e5793a7b1a56c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v13: R<2>;
	let mut v16: u32;
	let mut v19: i64;
	let mut v32: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v105: R<4>;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v403: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: u32;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: u32;
	let mut v259: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v320: R<4>;
	let mut v321: R<4>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v336: R<4>;
	let mut v337: R<4>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v348: R<2>;
	let mut v352: R<2>;
	let mut v353: R<4>;
	let mut v354: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v359: R<4>;
	let mut v360: R<4>;
	let mut v363: R<4>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<4>;
	let mut v366: bool;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v372: u32;
	let mut v373: R<2>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v19 = 0i64;
	v32 = false;
	v33 = 0u64;
	v34 = (((a3 as u64)) as *const u64).read_unaligned();
	v36 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v37 = a4.wrapping_add(324u64);
	v38 = (((v37 as u64)) as *const u32).read_unaligned();
	v42 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v38 as u32), a5), splat(0u32 as u32))));
	v45 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v42), 1);
	v47 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v49 = add_r(splat(v47 as u32), mul_r(splat(4u32 as u32), v45));
	v52 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v49), 1);
	v53 = add_r(v52, splat(24u32 as u32));
	v56 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v53), 1);
	v57 = fla((cx.fp as u64).wrapping_add(8704), 256);
	v58 = fla((cx.fp as u64).wrapping_add(35840), 256);
	cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 256), [(a0 as u64); 8], &v5, 176);
	v60 = fla((cx.fp as u64).wrapping_add(36016), 256);
	{ let i = words2(iota(0)); stj_u64(v5, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(36016)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(36024), 256);
	{ let i = words2(iota(0)); stj_u64(v5, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(36024)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(36032), 256);
	{ let i = words2(iota(0)); stj_u64(v5, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(36032)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(36040), 256);
	{ let i = words2(iota(0)); stj_u32(v5, a5, |j| (((cx.fp as u64).wrapping_add(36040)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(35840).wrapping_add(208u64), iota(0), 256), [(a3 as u64); 8], &v5, 48);
	v70 = fla((cx.fp as u64).wrapping_add(44032), 256);
	cpyb((cx.fp as u64).wrapping_add(44032), (cx.fp as u64).wrapping_add(35840), &v5, 256);
	v72 = fla((cx.fp as u64).wrapping_add(16896), 256);
	cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(44032), &v5, 256);
	cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(16896), &v5, 256);
	(v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v5, splat(0u32 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), v13, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v33 as u64), splat(v16 as u32), splat64(v19 as u64), splat64(v33 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v103 = any(&v76);
			if v103 {
				v109 = clt_r(v77, v56);
				v110 = and_r(v76, v109);
				v111 = any(&v110);
				if v111 {
					'b11: {
						v114 = i068f508edfe86a40(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v110, a1, v45, v77);
						v116 = add64(splat64(a1 as u64), cat_w(v114, R([vdupq_n_u32(0); 2])));
						v117 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v110, v114), 1);
						v118 = bsl_r(v110, v117, v78);
						v119 = ceq_r(v118, splat(6u32 as u32));
						v122 = bsl_r(v110, orr_r(v119, ceq_r(v118, splat(8u32 as u32))), v79);
						v123 = v122;
						v124 = and_r(v110, v123);
						v125 = orr_r(v80, v124);
						v126 = bic_r(v110, v125);
						v127 = any(&v126);
						if v127 {
							'b12: {
								v130 = add_r(v114, splat(24u32 as u32));
								v132 = add64(splat64(a1 as u64), cat_w(v130, R([vdupq_n_u32(0); 2])));
								v133 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v126, v130), 1);
								v134 = bsl_r(v126, v133, v81);
								v135 = ceq_r(v134, splat(4294967295u32 as u32));
								v136 = v135;
								v137 = bic_r(v126, v136);
								v138 = any(&v137);
								if v138 {
									v164 = add_r(v114, splat(12u32 as u32));
									v167 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v137, v164), 1);
									v169 = bsl_r(v137, and_r(v167, splat(255u32 as u32)), v82);
									v171 = bsl_r(v137, cne_r(v169, splat(255u32 as u32)), v135);
									(v174, v175) = (v171, v169);
									break 'b12;
								} else {
									(v174, v175) = (v135, v82);
									break 'b12;
								}
							}
							'b17: {
								v176 = v174;
								v177 = bic_r(v126, v176);
								v178 = any(&v177);
								if v178 {
									v180 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v177, v114), 1);
									v181 = bsl_r(v177, v180, v83);
									v183 = bsl_r(v177, ceq_r(v181, splat(7u32 as u32)), v174);
									(v186, v187) = (v183, v181);
									break 'b17;
								} else {
									(v186, v187) = (v174, v83);
									break 'b17;
								}
							}
							v188 = v186;
							v189 = and_r(v126, v188);
							v190 = bic_r(v126, v189);
							v191 = any(&v190);
							if v191 {
								'b22: {
									v193 = add_r(v114, splat(4u32 as u32));
									v196 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v190, v193), 1);
									v197 = bsl_r(v190, v196, v84);
									v198 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v190, a2, v197);
									v199 = ceq_r(v198, splat(4294967295u32 as u32));
									v200 = v199;
									v201 = bic_r(v190, v200);
									v202 = any(&v201);
									if v202 {
										v208 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v198), splat(4u32 as u32))));
										v211 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v201, v208), 1);
										v212 = bsl_r(v201, v211, v85);
										v214 = bsl_r(v201, ceq_r(v212, splat(4294967295u32 as u32)), v199);
										(v217, v218) = (v214, v212);
										break 'b22;
									} else {
										(v217, v218) = (v199, v85);
										break 'b22;
									}
								}
								'b25: {
									v219 = v217;
									v220 = bic_r(v190, v219);
									v221 = any(&v220);
									if v221 {
										v226 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v198), splat(4u32 as u32))));
										v229 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v220, v226), 1);
										v230 = bsl_r(v220, v229, v86);
										v232 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v235 = add_r(add_r(splat(v232 as u32), mul_r(splat(128u32 as u32), v230)), splat(8u32 as u32));
										v238 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v220, v235), 1);
										v240 = bsl_r(v220, cne_r(v238, splat(0u32 as u32)), v87);
										v242 = bsl_r(v220, ceq_r(v240, R([vdupq_n_u32(0); 2])), v217);
										(v245, v246, v247) = (v242, v230, v240);
										break 'b25;
									} else {
										(v245, v246, v247) = (v217, v86, v87);
										break 'b25;
									}
								}
								v248 = v245;
								v249 = and_r(v190, v248);
								v250 = orr_r(v189, v249);
								v251 = bic_r(v190, v125);
								v252 = bic_r(v251, v250);
								v253 = any(&v252);
								if v253 {
									'b30: {
										v255 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v252, v130), 1);
										v256 = bsl_r(v252, v255, v88);
										v257 = add_r(splat(4u32 as u32), v256);
										v258 = (((v37 as u64)) as *const u32).read_unaligned();
										v259 = bsl_r(v252, splat(v258 as u32), v89);
										v264 = bsl_r(v252, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v259, a5), v257))), v90);
										v267 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v252, v264), 1);
										v268 = add_r(v114, splat(12u32 as u32));
										v270 = add64(splat64(a1 as u64), cat_w(v268, R([vdupq_n_u32(0); 2])));
										v271 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v252, v268), 1);
										v274 = bsl_r(v252, and_r(R(core::array::from_fn(|r| vshlq_u32(v271.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v91);
										v276 = ceq_r(v274, splat(2u32 as u32));
										v277 = and_r(v252, v276);
										v278 = bic_r(v252, v276);
										v279 = any(&v277);
										if v279 {
											v282 = if0cc618b24a73e89(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v277, a2, a3, v198);
											v283 = bsl_r(v277, v282, v92);
											v286 = v283;
											break 'b30;
										} else {
											v286 = v92;
											break 'b30;
										}
									}
									'b33: {
										v287 = bsl_r(v278, splat(4294967295u32 as u32), v286);
										v288 = ceq_r(v287, splat(4294967295u32 as u32));
										v291 = and_r(v288, cne_r(and_r(v267, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v292 = v291;
										v293 = and_r(v252, v292);
										v294 = any(&v293);
										if v294 {
											v296 = id930446662487097(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v293, a2, a3, v198);
											v298 = bsl_r(v293, cne_r(v296, splat(4294967295u32 as u32)), v291);
											v301 = v298;
											break 'b33;
										} else {
											v301 = v291;
											break 'b33;
										}
									}
									'b36: {
										v302 = v301;
										v303 = and_r(v252, v302);
										v304 = bic_r(v252, v302);
										v305 = any(&v303);
										if v305 {
											v307 = id930446662487097(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v303, a2, a3, v198);
											v308 = id930446662487097(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v303, a2, a3, v198);
											v309 = add_r(splat(v36 as u32), v308);
											v313 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v303, v309), 4);
											v314 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v303, a0, v313);
											v315 = bsl_w(v303, v314, v93);
											v317 = lda_u32(add64(v315, splat64(344u64 as u64)), v303);
											v318 = bsl_r(v303, v317, v94);
											v320 = ic42467e8ea757b45(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v303, a0, a3, v307, v267, sub_r(v318, splat(1u32 as u32)));
											v321 = bsl_w(v303, v320, v95);
											(v324, v325, v326) = (v321, v315, v318);
											break 'b36;
										} else {
											(v324, v325, v326) = (v95, v93, v94);
											break 'b36;
										}
									}
									'b41: {
										v327 = any(&v304);
										if v327 {
											'b42: {
												v330 = cne_r(v287, splat(4294967295u32 as u32));
												v331 = and_r(v304, v330);
												v332 = bic_r(v304, v330);
												v333 = any(&v331);
												if v333 {
													v348 = add_r(splat(v36 as u32), v287);
													v352 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v331, v348), 4);
													v353 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v331, a0, v352);
													v354 = bsl_w(v331, v353, v96);
													v356 = lda_u32(add64(v354, splat64(344u64 as u64)), v331);
													v357 = bsl_r(v331, v356, v97);
													v359 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v331, v354, v267, sub_r(v357, splat(1u32 as u32)));
													v360 = bsl_w(v331, v359, v324);
													(v363, v364, v365) = (v360, v354, v357);
													break 'b42;
												} else {
													(v363, v364, v365) = (v324, v96, v97);
													break 'b42;
												}
											}
											v366 = any(&v332);
											if v366 {
												v368 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v332, v268), 1);
												v371 = bsl_r(v332, and_r(R(core::array::from_fn(|r| vshlq_u32(v368.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v98);
												v372 = (((v37 as u64)) as *const u32).read_unaligned();
												v373 = bsl_r(v332, splat(v372 as u32), v99);
												v378 = bsl_r(v332, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v373, a5), splat(2u32 as u32)))), v100);
												v381 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v332, v378), 1);
												v383 = i96a85e90b4e38617(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v332, v57, v198, v371, v381);
												v387 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v198), splat(1u32 as u32))));
												v390 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v332, v387), 1);
												v391 = bsl_r(v332, v390, v101);
												v392 = sub_r(v391, splat(1u32 as u32));
												v393 = i15b0aec17bb431b2(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v332, a0, v383, v267);
												v394 = fla((cx.fp as u64).wrapping_add(34048), 80);
												i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v332, a0, v393);
												v396 = fla((cx.fp as u64).wrapping_add(46080), 80);
												cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(46080), &v332, 80);
												v398 = i2cbf7ba86d929920(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v332, v394, v267, v392);
												v399 = bsl_w(v332, v398, v363);
												(v336, v337, v338, v339, v340, v341, v342) = (v399, v364, v365, v371, v373, v378, v391);
												break 'b41;
											} else {
												(v336, v337, v338, v339, v340, v341, v342) = (v363, v364, v365, v98, v99, v100, v101);
												break 'b41;
											}
										} else {
											(v336, v337, v338, v339, v340, v341, v342) = (v324, v96, v97, v98, v99, v100, v101);
											break 'b41;
										}
									}
									v344 = lt64s(v102, v336);
									v345 = and_r(v252, v344);
									v346 = bsl_w(v345, v336, v102);
									(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v134, v175, v187, v197, v218, v246, v247, v256, v259, v264, v274, v287, v325, v326, v336, v337, v338, v339, v340, v341, v342, v346);
									break 'b11;
								} else {
									(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v134, v175, v187, v197, v218, v246, v247, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
									break 'b11;
								}
							} else {
								(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v134, v175, v187, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
								break 'b11;
							}
						} else {
							(v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162) = (v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
							break 'b11;
						}
					}
					if v127 {
						v403 = bsl_r(v126, add_r(v77, splat(1u32 as u32)), v77);
						(v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v126, v403, v118, v122, v125, v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162);
						continue 'l1;
					} else {
						v105 = v162;
						break 'b6;
					}
				} else {
					v105 = v102;
					break 'b6;
				}
			} else {
				v105 = v102;
				break 'b6;
			}
		}
		return add64(v105, splat64((1i64 as i64) as u64));
	}
}

/// `merge_count_items`'s chunk of every lane.
pub(super) unsafe fn i0b741c7ba246bc4f(cx: Cx) {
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
	i0f433835753806b5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ic_data`, called.
#[inline]
pub(super) unsafe fn i0b9b152169375139(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `rr_view`, called.
pub(super) unsafe fn i0ba56d3dad366b63(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v24: R<2>;
	let mut v29: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v82: u32;
	let mut v57: u32;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v175: u32;
	let mut v176: R<2>;
	let mut v187: R<2>;
	let mut v167: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: u32;
	let mut v185: R<2>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v204: R<4>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v214: u32;
	let mut v222: u32;
	let mut v223: R<2>;
	let mut v227: R<4>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v236: R<4>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v246: u32;
	v24 = k;
	v29 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			sta_u32(add64(a2, splat64((((v50 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
			v55 = any(&v24);
			if v55 {
				v82 = v50.wrapping_add(1u32);
				if v55 {
					if ((v82 < 34u32)) {
						v50 = v82;
						continue 'l1;
					} else {
						v57 = v82;
						break 'b6;
					}
				} else {
					v57 = v82;
					break 'b6;
				}
			} else {
				v57 = v50;
				break 'b6;
			}
		}
		'b11: {
			v58 = add64(a2, splat64(4u64 as u64));
			v60 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
			sta_u32(v58, v24, v60);
			sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
			sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
			v66 = add64(a2, splat64(92u64 as u64));
			v68 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
			sta_u32(v66, v24, v68);
			v70 = add64(a2, splat64(100u64 as u64));
			v72 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
			sta_u32(v70, v24, add_r(v72, splat(1u32 as u32)));
			v76 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
			v77 = ceq_r(v76, splat(1414548820u32 as u32));
			v78 = v77;
			v79 = and_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v91 = lda_u32(add64(a0, splat64(4u64 as u64)), v79);
				v93 = bsl_r(v79, ceq_r(v91, splat(927092801u32 as u32)), v77);
				v96 = v93;
				break 'b11;
			} else {
				v96 = v77;
				break 'b11;
			}
		}
		'b14: {
			v97 = v96;
			v98 = and_r(v24, v97);
			v99 = bic_r(v24, v97);
			v100 = any(&v98);
			if v100 {
				v102 = add64(a0, splat64(60u64 as u64));
				v103 = lda_u32(v102, v98);
				v104 = ceq_r(v103, splat(1u32 as u32));
				sta_u32(add64(a2, splat64(12u64 as u64)), v98, splat(17u32 as u32));
				v107 = add64(a2, splat64(20u64 as u64));
				v109 = lda_u32(add64(a0, splat64(32u64 as u64)), v98);
				sta_u32(v107, v98, v109);
				v111 = add64(a2, splat64(24u64 as u64));
				v113 = lda_u32(add64(a0, splat64(36u64 as u64)), v98);
				sta_u32(v111, v98, v113);
				v115 = add64(a2, splat64(28u64 as u64));
				v117 = lda_u32(add64(a0, splat64(56u64 as u64)), v98);
				sta_u32(v115, v98, v117);
				v119 = add64(a2, splat64(32u64 as u64));
				v120 = lda_u32(v102, v98);
				sta_u32(v119, v98, v120);
				v122 = add64(a2, splat64(36u64 as u64));
				v124 = lda_u32(add64(a0, splat64(64u64 as u64)), v98);
				sta_u32(v122, v98, v124);
				v126 = add64(a2, splat64(40u64 as u64));
				v127 = v104;
				v128 = bic_r(v98, v127);
				sta_u32(v126, v98, bsl_r(v128, splat(15u32 as u32), splat(12u32 as u32)));
				v131 = add64(a2, splat64(44u64 as u64));
				sta_u32(v131, v98, bsl_r(v128, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
				v134 = add64(a2, splat64(96u64 as u64));
				v136 = lda_u32(add64(a0, splat64(40u64 as u64)), v98);
				sta_u32(v134, v98, v136);
				v139 = lda_u32(add64(a0, splat64(48u64 as u64)), v98);
				v140 = bsl_r(v98, v139, splat(v57 as u32));
				v143 = v140;
				break 'b14;
			} else {
				v143 = splat(v57 as u32);
				break 'b14;
			}
		}
		'b19: {
			v144 = any(&v99);
			if v144 {
				'b21: {
					v147 = lda_u8(add64(a0, splat64(36u64 as u64)), v99);
					v148 = v147;
					v150 = lda_u8(add64(a0, splat64(37u64 as u64)), v99);
					v151 = v150;
					v153 = lda_u8(add64(a0, splat64(38u64 as u64)), v99);
					v154 = v153;
					v156 = orr_r(v148, R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
					v158 = orr_r(v156, R(core::array::from_fn(|r| vshlq_u32(v154.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v160 = lda_u8(add64(a0, splat64(10u64 as u64)), v99);
					v163 = orr_r(v158, R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
					if v144 {
						(v175, v176) = (0u32, v163);
						'l20: loop {
							v180 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v175) as u64)) as u64)), v99);
							v181 = v180;
							v183 = 16u32.wrapping_add(4u32.wrapping_mul(v175));
							v185 = orr_r(v176, R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32((((v183 as u32) % 32) as i32))))));
							if v144 {
								v214 = v175.wrapping_add(1u32);
								if v144 {
									if ((v214 < 4u32)) {
										(v175, v176) = (v214, v185);
										continue 'l20;
									} else {
										v187 = v185;
										break 'b21;
									}
								} else {
									v187 = v185;
									break 'b21;
								}
							} else {
								v187 = v185;
								break 'b21;
							}
						}
					} else {
						v187 = v163;
						break 'b21;
					}
				}
				'b32: {
					sta_u32(add64(a2, splat64(12u64 as u64)), v99, splat(16u32 as u32));
					sta_u32(add64(a2, splat64(16u64 as u64)), v99, v187);
					v192 = add64(a2, splat64(20u64 as u64));
					v194 = lda_u32(add64(a0, splat64(44u64 as u64)), v99);
					sta_u32(v192, v99, v194);
					sta_u32(add64(a2, splat64(24u64 as u64)), v99, splat(1u32 as u32));
					v198 = add64(a2, splat64(28u64 as u64));
					v199 = add_r(splat(1u32 as u32), v148);
					sta_u32(v198, v99, v199);
					v201 = add64(a2, splat64(32u64 as u64));
					v202 = add_r(v199, v151);
					sta_u32(v201, v99, v202);
					v204 = add64(a2, splat64(36u64 as u64));
					sta_u32(v204, v99, add_r(v202, v154));
					v207 = add64(a2, splat64(40u64 as u64));
					v209 = lda_u32(add64(a0, splat64(40u64 as u64)), v99);
					sta_u32(v207, v99, v209);
					if v144 {
						(v222, v223) = (0u32, splat(v29 as u32));
						'l31: loop {
							v227 = add64(a2, splat64((((11u32.wrapping_add(v222) as u64)).wrapping_mul(4u64)) as u64));
							v232 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v222)) as u64)) as u64)), v99);
							v233 = bsl_r(v99, v232, v223);
							sta_u32(v227, v99, v233);
							if v144 {
								v246 = v222.wrapping_add(1u32);
								if v144 {
									if ((v246 < 8u32)) {
										(v222, v223) = (v246, v233);
										continue 'l31;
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
					} else {
						break 'b32;
					}
				}
				v236 = add64(a2, splat64(96u64 as u64));
				v238 = lda_u32(add64(a0, splat64(80u64 as u64)), v99);
				sta_u32(v236, v99, v238);
				v241 = lda_u32(add64(a0, splat64(84u64 as u64)), v99);
				v242 = bsl_r(v99, v241, v143);
				v166 = v242;
				break 'b19;
			} else {
				v166 = v143;
				break 'b19;
			}
		}
		'b28: {
			v167 = add64(a2, splat64(120u64 as u64));
			v170 = lt64(cat_w(v166, R([vdupq_n_u32(0); 2])), a1);
			v171 = and_r(v24, v170);
			v172 = bic_r(v24, v170);
			v173 = any(&v171);
			if v173 {
				v256 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v166, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
				v259 = v256;
				break 'b28;
			} else {
				v259 = splat(v29 as u32);
				break 'b28;
			}
		}
		sta_u32(v167, v24, bsl_r(v172, splat(0u32 as u32), v259));
		return ;
	}
}

/// `enc_of`, called.
pub(super) unsafe fn i0bab71d10aa5df95(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: R<4>) {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<4>;
	let mut v23: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<4>;
	'b3: {
		v1 = k;
		v10 = fla((cx.fp as u64).wrapping_add(12288), 352);
		v11 = fla((cx.fp as u64).wrapping_add(23552), 240);
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			i258e3e056a67b312(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, splat64(a2 as u64));
			v19 = fla((cx.fp as u64).wrapping_add(59392), 240);
			cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(59392), &v1, 240);
			break 'b3;
		} else {
			ib58f5c8bfff4796d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, v12, a2);
			v23 = (cx.fp as u64).wrapping_add(59392);
			cpy(at((cx.fp as u64).wrapping_add(23552), iota(0), 240), [(v23 as u64); 8], &v1, 240);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(12288), iota(0), 352), at((cx.fp as u64).wrapping_add(23552), iota(0), 240), &v1, 240);
	cpy(at((cx.fp as u64).wrapping_add(12288).wrapping_add(240u64), iota(0), 352), l64(a3), &v1, 104);
	v29 = fla((cx.fp as u64).wrapping_add(12632), 352);
	v30 = lda_u64(a1, v1);
	v32 = lda_u32(add64(a3, splat64(24u64 as u64)), v1);
	v34 = lda_u32(add64(a3, splat64(28u64 as u64)), v1);
	v36 = lda_u32(add64(v30, splat64(36u64 as u64)), v1);
	v38 = cne_r(v36, splat(0u32 as u32));
	v39 = bic_r(v1, v38);
	{ let i = words2(iota(0)); stj_u32(v1, bsl_r(v39, v32, v34), |j| (((cx.fp as u64).wrapping_add(12632)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v42 = fla((cx.fp as u64).wrapping_add(31232), 352);
	cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(12288), &v1, 352);
	return ;
}

/// `merge_place`'s chunk of every lane.
pub(super) unsafe fn i0bb725e55dba5234(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	ic02f528dfbd3c792(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `enc_region`, called.
pub(super) unsafe fn i0bc5040a13468cb9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<2>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v66: u32;
	v0 = k;
	v20 = (((a0 as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v24 = v20.wrapping_add(((v22 as u64)));
	v25 = (((v24 as u64)) as *const u32).read_unaligned();
	v26 = v22.wrapping_add(64u32);
	v28 = v26.wrapping_add(v25.wrapping_mul(32u32));
	(((v20.wrapping_add(((v28 as u64))) as u64)) as *mut u32).write_unaligned(a1);
	(((v20.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a2);
	v38 = v20.wrapping_add(((v28.wrapping_add(8u32) as u64)));
	v41 = v20.wrapping_add(((v22.wrapping_add(4u32) as u64)));
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v42);
	(((v20.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	(((v20.wrapping_add(((v28.wrapping_add(16u32) as u64))) as u64)) as *mut u32).write_unaligned(a4);
	(((v20.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *mut u32).write_unaligned(a5);
	(((v20.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a6);
	(((v20.wrapping_add(((v28.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(a7);
	(((v24 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(1u32));
	v66 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v41 as u64)) as *mut u32).write_unaligned(v66.wrapping_add(a2));
	return ;
}

/// `kill_place`, called.
pub(super) unsafe fn i0c1b060b052988c4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v37: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v68: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v97: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v72: R<2>;
	v0 = k;
	v8 = 0u32;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v12); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v18 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), a4);
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, a4), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v83 = add_r(a2, mul_r(splat(4u32 as u32), v81));
											v86 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v83), 1);
											v87 = i62230c9b63899235(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v97 = bsl_r(v41, add_r(v32, a4), v32);
						(v31, v32, v33, v34) = (v41, v97, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `wave_head_scan`'s chunk of every lane.
pub(super) unsafe fn i0c26e71034dbc667(cx: Cx) {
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
	i8383fe9f76334299(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_rhead`, called.
pub(super) unsafe fn i0c499f17608f986e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (cx.fp as u64).wrapping_add(9728);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 48);
				v46 = (cx.fp as u64).wrapping_add(9760);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (cx.fp as u64).wrapping_add(9764);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			'b12: {
				v60 = splat(if ((!v58)) { u32::MAX } else { 0 });
				v61 = and_r(v40, v60);
				v62 = any(&v61);
				if v62 {
					v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v69 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v61, v66), 1);
					v70 = bsl_r(v61, v69, v39);
					v71 = orr_r(v38, v61);
					(v74, v75) = (v71, v70);
					break 'b12;
				} else {
					(v74, v75) = (v38, v39);
					break 'b12;
				}
			}
			v76 = bic_r(v40, v74);
			v77 = any(&v76);
			if v77 {
				v79 = i3808afbac743e7f1(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v76, v17, a1, a2, a3);
				v80 = bsl_r(v76, v79, v75);
				v51 = v80;
				break 'b8;
			} else {
				v51 = v75;
				break 'b8;
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `consolidate_enc_items_inner`, called.
pub(super) unsafe fn i0c6efbfe89ba12b4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = i530588944109e0e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words2(v147)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_row_digest`, called.
pub(super) unsafe fn i0cb4496da1c7dbbe(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<4> {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v13: R<4>;
	let mut v14: u32;
	let mut v20: R<4>;
	let mut v15: i64;
	let mut v17: R<4>;
	let mut v18: bool;
	let mut v21: R<4>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, v14);
				v17 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, splat64(((v15 as u64)) as u64));
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `clif_tape_start`, called.
pub(super) unsafe fn i0cbddc16e8b175c0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i620678fb9240fabc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i9a525f12f7278838(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `order_passes_again`'s chunk of every lane.
pub(super) unsafe fn i0cc5eccae3ed1fb5(cx: Cx) {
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
	i22145e6a74a4b6bd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_gate_pick_items_n`, called.
pub(super) unsafe fn i0cf5ecc575275bd4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v23: u32;
	let mut v24: bool;
	let mut v27: bool;
	let mut v28: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v36: u32;
	let mut v37: bool;
	let mut v42: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b3: {
		v4 = k;
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v14);
		v17 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v15.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v20 = (v19 != 0u32);
		if v20 {
			v23 = (((v15.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v24 = (v23 == 0u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v20;
			break 'b3;
		}
	}
	'b6: {
		v28 = (v17 == 3u32);
		if v28 {
			v33 = v28;
			break 'b6;
		} else {
			v31 = (v17 == 4u32);
			if v31 {
				v36 = (((v15.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v37 = (v36 != 0u32);
				v33 = v37;
				break 'b6;
			} else {
				v33 = v31;
				break 'b6;
			}
		}
	}
	'b11: {
		if v27 {
			v42 = v33;
			break 'b11;
		} else {
			v42 = v27;
			break 'b11;
		}
	}
	'b14: {
		if v42 {
			v45 = (((v15.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v48 = v45;
			break 'b14;
		} else {
			v48 = 0u32;
			break 'b14;
		}
	}
	return v48;
}

/// `wave_semi_write_items`'s chunk of every lane.
pub(super) unsafe fn i0d144732cd7f3f7d(cx: Cx) {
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
	i18ce1a36d195a800(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_count`'s chunk of every lane.
pub(super) unsafe fn i0d6570ee37121e35(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i109a87af51ac9962(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `delta_set_grid`, called.
pub(super) unsafe fn i0dbac3a01379c123(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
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

/// `k0_put`, called.
pub(super) unsafe fn i0dd70d0af6e1922b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i64, a3: i64, a4: R<4>, a5: i64, a6: i64, a7: R<4>) {
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, splat(v58 as u32), splat(0u32 as u32), splat64(a2 as u64));
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, splat(v61 as u32), splat(1u32 as u32), splat64(a3 as u64));
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, splat(v74 as u32), splat(2u32 as u32), a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, splat(v81 as u32), splat(3u32 as u32), splat64(a5 as u64));
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, splat(v84 as u32), splat(4u32 as u32), splat64(a6 as u64));
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, splat(v87 as u32), splat(5u32 as u32), a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				i0270d32068cbfe3b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, splat(v92 as u32), splat(v94 as u32));
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `replace_rows_clear_inner`, called.
pub(super) unsafe fn i0dd91b156a77710c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words2(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

