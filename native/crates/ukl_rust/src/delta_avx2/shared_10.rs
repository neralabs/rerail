//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a0603aedb7281bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v253: R<2>;
	let mut v257: u64;
	let mut v260: R<2>;
	let mut v261: u64;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: u64;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v274: R<2>;
	let mut v278: u64;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v295: u64;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v306: u64;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<2>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	v7 = k;
	v47 = (l64(a3)[first(&v7)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v7, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 100352);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v7, v61);
		v63 = bic_r(v7, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words1(v59)[first(&v63)] as u32);
				v69 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(8u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v63);
				v102 = cge_r(v95, v101);
				v103 = v102;
				v104 = bic_r(v63, v103);
				v105 = any(&v104);
				if v105 {
					v109 = lda_u32(add64(v92, splat64(360u64 as u64)), v104);
					v110 = cne_r(v109, splat(0u32 as u32));
					v111 = v110;
					v112 = bic_r(v104, v111);
					v114 = lda_u32(add64(v92, splat64(364u64 as u64)), v112);
					v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
					v120 = v117;
					break 'b7;
				} else {
					v120 = v102;
					break 'b7;
				}
			}
			v121 = v120;
			v122 = and_r(v63, v121);
			v123 = orr_r(v62, v122);
			v124 = bic_r(v63, v123);
			v125 = any(&v124);
			if v125 {
				'b12: {
					v127 = fla(cx.fp as u64 + 19968, 208);
					v128 = fla(cx.fp as u64 + 26624, 208);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v129, v130, false);
					v132 = fla(cx.fp as u64 + 102912, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 102912), &v124, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v124, 208);
					v135 = fla(cx.fp as u64 + 33280, 64);
					v136 = add64(v76, splat64(4u64 as u64));
					v137 = lda_u32(v136, v124);
					v138 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 20172, 208);
					v140 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v141 = fla(cx.fp as u64 + 35328, 64);
					v142 = (l64(v138)[first(&v124)] as u64);
					v144 = eq64(v138, splat64(v142 as u64));
					v145 = bic_r(v124, v144);
					v146 = any(&v145);
					if v146 {
						i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v138, v140);
						v150 = fla(cx.fp as u64 + 86528, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86528), &v124, 64);
						break 'b12;
					} else {
						i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v142, v140);
						v154 = fla(cx.fp as u64 + 86528, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 86528), &v124, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v124, 64);
					v158 = lda_u32(v136, v124);
					v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v158);
					v160 = fla(cx.fp as u64 + 37632, 104);
					v162 = lda_u32(add64(v76, splat64(8u64 as u64)), v124);
					v163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v162);
					v164 = fla(cx.fp as u64 + 83456, 64);
					cpyb((cx.fp as u64 + 83456), (cx.fp as u64 + 33280), &v124, 64);
					v166 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v168 = lda_u32(add64(v166, splat64(4u64 as u64)), v124);
					v169 = fla(cx.fp as u64 + 40960, 104);
					v170 = (l64(v163)[first(&v124)] as u64);
					v172 = eq64(v163, splat64(v170 as u64));
					v173 = bic_r(v124, v172);
					v174 = (l64(v127)[first(&v124)] as u64);
					v176 = eq64(v127, splat64(v174 as u64));
					v177 = bic_r(v124, v176);
					v178 = orr_r(v173, v177);
					v179 = any(&v178);
					if v179 {
						i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v163, v127, v168);
						v182 = fla(cx.fp as u64 + 109056, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 109056), &v124, 104);
						break 'b15;
					} else {
						ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v170, v174, v168);
						v186 = fla(cx.fp as u64 + 109056, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 109056), &v124, 104);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v124, 104);
					v190 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64 + 83456), (cx.fp as u64 + 33280), &v124, 64);
					v192 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v194 = lda_u32(add64(v192, splat64(0u64 as u64)), v124);
					v196 = lda_u32(add64(v190, splat64(24u64 as u64)), v124);
					v198 = clt_r(v196, v194);
					v199 = bic_r(v124, v198);
					v200 = bsl_r(v199, splat(0u32 as u32), v194);
					v202 = clt_r(v95, v200);
					v203 = and_r(v124, v202);
					v204 = bic_r(v124, v202);
					v205 = any(&v203);
					if v205 {
						cpyb((cx.fp as u64 + 83456), (cx.fp as u64 + 33280), &v203, 64);
						v208 = fla(cx.fp as u64 + 85504, 16);
						v209 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u64(v203, v209, |j| (((cx.fp as u64 + 85504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v211 = fla(cx.fp as u64 + 85512, 16);
						v212 = fla(cx.fp as u64 + 83480, 64);
						v213 = ld_u32(((cx.fp as u64 + 83480)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v203, v213, |j| (((cx.fp as u64 + 85512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v215 = fla(cx.fp as u64 + 85516, 16);
						v216 = fla(cx.fp as u64 + 83500, 64);
						v217 = ld_u32(((cx.fp as u64 + 83500)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v203, v217, |j| (((cx.fp as u64 + 85516)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v219 = fla(cx.fp as u64 + 86016, 16);
						cpyb((cx.fp as u64 + 86016), (cx.fp as u64 + 85504), &v203, 16);
						v221 = fla(cx.fp as u64 + 44544, 16);
						cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 86016), &v203, 16);
						v223 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v224 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v225 = fla(cx.fp as u64 + 33296, 64);
						v226 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
						v227 = fla(cx.fp as u64 + 33300, 64);
						v228 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
						cpyb((cx.fp as u64 + 83456), (cx.fp as u64 + 33280), &v203, 64);
						v230 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
						v232 = lda_u32(add64(v230, splat64(0u64 as u64)), v203);
						v233 = (((cx.fp as u64 + 33296).wrapping_add(first(&v203) as u64 * 64)) as *const u32).read_unaligned();
						i8715ba864b767bb5(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v203, v221, v223, 24u32, v224, v233, v228, v232, v95);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v237 = any(&v204);
				if v237 {
					'b23: {
						v239 = fla(cx.fp as u64 + 54016, 472);
						v240 = (l64(v127)[first(&v204)] as u64);
						v242 = eq64(v127, splat64(v240 as u64));
						v243 = bic_r(v204, v242);
						v244 = (l64(v159)[first(&v204)] as u64);
						v246 = eq64(v159, splat64(v244 as u64));
						v247 = bic_r(v204, v246);
						v248 = orr_r(v243, v247);
						v249 = any(&v248);
						if v249 {
							ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127, v159);
							v253 = fla(cx.fp as u64 + 120320, 472);
							cpyb((cx.fp as u64 + 54016), (cx.fp as u64 + 120320), &v204, 472);
							break 'b23;
						} else {
							i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240, v244);
							v257 = (cx.fp as u64 + 120320);
							cpy(at((cx.fp as u64 + 54016), iota(0), 472), [(v257 as u64); 8], &v204, 472);
							break 'b23;
						}
					}
					'b26: {
						v260 = fla(cx.fp as u64 + 45056, 280);
						v261 = (l64(v160)[first(&v204)] as u64);
						v263 = eq64(v160, splat64(v261 as u64));
						v264 = bic_r(v204, v263);
						v265 = (l64(v239)[first(&v204)] as u64);
						v267 = eq64(v239, splat64(v265 as u64));
						v268 = bic_r(v204, v267);
						v269 = orr_r(v264, v268);
						v270 = orr_r(v269, v247);
						v271 = any(&v270);
						if v271 {
							i214585e2925614e6(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v160, v239, v159);
							v274 = fla(cx.fp as u64 + 111104, 280);
							cpyb((cx.fp as u64 + 45056), (cx.fp as u64 + 111104), &v204, 280);
							break 'b26;
						} else {
							i06edbab8576ada63(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v261, v265, v244);
							v278 = (cx.fp as u64 + 111104);
							cpy(at((cx.fp as u64 + 45056), iota(0), 280), [(v278 as u64); 8], &v204, 280);
							break 'b26;
						}
					}
					'b29: {
						v281 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v282 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
						v283 = fla(cx.fp as u64 + 37656, 104);
						v284 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
						v285 = fla(cx.fp as u64 + 37660, 104);
						v286 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
						v287 = fla(cx.fp as u64 + 69120, 216);
						v288 = any(&v243);
						if v288 {
							i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v291 = fla(cx.fp as u64 + 98816, 216);
							cpyb((cx.fp as u64 + 69120), (cx.fp as u64 + 98816), &v204, 216);
							break 'b29;
						} else {
							i694b21298f970716(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
							v295 = (cx.fp as u64 + 98816);
							cpy(at((cx.fp as u64 + 69120), iota(0), 216), [(v295 as u64); 8], &v204, 216);
							break 'b29;
						}
					}
					'b32: {
						v298 = ld_u32(((cx.fp as u64 + 69120)) as *const u8, iota(0), 216);
						v299 = fla(cx.fp as u64 + 76032, 216);
						if v288 {
							i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v302 = fla(cx.fp as u64 + 98816, 216);
							cpyb((cx.fp as u64 + 76032), (cx.fp as u64 + 98816), &v204, 216);
							break 'b32;
						} else {
							i694b21298f970716(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
							v306 = (cx.fp as u64 + 98816);
							cpy(at((cx.fp as u64 + 76032), iota(0), 216), [(v306 as u64); 8], &v204, 216);
							break 'b32;
						}
					}
					v310 = ld_u32(((cx.fp as u64 + 76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v311 = add_r(v298, v310);
					cpyb((cx.fp as u64 + 83456), (cx.fp as u64 + 33280), &v204, 64);
					v313 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v315 = lda_u32(add64(v313, splat64(4u64 as u64)), v204);
					v316 = mul_r(v311, v315);
					i07a64462ce408d3e(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v260, v281, 32u32, v282, v284, v286, v316, sub_r(v95, v200));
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
		ib97e5fa1cefa6824(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a0a0d277da17bd8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a1824d5c3e7f151(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v145 = i2f431edac1d6eee5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `refs_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a413091db56a08a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				v124 = lda_u32(add64(v72, splat64(0u64 as u64)), v120);
				v125 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v49, v124);
				v126 = add64(v78, splat64(0u64 as u64));
				v127 = (l64(v125)[first(&v120)] as u64);
				v128 = (l64(v126)[first(&v120)] as u64);
				ibc866401c427deab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v127, v128, 30u32);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i028d70c51d121159(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `phase_ranges`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a71c029b62d2d5e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v3: R<1>;
	let mut v14: i64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: i64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v108: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v133: R<1>;
	v3 = k;
	v14 = 0i64;
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v23 = (cx.fp as u64 + 3584);
	{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v23 as u64) as *mut u8, 280); }
	(v26, v27, v28, v29) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v26);
			if v30 {
				v41 = v23.wrapping_add(12u64);
				v43 = mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v44 = add64(splat64(v41 as u64), v43);
				v45 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v26, v28), 4);
				v47 = cge_r(v27, v45);
				v48 = and_r(v26, v47);
				v49 = any(&v48);
				if v49 {
					v52 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v48, v28), 4);
					v53 = v23.wrapping_add(24u64);
					v55 = ld_u32((0u64.wrapping_add((v53 as u64))) as *const u8, ix_on(v48, v28), 4);
					v58 = bsl_r(v48, add_r(v29, mul_r(v52, v55)), v29);
					v59 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v48, v28), 4);
					v61 = bsl_r(v48, sub_r(v27, v59), v27);
					v63 = bsl_r(v48, add_r(v28, splat(1u32 as u32)), v28);
					(v26, v27, v28, v29) = (v48, v61, v63, v58);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v32 = v23.wrapping_add(24u64);
		v34 = mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v35 = add64(splat64(v32 as u64), v34);
		v36 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v3, v28), 4);
		v38 = add_r(v29, mul_r(v27, v36));
		v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(v66, v67, v68, v69, v70, v71) = (v3, splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v14 as u64), splat64(v39 as u64), splat64(v14 as u64));
		'l7: loop {
			'b12: {
				v72 = any(&v66);
				if v72 {
					v99 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v66, v28), 4);
					v101 = clt_r(v67, v99);
					v102 = and_r(v66, v101);
					v103 = any(&v102);
					if v103 {
						v108 = add_r(splat(v22 as u32), mul_r(splat(16u32 as u32), add_r(v38, v67)));
						v111 = ld_u64((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v102, v108), 1);
						v112 = add_r(v108, splat(8u32 as u32));
						v115 = ld_u64((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v102, v112), 1);
						v117 = lt64s(v111, v68);
						v118 = and_r(v102, v117);
						v119 = bic_r(v102, v117);
						v121 = bsl_w(v119, v68, bsl_w(v118, v111, v69));
						v122 = bsl_w(v102, v121, v68);
						v124 = lt64s(v70, v115);
						v125 = and_r(v102, v124);
						v126 = bic_r(v102, v124);
						v128 = bsl_w(v126, v70, bsl_w(v125, v115, v71));
						v129 = bsl_w(v102, v128, v70);
						if v103 {
							v133 = bsl_r(v102, add_r(v67, splat(1u32 as u32)), v67);
							(v66, v67, v68, v69, v70, v71) = (v102, v133, v122, v121, v129, v128);
							continue 'l7;
						} else {
							(v74, v75) = (v122, v129);
							break 'b12;
						}
					} else {
						(v74, v75) = (v68, v70);
						break 'b12;
					}
				} else {
					(v74, v75) = (v68, v70);
					break 'b12;
				}
			}
			v77 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v3, v28), 4);
			v78 = add_r(v77, splat(120u32 as u32));
			v81 = cat_w(and_r(v78, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v78), 1);
			v88 = lo::<1, 2>(add64(v81, mul64(sx64(v84), splat64((8i64 as i64) as u64))));
			v90 = add_r(v88, mul_r(splat(16u32 as u32), v27));
			{ let i = words1(v90); stj_u64(v3, v74, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v94 = add_r(v90, splat(8u32 as u32));
			{ let i = words1(v94); stj_u64(v3, v75, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	}
}

/// `wave_filter_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a7f81d74144e0b0(cx: Cx) {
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
	i19b5bf361fa16477(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a82c9fa95a80a29(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v26 = and_r(v23, splat(((!a3.wrapping_sub(1u32))) as u32));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `wave_retract_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a8b4e6fab2a5c76(cx: Cx) {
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
	ie9e45b81ee8673c6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ab28cb96f98c6f9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = i3f9fc8ac75cf5e29(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = id1c0f2146ce7f6f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla(cx.fp as u64 + 7168, 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = icb3ef3c12dc0fc73(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let i = words1(iota(0)); stj_u64(v31, v44, |j| (((cx.fp as u64 + 7168).wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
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
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla(cx.fp as u64 + 7168, 32);
			v55 = fla(cx.fp as u64 + 8192, 12);
			v56 = ibfc539cbb13f2651(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((cx.fp as u64 + 8192)) as *const u8, iota(0), 12);
				v76 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v75);
				v77 = fla(cx.fp as u64 + 8196, 12);
				v78 = ld_u32(((cx.fp as u64 + 8196)) as *const u8, iota(0), 12);
				v82 = lda_u32(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 1])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `wave_head_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b3ded4bb854097e(cx: Cx) {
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
	i81fead056982eef3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `house_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b93cfdb05974f4e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rr_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bb485b7ec7810b6(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v7: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v26: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(32u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i428730ef8ba90010(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v12, v13, v14, a1);
	(v17, v18, v19, v20, v21) = (v0, splat(v15 as u32), splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v30 = cne_r(v18, splat(4294967295u32 as u32));
				v31 = and_r(v17, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, splat64(a0 as u64), v18);
					v39 = bsl_r(v31, R(core::array::from_fn(|r| vshlq_u32(and_r(v35, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v19);
					v41 = ceq_r(v39, splat(a2 as u32));
					v42 = and_r(v31, v41);
					v43 = bsl_r(v42, v18, v20);
					v44 = orr_r(v21, v42);
					v45 = bic_r(v31, v44);
					v46 = any(&v45);
					if v46 {
						v49 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v45, splat64(a0 as u64), splat(a1 as u32), v18);
						v50 = bsl_r(v45, v49, v18);
						(v17, v18, v19, v20, v21) = (v45, v50, v39, v43, v44);
						continue 'l1;
					} else {
						(v24, v25) = (v44, v43);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v0, v24);
		return bsl_r(v26, splat(4294967295u32 as u32), v25);
	}
}

/// `wv_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bbac6101d1ef3a4(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v13 = (l64(a0)[first(&v0)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = ceq_r(a1, splat(2u32 as u32));
				v21 = and_r(v0, v20);
				v22 = any(&v21);
				if v22 {
					v28 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v21, a0, a2, a3);
					(v31, v32) = (v21, v28);
					break 'b6;
				} else {
					(v31, v32) = (v5, splat(v7 as u32));
					break 'b6;
				}
			}
			v33 = bic_r(v0, v31);
			v34 = any(&v33);
			if v34 {
				'b11: {
					v37 = ceq_r(a1, splat(3u32 as u32));
					v38 = and_r(v33, v37);
					v39 = any(&v38);
					if v39 {
						v42 = add_r(a3, splat(1u32 as u32));
						v45 = lda_u32(add64(add64(a0, splat64(32u64 as u64)), splat64(4u64 as u64)), v38);
						v47 = clt_r(v42, v45);
						v48 = bic_r(v38, v47);
						v50 = bsl_r(v38, bsl_r(v48, splat(4294967295u32 as u32), v42), v32);
						v51 = orr_r(v31, v38);
						(v54, v55) = (v51, v50);
						break 'b11;
					} else {
						(v54, v55) = (v31, v32);
						break 'b11;
					}
				}
				v56 = bic_r(v33, v54);
				v57 = bsl_r(v56, splat(4294967295u32 as u32), v55);
				v26 = v57;
				break 'b5;
			} else {
				v26 = v32;
				break 'b5;
			}
		} else {
			v24 = i862c4719857bc662(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v13, a1, a2, a3);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bbda38c3d4e59f0(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v13: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v36: R<2>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v10); stj_u8(v22, and_r(lo::<1, 2>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v13); stj_u8(v2, and_r(lo::<1, 2>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

/// `wv_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1be359f1161c43c9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = if8f23ae2602f89d7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i518ce7f6fcbfc449(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), a1, v17);
						v48 = bsl_r(v34, v47, v17);
						(v16, v17, v18, v19) = (v34, v48, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `merge_places_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c08c0a339badf28(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v214: R<2>;
	let mut v215: u64;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: u64;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v237: R<2>;
	let mut v241: u64;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v253: R<2>;
	let mut v257: u64;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v268: u64;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v284: R<2>;
	let mut v285: u64;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: u64;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v300: R<2>;
	let mut v304: u64;
	let mut v297: R<2>;
	let mut v310: R<2>;
	let mut v314: u64;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v319: u64;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v327: R<2>;
	let mut v331: u64;
	let mut v335: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v343: R<2>;
	let mut v344: u64;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: u64;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v357: R<2>;
	let mut v361: u64;
	v7 = k;
	v47 = (l64(a3)[first(&v7)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v7, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 143360);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v7, v61);
		v63 = bic_r(v7, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words1(v59)[first(&v63)] as u32);
				v69 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(8u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v63);
				v102 = cge_r(v95, v101);
				v103 = v102;
				v104 = bic_r(v63, v103);
				v105 = any(&v104);
				if v105 {
					v109 = lda_u32(add64(v92, splat64(360u64 as u64)), v104);
					v110 = cne_r(v109, splat(0u32 as u32));
					v111 = v110;
					v112 = bic_r(v104, v111);
					v114 = lda_u32(add64(v92, splat64(364u64 as u64)), v112);
					v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
					v120 = v117;
					break 'b7;
				} else {
					v120 = v102;
					break 'b7;
				}
			}
			v121 = v120;
			v122 = and_r(v63, v121);
			v123 = orr_r(v62, v122);
			v124 = bic_r(v63, v123);
			v125 = any(&v124);
			if v125 {
				'b12: {
					v127 = fla(cx.fp as u64 + 19968, 208);
					v128 = fla(cx.fp as u64 + 26624, 208);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					ie2b8fd29487fbac0(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v53, v129, v130, false);
					v132 = fla(cx.fp as u64 + 145920, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 145920), &v124, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v124, 208);
					v135 = fla(cx.fp as u64 + 33280, 64);
					v136 = add64(v76, splat64(4u64 as u64));
					v137 = lda_u32(v136, v124);
					v138 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 20172, 208);
					v140 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v141 = fla(cx.fp as u64 + 35328, 64);
					v142 = (l64(v138)[first(&v124)] as u64);
					v144 = eq64(v138, splat64(v142 as u64));
					v145 = bic_r(v124, v144);
					v146 = any(&v145);
					if v146 {
						i242b21587ec18451(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v138, v140);
						v150 = fla(cx.fp as u64 + 129536, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 129536), &v124, 64);
						break 'b12;
					} else {
						i06a49bacb3e0dcdf(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v142, v140);
						v154 = fla(cx.fp as u64 + 129536, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 129536), &v124, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v124, 64);
					v158 = lda_u32(v136, v124);
					v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v53, v158);
					v160 = fla(cx.fp as u64 + 37632, 104);
					v162 = lda_u32(add64(v76, splat64(8u64 as u64)), v124);
					v163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v53, v162);
					v164 = fla(cx.fp as u64 + 126464, 64);
					cpyb((cx.fp as u64 + 126464), (cx.fp as u64 + 33280), &v124, 64);
					v166 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
					v168 = lda_u32(add64(v166, splat64(4u64 as u64)), v124);
					v169 = fla(cx.fp as u64 + 40960, 104);
					v170 = (l64(v163)[first(&v124)] as u64);
					v172 = eq64(v163, splat64(v170 as u64));
					v173 = bic_r(v124, v172);
					v174 = (l64(v127)[first(&v124)] as u64);
					v176 = eq64(v127, splat64(v174 as u64));
					v177 = bic_r(v124, v176);
					v178 = orr_r(v173, v177);
					v179 = any(&v178);
					if v179 {
						i128b01f83fbc4a87(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v163, v127, v168);
						v182 = fla(cx.fp as u64 + 152064, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 152064), &v124, 104);
						break 'b15;
					} else {
						ia22fdb83c28ecf2c(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v170, v174, v168);
						v186 = fla(cx.fp as u64 + 152064, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 152064), &v124, 104);
						break 'b15;
					}
				}
				'b20: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v124, 104);
					v190 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v191 = fla(cx.fp as u64 + 37656, 104);
					v192 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v193 = fla(cx.fp as u64 + 37660, 104);
					v194 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
					v196 = lda_u32(add64(v190, splat64(36u64 as u64)), v124);
					v198 = cne_r(v196, splat(0u32 as u32));
					v199 = bic_r(v124, v198);
					v200 = bsl_r(v199, v192, v194);
					v201 = fla(cx.fp as u64 + 20152, 208);
					v202 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 208);
					v203 = iebb2467fc0bafa47(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v202);
					cpyb((cx.fp as u64 + 126464), (cx.fp as u64 + 33280), &v124, 64);
					v205 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
					v207 = lda_u32(add64(v205, splat64(4u64 as u64)), v124);
					v210 = clt_r(v95, mul_r(v203, v207));
					v211 = and_r(v124, v210);
					v212 = any(&v211);
					if v212 {
						'b21: {
							v214 = fla(cx.fp as u64 + 44544, 472);
							v215 = (l64(v127)[first(&v211)] as u64);
							v217 = eq64(v127, splat64(v215 as u64));
							v218 = bic_r(v211, v217);
							v219 = (l64(v159)[first(&v211)] as u64);
							v221 = eq64(v159, splat64(v219 as u64));
							v222 = bic_r(v211, v221);
							v223 = orr_r(v218, v222);
							v224 = any(&v223);
							if v224 {
								ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v211, v127, v159);
								v237 = fla(cx.fp as u64 + 163328, 472);
								cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 163328), &v211, 472);
								break 'b21;
							} else {
								i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v211, v215, v219);
								v241 = (cx.fp as u64 + 163328);
								cpy(at((cx.fp as u64 + 44544), iota(0), 472), [(v241 as u64); 8], &v211, 472);
								break 'b21;
							}
						}
						ia59f2553d83057c6(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v211, v127, v159, v214, v95);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				'b24: {
					cpyb((cx.fp as u64 + 126464), (cx.fp as u64 + 33280), &v124, 64);
					v228 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
					v230 = lda_u32(add64(v228, splat64(0u64 as u64)), v124);
					v232 = clt_r(v95, v230);
					v233 = and_r(v124, v232);
					v234 = any(&v233);
					if v234 {
						i5c0faf2a45006056(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v233, v127, v135, v159, v95);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v249 = fla(cx.fp as u64 + 59648, 216);
					v250 = any(&v177);
					if v250 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v127);
						v253 = fla(cx.fp as u64 + 141824, 216);
						cpyb((cx.fp as u64 + 59648), (cx.fp as u64 + 141824), &v124, 216);
						break 'b27;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v174);
						v257 = (cx.fp as u64 + 141824);
						cpy(at((cx.fp as u64 + 59648), iota(0), 216), [(v257 as u64); 8], &v124, 216);
						break 'b27;
					}
				}
				'b30: {
					v260 = ld_u32(((cx.fp as u64 + 59648)) as *const u8, iota(0), 216);
					v261 = fla(cx.fp as u64 + 66560, 216);
					if v250 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v127);
						v264 = fla(cx.fp as u64 + 141824, 216);
						cpyb((cx.fp as u64 + 66560), (cx.fp as u64 + 141824), &v124, 216);
						break 'b30;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v174);
						v268 = (cx.fp as u64 + 141824);
						cpy(at((cx.fp as u64 + 66560), iota(0), 216), [(v268 as u64); 8], &v124, 216);
						break 'b30;
					}
				}
				'b35: {
					v272 = ld_u32(((cx.fp as u64 + 66560).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v273 = add_r(v260, v272);
					cpyb((cx.fp as u64 + 126464), (cx.fp as u64 + 33280), &v124, 64);
					v275 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
					v277 = lda_u32(add64(v275, splat64(4u64 as u64)), v124);
					v280 = clt_r(v95, mul_r(v273, v277));
					v281 = and_r(v124, v280);
					v282 = any(&v281);
					if v282 {
						'b36: {
							v284 = fla(cx.fp as u64 + 73472, 472);
							v285 = (l64(v127)[first(&v281)] as u64);
							v287 = eq64(v127, splat64(v285 as u64));
							v288 = bic_r(v281, v287);
							v289 = (l64(v159)[first(&v281)] as u64);
							v291 = eq64(v159, splat64(v289 as u64));
							v292 = bic_r(v281, v291);
							v293 = orr_r(v288, v292);
							v294 = any(&v293);
							if v294 {
								ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v281, v127, v159);
								v300 = fla(cx.fp as u64 + 163328, 472);
								cpyb((cx.fp as u64 + 73472), (cx.fp as u64 + 163328), &v281, 472);
								break 'b36;
							} else {
								i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v281, v285, v289);
								v304 = (cx.fp as u64 + 163328);
								cpy(at((cx.fp as u64 + 73472), iota(0), 472), [(v304 as u64); 8], &v281, 472);
								break 'b36;
							}
						}
						id618827079a88800(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v281, v159, v160, v284, v200, v95);
						break 'b35;
					} else {
						break 'b35;
					}
				}
				'b39: {
					v297 = fla(cx.fp as u64 + 88576, 216);
					if v250 {
						i07f07bcc0b068612(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v127);
						v310 = fla(cx.fp as u64 + 141824, 216);
						cpyb((cx.fp as u64 + 88576), (cx.fp as u64 + 141824), &v124, 216);
						break 'b39;
					} else {
						i694b21298f970716(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v174);
						v314 = (cx.fp as u64 + 141824);
						cpy(at((cx.fp as u64 + 88576), iota(0), 216), [(v314 as u64); 8], &v124, 216);
						break 'b39;
					}
				}
				'b42: {
					v317 = ld_u32(((cx.fp as u64 + 88576)) as *const u8, iota(0), 216);
					v318 = fla(cx.fp as u64 + 95488, 472);
					v319 = (l64(v159)[first(&v124)] as u64);
					v321 = eq64(v159, splat64(v319 as u64));
					v322 = bic_r(v124, v321);
					v323 = orr_r(v177, v322);
					v324 = any(&v323);
					if v324 {
						ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v127, v159);
						v327 = fla(cx.fp as u64 + 163328, 472);
						cpyb((cx.fp as u64 + 95488), (cx.fp as u64 + 163328), &v124, 472);
						break 'b42;
					} else {
						i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v124, v174, v319);
						v331 = (cx.fp as u64 + 163328);
						cpy(at((cx.fp as u64 + 95488), iota(0), 472), [(v331 as u64); 8], &v124, 472);
						break 'b42;
					}
				}
				v335 = ld_u32(((cx.fp as u64 + 95488).wrapping_add(228u64)) as *const u8, iota(0), 472);
				v339 = clt_r(v95, mul_r(v317, add_r(v335, splat(1u32 as u32))));
				v340 = and_r(v124, v339);
				v341 = any(&v340);
				if v341 {
					'b47: {
						v343 = fla(cx.fp as u64 + 110592, 472);
						v344 = (l64(v127)[first(&v340)] as u64);
						v346 = eq64(v127, splat64(v344 as u64));
						v347 = bic_r(v340, v346);
						v348 = (l64(v159)[first(&v340)] as u64);
						v350 = eq64(v159, splat64(v348 as u64));
						v351 = bic_r(v340, v350);
						v352 = orr_r(v347, v351);
						v353 = any(&v352);
						if v353 {
							ib365c7fda7ae73f9(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v340, v127, v159);
							v357 = fla(cx.fp as u64 + 163328, 472);
							cpyb((cx.fp as u64 + 110592), (cx.fp as u64 + 163328), &v340, 472);
							break 'b47;
						} else {
							i00874f75a00f437f(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v340, v344, v348);
							v361 = (cx.fp as u64 + 163328);
							cpy(at((cx.fp as u64 + 110592), iota(0), 472), [(v361 as u64); 8], &v340, 472);
							break 'b47;
						}
					}
					ic9b414e5aa5ca8b3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v340, v159, v160, v343, v200, v95);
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
		i8e778560794bbe66(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `kill_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c1c9051aef0f53a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = lda_u64(a0, v0);
			v14 = add64(a0, splat64(8u64 as u64));
			v15 = lda_u32(v14, v0);
			v16 = mul_r(splat(4u32 as u32), a1);
			v20 = lda_u32(add64(v13, cat_w(add_r(v15, v16), R([vdupq_n_u32(0); 1]))), v0);
			v21 = lda_u64(a0, v0);
			v22 = lda_u32(v14, v0);
			v23 = mul_r(splat(4u32 as u32), a2);
			v27 = lda_u32(add64(v21, cat_w(add_r(v22, v23), R([vdupq_n_u32(0); 1]))), v0);
			v29 = cne_r(v20, v27);
			v30 = and_r(v0, v29);
			v31 = clt_r(v20, v27);
			v32 = bic_r(v0, v30);
			v33 = any(&v32);
			if v33 {
				v39 = lda_u64(a0, v32);
				v40 = add64(a0, splat64(12u64 as u64));
				v41 = lda_u32(v40, v32);
				v45 = lda_u32(add64(v39, cat_w(add_r(v41, v16), R([vdupq_n_u32(0); 1]))), v32);
				v46 = lda_u64(a0, v32);
				v47 = lda_u32(v40, v32);
				v51 = lda_u32(add64(v46, cat_w(add_r(v47, v23), R([vdupq_n_u32(0); 1]))), v32);
				v53 = cne_r(v45, v51);
				v54 = and_r(v32, v53);
				v56 = bsl_r(v54, clt_r(v45, v51), v31);
				v57 = orr_r(v30, v54);
				v58 = bic_r(v32, v57);
				v60 = bsl_r(v58, clt_r(a1, a2), v56);
				v37 = v60;
				break 'b5;
			} else {
				v37 = v31;
				break 'b5;
			}
		} else {
			v35 = i02dd7dc3aa4626dc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `clif_f17_end_stated`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c24d825234088cc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v7: u32;
	v0 = k;
	v5 = i8dcc116c492b60a2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = (words1(v5)[first(&v0)] as u32);
	v7 = i14da1f7dc0566e5b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	return v6.wrapping_add(v7);
}

/// `square_map_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c80233016def458(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: R<2>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7936);
	v50 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 38400);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v55 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v74 = add_r(splat(v73 as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v10, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v10, v91);
		v93 = bic_r(v10, v92);
		v94 = any(&v93);
		if v94 {
			v106 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v107 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v106);
			v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v110 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v109);
			v112 = (((v107.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v113 = v110.wrapping_add(320u64);
			(((v113 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v112)));
			(((v110.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v112);
			v119 = v107.wrapping_add(336u64);
			v121 = mul64(cat_w(v74, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
			v123 = ld_u64((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v93, v74), 8);
			v124 = v110.wrapping_add(336u64);
			v125 = add64(splat64(v124 as u64), v121);
			{ let i = words1(v74); stj_u64(v93, mul64(mul64(v123, v123), v123), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_map_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cc7b6412fe6a6bf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u64, a6: R<1>, a7: R<1>, a8: R<1>) {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v65: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	v2 = k;
	v14 = 0u32;
	v16 = R([vdupq_n_u32(0); 1]);
	v22 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v24 = (((v22.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
	v25 = v24.wrapping_sub(1u32);
	v26 = i47c9d3c7d89426cb(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a4, a5, a6);
	v27 = and_r(v26, splat(v25 as u32));
	(v29, v30, v31, v32, v33, v34) = (v2, splat(0u32 as u32), v27, splat(v14 as u32), v16, splat(v14 as u32));
	'l1: loop {
		v35 = any(&v29);
		if v35 {
			v38 = cle_r(v30, splat(v25 as u32));
			v39 = and_r(v29, v38);
			v40 = any(&v39);
			if v40 {
				'b10: {
					v43 = a3.wrapping_add(328u64);
					v44 = mul_r(splat(4u32 as u32), v31);
					v46 = add64(splat64(v43 as u64), cat_w(v44, R([vdupq_n_u32(0); 1])));
					v47 = a7;
					v48 = and_r(v39, v47);
					v49 = bic_r(v39, v47);
					v50 = any(&v48);
					if v50 {
						'b11: {
							v53 = { let a = at(0u64.wrapping_add((v43 as u64)), v44, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v48); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
							v54 = bsl_r(v48, v53, v32);
							v57 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
							v58 = v57;
							v59 = and_r(v48, v58);
							v60 = any(&v59);
							if v60 {
								v67 = i576426447274332c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v59, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v54, splat64(a5 as u64), a6);
								v68 = bsl_r(v59, v67, v57);
								v71 = v68;
								break 'b11;
							} else {
								v71 = v57;
								break 'b11;
							}
						}
						v72 = v71;
						v73 = and_r(v48, v72);
						v74 = any(&v73);
						if v74 {
							{ let a = at(0u64.wrapping_add((v43 as u64)), v44, 1); let xs = words1(a8); let ys = [0; 8]; let b = bits(&v73); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v77 = orr_r(v33, v73);
							(v63, v64) = (v77, v54);
							break 'b10;
						} else {
							(v63, v64) = (v33, v54);
							break 'b10;
						}
					} else {
						(v63, v64) = (v33, v32);
						break 'b10;
					}
				}
				'b16: {
					v65 = any(&v49);
					if v65 {
						v80 = { let a = at(0u64.wrapping_add((v43 as u64)), v44, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(a8); let b = bits(&v49); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v81 = bsl_r(v49, v80, v34);
						v83 = ceq_r(v81, splat(4294967295u32 as u32));
						v84 = and_r(v49, v83);
						v85 = bic_r(v49, v84);
						v86 = bic_r(v85, v63);
						v88 = ceq_r(v81, splat(0u32 as u32));
						v89 = and_r(v86, v88);
						v90 = orr_r(v63, v89);
						(v93, v94, v95) = (v84, v90, v81);
						break 'b16;
					} else {
						(v93, v94, v95) = (v16, v63, v34);
						break 'b16;
					}
				}
				v96 = bic_r(v39, v93);
				v97 = bic_r(v96, v94);
				v100 = bsl_r(v97, and_r(add_r(v31, splat(1u32 as u32)), splat(v25 as u32)), v31);
				v101 = bic_r(v39, v94);
				v102 = any(&v101);
				if v102 {
					v105 = bsl_r(v101, add_r(v30, splat(1u32 as u32)), v30);
					(v29, v30, v31, v32, v33, v34) = (v101, v105, v100, v64, v94, v95);
					continue 'l1;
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

/// `consolidate_passes_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ccc19715b13e66a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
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
									i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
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
										v142 = i127d417f247bd70b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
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
											v186 = i535338583a54fb83(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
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
									i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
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
					i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i9f4a32ab5bb538ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cfb5c8029703fa0(cx: Cx) {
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
	ibbf9b2d1eb6623ff(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ow_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d1afb4da7f57b8e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v16: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	v0 = k;
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	(v11, v12, v13) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v19 = clt_r(v12, a3);
				v20 = and_r(v11, v19);
				v21 = any(&v20);
				if v21 {
					v27 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v20, v12), 4);
					v28 = i49278379b5097e55(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v20, a0, a1, v27);
					v30 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v20, v9, 0u32, v13, v28);
					v31 = bsl_w(v20, v30, v13);
					if v21 {
						v35 = bsl_r(v20, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v20, v35, v31);
						continue 'l1;
					} else {
						v16 = v31;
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

/// `layer_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d1b5a67f0255b74(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: i64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v78: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v104: R<1>;
	'b5: {
		v3 = k;
		v12 = 0i64;
		v17 = (l64(a0)[first(&v3)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v23 = ie5677c533f8b1411(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
			v25 = ceq_r(v23, splat(4294967295u32 as u32));
			v26 = and_r(v3, v25);
			v27 = bic_r(v3, v26);
			v28 = any(&v27);
			if v28 {
				v34 = add64(a0, splat64(16u64 as u64));
				v35 = lda_u64(v34, v27);
				v37 = lda_u32(add64(v35, splat64(8u64 as u64)), v27);
				v38 = add64(a0, splat64(8u64 as u64));
				v39 = lda_u64(v38, v27);
				v40 = if960a06d0109ac50(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v39, 0u32, v23, splat(5u32 as u32), 0u64);
				v43 = add_r(v37, (lo::<1, 2>(v40)));
				v44 = lda_u64(v38, v27);
				v45 = if960a06d0109ac50(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v44, 0u32, v23, splat(3u32 as u32), 0u64);
				v48 = add_r(v43, (lo::<1, 2>(v45)));
				(v51, v52, v53, v54) = (v27, v43, v48, splat64(v12 as u64));
				'l6: loop {
					'b11: {
						v55 = any(&v51);
						if v55 {
							v63 = clt_r(v52, v53);
							v64 = and_r(v51, v63);
							v65 = any(&v64);
							if v65 {
								'b16: {
									v69 = R(core::array::from_fn(|r| vshlq_u32(add_r(v52, v53).0[r], vdupq_n_s32(-1))));
									v71 = lda_u64(add64(a0, splat64(72u64 as u64)), v64);
									v73 = ne64(v71, splat64(0u64 as u64));
									v74 = and_r(v64, v73);
									v75 = any(&v74);
									if v75 {
										{ let a = l64(v71); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v74); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b16;
									} else {
										break 'b16;
									}
								}
								v81 = lda_u64(v34, v64);
								v82 = if960a06d0109ac50(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v64, v81, 0u32, v69, splat(1u32 as u32), 0u64);
								v84 = bsl_w(v64, v82, v54);
								v87 = clt_r((lo::<1, 2>(v84)), a2);
								v88 = and_r(v64, v87);
								v89 = bic_r(v64, v87);
								v91 = bsl_r(v88, add_r(v69, splat(1u32 as u32)), v52);
								v92 = bsl_r(v89, v69, v53);
								v93 = bic_r(v64, v26);
								(v51, v52, v53, v54) = (v93, v91, v92, v84);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b17: {
						v57 = clt_r(v52, v48);
						v58 = v57;
						v59 = and_r(v27, v58);
						v60 = any(&v59);
						if v60 {
							v95 = lda_u64(v34, v59);
							v96 = if960a06d0109ac50(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v59, v95, 0u32, v52, splat(1u32 as u32), 0u64);
							v100 = bsl_r(v59, ceq_r((lo::<1, 2>(v96)), a2), v57);
							v103 = v100;
							break 'b17;
						} else {
							v103 = v57;
							break 'b17;
						}
					}
					v104 = bsl_r(v27, v103, splat(if false { u32::MAX } else { 0 }));
					v32 = v104;
					break 'b5;
				}
			} else {
				v32 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v30 = i6942b13086c73b5b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v17, a1, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `wave_source_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d222aad38db6675(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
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
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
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
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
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
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i48c6b1b8a23bc725(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `order_seal_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1d2b73cb6c619755(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 7424, 144);
	v8 = fla(cx.fp as u64 + 12032, 144);
	ib0d37af9cd1aa4eb(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v10 = fla(cx.fp as u64 + 31744, 144);
	cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 31744), &v0, 144);
	cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 12032), &v0, 144);
	v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v15 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v14);
	v16 = fla(cx.fp as u64 + 7560, 144);
	v17 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v18 = v17;
	v19 = bic_r(v0, v18);
	return bsl_r(v19, splat(1u32 as u32), splat(0u32 as u32));
}

