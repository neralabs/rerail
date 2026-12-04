//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff56741e760d88cc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v44: u32;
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
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v260: R<1>;
	let mut v268: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: R<2>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<2>;
	let mut v302: R<1>;
	let mut v310: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v320: R<1>;
	let mut v321: R<2>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v344: R<1>;
	let mut v352: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v362: R<1>;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v384: R<2>;
	let mut v386: R<1>;
	let mut v394: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v404: R<1>;
	let mut v405: R<2>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v422: R<2>;
	let mut v423: R<1>;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v426: R<2>;
	let mut v428: R<1>;
	let mut v436: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v470: R<1>;
	v14 = k;
	v44 = 0u32;
	v60 = (l64(a3)[first(&v14)] as u64);
	v62 = eq64(a3, splat64(v60 as u64));
	v63 = bic_r(v14, v62);
	v64 = any(&v63);
	if v64 {
		v66 = (cx.fp as u64 + 7936);
		v67 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v69 = (cx.fp as u64 + 37376);
		{ let f = [(v69 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v67 as u64) as *mut u8, 176); }
		{ let f = [(v67 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v66 as u64) as *mut u8, 176); }
		v72 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
		v74 = ceq_r(v72, splat(4294967295u32 as u32));
		v75 = and_r(v14, v74);
		v76 = bic_r(v14, v75);
		v77 = any(&v76);
		if v77 {
			'b7: {
				v81 = (words1(v72)[first(&v76)] as u32);
				v82 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v76, a5, a3, v81);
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
				'b12: {
					v140 = add64(v95, splat64(20u64 as u64));
					v141 = lda_u32(v140, v137);
					v145 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v141.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v146 = and_r(v137, v145);
					v147 = bic_r(v137, v145);
					v148 = any(&v146);
					if v148 {
						v152 = lda_u32(add64(v89, splat64(20u64 as u64)), v146);
						v153 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v146, v66, v152);
						v155 = lda_u32(add64(v153, splat64(320u64 as u64)), v146);
						v156 = add_r(splat(320u32 as u32), v155);
						v158 = lda_u32(add64(v153, splat64(616u64 as u64)), v146);
						v160 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v156, v158).0[r], vdupq_n_s32(-2))));
						v163 = v160;
						break 'b12;
					} else {
						v163 = splat(v44 as u32);
						break 'b12;
					}
				}
				'b15: {
					v166 = clt_r(v108, bsl_r(v147, splat(0u32 as u32), v163));
					v167 = and_r(v137, v166);
					v168 = any(&v167);
					if v168 {
						v170 = add64(v89, splat64(20u64 as u64));
						v171 = lda_u32(v170, v167);
						v172 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v167, v66, v171);
						v173 = lda_u32(v170, v167);
						v174 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v167, v66, v173);
						v176 = lda_u32(add64(v174, splat64(616u64 as u64)), v167);
						sta_u32(add64(v172, cat_w(add_r(v176, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v167, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v184 = lda_u32(v140, v137);
					v188 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v184.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v189 = and_r(v137, v188);
					v190 = bic_r(v137, v188);
					v191 = any(&v189);
					if v191 {
						v194 = lda_u32(add64(v89, splat64(24u64 as u64)), v189);
						v195 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v189, v66, v194);
						v197 = lda_u32(add64(v195, splat64(320u64 as u64)), v189);
						v198 = add_r(splat(320u32 as u32), v197);
						v200 = lda_u32(add64(v195, splat64(616u64 as u64)), v189);
						v202 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v198, v200).0[r], vdupq_n_s32(-2))));
						v205 = v202;
						break 'b18;
					} else {
						v205 = splat(v44 as u32);
						break 'b18;
					}
				}
				'b21: {
					v208 = clt_r(v108, bsl_r(v190, splat(0u32 as u32), v205));
					v209 = and_r(v137, v208);
					v210 = any(&v209);
					if v210 {
						v212 = add64(v89, splat64(24u64 as u64));
						v213 = lda_u32(v212, v209);
						v214 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v209, v66, v213);
						v215 = lda_u32(v212, v209);
						v216 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v209, v66, v215);
						v218 = lda_u32(add64(v216, splat64(616u64 as u64)), v209);
						sta_u32(add64(v214, cat_w(add_r(v218, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v209, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v226 = lda_u32(v140, v137);
					v230 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v226.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v231 = and_r(v137, v230);
					v232 = bic_r(v137, v230);
					v233 = any(&v231);
					if v233 {
						v236 = lda_u32(add64(v89, splat64(28u64 as u64)), v231);
						v237 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v231, v66, v236);
						v239 = lda_u32(add64(v237, splat64(320u64 as u64)), v231);
						v240 = add_r(splat(320u32 as u32), v239);
						v242 = lda_u32(add64(v237, splat64(616u64 as u64)), v231);
						v244 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v240, v242).0[r], vdupq_n_s32(-2))));
						v247 = v244;
						break 'b24;
					} else {
						v247 = splat(v44 as u32);
						break 'b24;
					}
				}
				'b27: {
					v250 = clt_r(v108, bsl_r(v232, splat(0u32 as u32), v247));
					v251 = and_r(v137, v250);
					v252 = any(&v251);
					if v252 {
						v254 = add64(v89, splat64(28u64 as u64));
						v255 = lda_u32(v254, v251);
						v256 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v251, v66, v255);
						v257 = lda_u32(v254, v251);
						v258 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v251, v66, v257);
						v260 = lda_u32(add64(v258, splat64(616u64 as u64)), v251);
						sta_u32(add64(v256, cat_w(add_r(v260, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v251, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v268 = lda_u32(v140, v137);
					v272 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v268.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v273 = and_r(v137, v272);
					v274 = bic_r(v137, v272);
					v275 = any(&v273);
					if v275 {
						v278 = lda_u32(add64(v89, splat64(32u64 as u64)), v273);
						v279 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v273, v66, v278);
						v281 = lda_u32(add64(v279, splat64(320u64 as u64)), v273);
						v282 = add_r(splat(320u32 as u32), v281);
						v284 = lda_u32(add64(v279, splat64(616u64 as u64)), v273);
						v286 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v282, v284).0[r], vdupq_n_s32(-2))));
						v289 = v286;
						break 'b30;
					} else {
						v289 = splat(v44 as u32);
						break 'b30;
					}
				}
				'b33: {
					v292 = clt_r(v108, bsl_r(v274, splat(0u32 as u32), v289));
					v293 = and_r(v137, v292);
					v294 = any(&v293);
					if v294 {
						v296 = add64(v89, splat64(32u64 as u64));
						v297 = lda_u32(v296, v293);
						v298 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v66, v297);
						v299 = lda_u32(v296, v293);
						v300 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v66, v299);
						v302 = lda_u32(add64(v300, splat64(616u64 as u64)), v293);
						sta_u32(add64(v298, cat_w(add_r(v302, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v293, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v310 = lda_u32(v140, v137);
					v314 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v310.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v315 = and_r(v137, v314);
					v316 = bic_r(v137, v314);
					v317 = any(&v315);
					if v317 {
						v320 = lda_u32(add64(v89, splat64(36u64 as u64)), v315);
						v321 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, v66, v320);
						v323 = lda_u32(add64(v321, splat64(320u64 as u64)), v315);
						v324 = add_r(splat(320u32 as u32), v323);
						v326 = lda_u32(add64(v321, splat64(616u64 as u64)), v315);
						v328 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v324, v326).0[r], vdupq_n_s32(-2))));
						v331 = v328;
						break 'b36;
					} else {
						v331 = splat(v44 as u32);
						break 'b36;
					}
				}
				'b39: {
					v334 = clt_r(v108, bsl_r(v316, splat(0u32 as u32), v331));
					v335 = and_r(v137, v334);
					v336 = any(&v335);
					if v336 {
						v338 = add64(v89, splat64(36u64 as u64));
						v339 = lda_u32(v338, v335);
						v340 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v335, v66, v339);
						v341 = lda_u32(v338, v335);
						v342 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v335, v66, v341);
						v344 = lda_u32(add64(v342, splat64(616u64 as u64)), v335);
						sta_u32(add64(v340, cat_w(add_r(v344, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v335, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v352 = lda_u32(v140, v137);
					v356 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v352.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v357 = and_r(v137, v356);
					v358 = bic_r(v137, v356);
					v359 = any(&v357);
					if v359 {
						v362 = lda_u32(add64(v89, splat64(40u64 as u64)), v357);
						v363 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v357, v66, v362);
						v365 = lda_u32(add64(v363, splat64(320u64 as u64)), v357);
						v366 = add_r(splat(320u32 as u32), v365);
						v368 = lda_u32(add64(v363, splat64(616u64 as u64)), v357);
						v370 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v366, v368).0[r], vdupq_n_s32(-2))));
						v373 = v370;
						break 'b42;
					} else {
						v373 = splat(v44 as u32);
						break 'b42;
					}
				}
				'b45: {
					v376 = clt_r(v108, bsl_r(v358, splat(0u32 as u32), v373));
					v377 = and_r(v137, v376);
					v378 = any(&v377);
					if v378 {
						v380 = add64(v89, splat64(40u64 as u64));
						v381 = lda_u32(v380, v377);
						v382 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v377, v66, v381);
						v383 = lda_u32(v380, v377);
						v384 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v377, v66, v383);
						v386 = lda_u32(add64(v384, splat64(616u64 as u64)), v377);
						sta_u32(add64(v382, cat_w(add_r(v386, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v377, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v394 = lda_u32(v140, v137);
					v398 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v394.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v399 = and_r(v137, v398);
					v400 = bic_r(v137, v398);
					v401 = any(&v399);
					if v401 {
						v404 = lda_u32(add64(v89, splat64(44u64 as u64)), v399);
						v405 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v399, v66, v404);
						v407 = lda_u32(add64(v405, splat64(320u64 as u64)), v399);
						v408 = add_r(splat(320u32 as u32), v407);
						v410 = lda_u32(add64(v405, splat64(616u64 as u64)), v399);
						v412 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v408, v410).0[r], vdupq_n_s32(-2))));
						v415 = v412;
						break 'b48;
					} else {
						v415 = splat(v44 as u32);
						break 'b48;
					}
				}
				'b51: {
					v418 = clt_r(v108, bsl_r(v400, splat(0u32 as u32), v415));
					v419 = and_r(v137, v418);
					v420 = any(&v419);
					if v420 {
						v422 = add64(v89, splat64(44u64 as u64));
						v423 = lda_u32(v422, v419);
						v424 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v419, v66, v423);
						v425 = lda_u32(v422, v419);
						v426 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v419, v66, v425);
						v428 = lda_u32(add64(v426, splat64(616u64 as u64)), v419);
						sta_u32(add64(v424, cat_w(add_r(v428, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v419, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v436 = lda_u32(v140, v137);
					v440 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v436.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v441 = and_r(v137, v440);
					v442 = bic_r(v137, v440);
					v443 = any(&v441);
					if v443 {
						v446 = lda_u32(add64(v89, splat64(48u64 as u64)), v441);
						v447 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v441, v66, v446);
						v449 = lda_u32(add64(v447, splat64(320u64 as u64)), v441);
						v450 = add_r(splat(320u32 as u32), v449);
						v452 = lda_u32(add64(v447, splat64(616u64 as u64)), v441);
						v454 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v450, v452).0[r], vdupq_n_s32(-2))));
						v457 = v454;
						break 'b54;
					} else {
						v457 = splat(v44 as u32);
						break 'b54;
					}
				}
				v460 = clt_r(v108, bsl_r(v442, splat(0u32 as u32), v457));
				v461 = and_r(v137, v460);
				v462 = any(&v461);
				if v462 {
					v464 = add64(v89, splat64(48u64 as u64));
					v465 = lda_u32(v464, v461);
					v466 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v461, v66, v465);
					v467 = lda_u32(v464, v461);
					v468 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v461, v66, v467);
					v470 = lda_u32(add64(v468, splat64(616u64 as u64)), v461);
					sta_u32(add64(v466, cat_w(add_r(v470, mul_r(splat(4u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v461, splat(0u32 as u32));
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
		if4e119668ba5da16(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v14, a0, a1, a2, v60, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff5fd46131307e29(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	'b5: {
		v1 = k;
		v18 = 0u32;
		v21 = (l64(a0)[first(&v1)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = (l64(a1)[first(&v1)] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a2)[first(&v1)] as u64);
		v32 = eq64(a2, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v1)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a4)[first(&v1)] as u64);
		v42 = eq64(a4, splat64(v40 as u64));
		v43 = bic_r(v1, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a5)[first(&v1)] as u64);
		v47 = eq64(a5, splat64(v45 as u64));
		v48 = bic_r(v1, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a6)[first(&v1)] as u64);
		v52 = eq64(a6, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v58 = lda_u32(add64(a6, splat64(324u64 as u64)), v1);
				v65 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a10), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v66 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v65, splat(a11 as u32));
				v67 = icc7f4f4b1f205633(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
				v68 = ceq_r(v67, a9);
				v69 = v68;
				v70 = and_r(v1, v69);
				v71 = any(&v70);
				if v71 {
					v80 = lda_u32(add64(a1, cat_w(add_r(v66, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v84 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v86 = bsl_r(v70, ceq_r(v80, v84), v68);
					(v89, v90, v91, v92) = (v1, splat(0u32 as u32), splat(v18 as u32), v86);
					break 'b6;
				} else {
					(v89, v90, v91, v92) = (v1, splat(0u32 as u32), splat(v18 as u32), v68);
					break 'b6;
				}
			}
			'l6: loop {
				v93 = any(&v89);
				if v93 {
					v98 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v89);
					v99 = bsl_r(v89, v98, v91);
					v102 = and_r(clt_r(v90, v99), v92);
					v103 = and_r(v89, v102);
					v104 = any(&v103);
					if v104 {
						v107 = (words1(v90)[first(&v103)] as u32);
						v108 = i2b192c62b250a168(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v103, a0, a1, a2, a3, a4, a5, a6, a7, a8, v107);
						v109 = i2b192c62b250a168(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v103, a0, a1, a2, a3, a4, a5, a6, a10, v66, v107);
						v111 = bsl_r(v103, eq64(v108, v109), v92);
						if v104 {
							v115 = bsl_r(v103, add_r(v90, splat(1u32 as u32)), v90);
							(v89, v90, v91, v92) = (v103, v115, v99, v111);
							continue 'l6;
						} else {
							v75 = v111;
							break 'b5;
						}
					} else {
						v75 = v92;
						break 'b5;
					}
				} else {
					v75 = v92;
					break 'b5;
				}
			}
		} else {
			v73 = ib09312624f83af71(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v21, v25, v30, v35, v40, v45, v50, a7, a8, a9, a10, a11, a12);
			v75 = v73;
			break 'b5;
		}
	}
	return v75;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff6467649e027df4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v39: R<1>;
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
			v30 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v23, a2), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
			v31 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v30, splat(a3 as u32));
			v34 = lda_u32(add64(a0, cat_w(v31, R([vdupq_n_u32(0); 1]))), v1);
			v35 = ceq_r(v34, splat(6u32 as u32));
			v37 = orr_r(v35, ceq_r(v34, splat(8u32 as u32)));
			v41 = v37;
			break 'b3;
		} else {
			v39 = i7a155ee45a6d0bf1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2, a3);
			v41 = v39;
			break 'b3;
		}
	}
	return v41;
}

/// `phase_enckeys`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff8cd56090293fb0(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v7: u32;
	let mut v12: i64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: i64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: u64;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: u64;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v123: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v202: R<2>;
	let mut v206: u64;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v223: u64;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<1>;
	v3 = k;
	v7 = 0u32;
	v12 = 0i64;
	v24 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v25 = a0.wrapping_add(240u64);
	v26 = (((v25 as u64)) as *const u64).read_unaligned();
	v27 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(splat(v24 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v28 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(splat(v24 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v29 = and_r(v28, splat(1));
	v30 = R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-1))));
	v31 = fla(cx.fp as u64 + 12288, 32);
	v32 = fla(cx.fp as u64 + 13312, 32);
	i07baecfd5bc39d7d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v25, v30, v29);
	v34 = fla(cx.fp as u64 + 26624, 32);
	cpy(at((cx.fp as u64 + 13312), iota(0), 32), at((cx.fp as u64 + 26624), iota(0), 32), &v3, 32);
	cpy(at((cx.fp as u64 + 12288), iota(0), 32), at((cx.fp as u64 + 13312), iota(0), 32), &v3, 32);
	v37 = mul_r(v27, splat(128u32 as u32));
	v38 = fla(cx.fp as u64 + 12308, 32);
	v39 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
	v40 = add_r(v37, splat(128u32 as u32));
	v42 = clt_r(v39, v40);
	v43 = bic_r(v3, v42);
	v44 = bsl_r(v43, v40, v39);
	v46 = cge_r(v37, v44);
	v47 = and_r(v3, v46);
	v48 = bic_r(v3, v47);
	v49 = any(&v48);
	if v49 {
		'b5: {
			v51 = i5f8d2aafcdf1eb96(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v48, splat64(a0 as u64), v31, splat(0u32 as u32));
			v52 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v54 = i5f8d2aafcdf1eb96(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v48, splat64(a0 as u64), v31, sub_r(v52, splat(1u32 as u32)));
			v55 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v56 = i0e4750cc3f51e36b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v48, v51, v54, v55);
			v57 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v59 = cgt_r(v37, splat(0u32 as u32));
			v60 = and_r(v48, v59);
			v61 = bic_r(v48, v59);
			v62 = any(&v60);
			if v62 {
				v66 = i5f8d2aafcdf1eb96(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v60, splat64(a0 as u64), v31, sub_r(v37, splat(1u32 as u32)));
				v69 = v66;
				break 'b5;
			} else {
				v69 = splat64(v12 as u64);
				break 'b5;
			}
		}
		v70 = bsl_w(v61, splat64((0i64 as i64) as u64), v69);
		v71 = fla(cx.fp as u64 + 16128, 16);
		v72 = fla(cx.fp as u64 + 21504, 16);
		{ let i = words1(iota(0)); stj_u64(v48, splat64(((!0u64)) as u64), |j| (((cx.fp as u64 + 21504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 21512, 16);
		{ let i = words1(iota(0)); stj_u64(v48, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 21512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v77 = fla(cx.fp as u64 + 22016, 16);
		cpy(at((cx.fp as u64 + 22016), iota(0), 16), at((cx.fp as u64 + 21504), iota(0), 16), &v48, 16);
		v79 = fla(cx.fp as u64 + 16640, 16);
		cpy(at((cx.fp as u64 + 16640), iota(0), 16), at((cx.fp as u64 + 22016), iota(0), 16), &v48, 16);
		cpy(at((cx.fp as u64 + 16128), iota(0), 16), at((cx.fp as u64 + 16640), iota(0), 16), &v48, 16);
		v82 = fla(cx.fp as u64 + 17152, 16);
		{ let i = words1(iota(0)); stj_u64(v48, splat64(0u64 as u64), |j| (((cx.fp as u64 + 21504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v48, splat64(v57 as u64), |j| (((cx.fp as u64 + 21512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		cpy(at((cx.fp as u64 + 22016), iota(0), 16), at((cx.fp as u64 + 21504), iota(0), 16), &v48, 16);
		v86 = fla(cx.fp as u64 + 17664, 16);
		cpy(at((cx.fp as u64 + 17664), iota(0), 16), at((cx.fp as u64 + 22016), iota(0), 16), &v48, 16);
		cpy(at((cx.fp as u64 + 17152), iota(0), 16), at((cx.fp as u64 + 17664), iota(0), 16), &v48, 16);
		(v90, v91, v92, v93, v94, v95, v96, v97, v98) = (v48, v37, splat64((9223372036854775807i64 as i64) as u64), splat64(v12 as u64), splat64(v57 as u64), splat64(v12 as u64), v70, splat(v7 as u32), splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v99 = any(&v90);
				if v99 {
					v151 = clt_r(v91, v44);
					v152 = and_r(v90, v151);
					v153 = any(&v152);
					if v153 {
						'b14: {
							v156 = i5f8d2aafcdf1eb96(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v152, splat64(a0 as u64), v31, v91);
							v158 = lt64s(v156, v92);
							v159 = and_r(v152, v158);
							v160 = bic_r(v152, v158);
							v162 = bsl_w(v160, v92, bsl_w(v159, v156, v93));
							v163 = bsl_w(v152, v162, v92);
							v165 = lt64s(v94, v156);
							v166 = and_r(v152, v165);
							v167 = bic_r(v152, v165);
							v169 = bsl_w(v167, v94, bsl_w(v166, v156, v95));
							v170 = bsl_w(v152, v169, v94);
							v171 = ceq_r(v91, splat(0u32 as u32));
							v174 = orr_r(v171, ne64(v156, v96));
							v175 = and_r(v152, v174);
							v176 = bic_r(v152, v174);
							v178 = bsl_r(v176, splat(0u32 as u32), bsl_r(v175, splat(1u32 as u32), v97));
							v180 = bsl_r(v152, add_r(v98, v178), v98);
							v181 = bsl_w(v152, v156, v96);
							v182 = fla(cx.fp as u64 + 18944, 16);
							v183 = fla(cx.fp as u64 + 19456, 16);
							i8ffa4da3da22818e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v152, v156, v51, v91, v56);
							v185 = fla(cx.fp as u64 + 26112, 16);
							cpy(at((cx.fp as u64 + 19456), iota(0), 16), at((cx.fp as u64 + 26112), iota(0), 16), &v152, 16);
							cpy(at((cx.fp as u64 + 18944), iota(0), 16), at((cx.fp as u64 + 19456), iota(0), 16), &v152, 16);
							v188 = fla(cx.fp as u64 + 19968, 16);
							v189 = (l64(v71)[first(&v152)] as u64);
							v191 = eq64(v71, splat64(v189 as u64));
							v192 = bic_r(v152, v191);
							v193 = (l64(v182)[first(&v152)] as u64);
							v195 = eq64(v182, splat64(v193 as u64));
							v196 = bic_r(v152, v195);
							v197 = orr_r(v192, v196);
							v198 = any(&v197);
							if v198 {
								ic86306dd1ba6441f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v152, v71, v182);
								v202 = fla(cx.fp as u64 + 23040, 16);
								cpy(at((cx.fp as u64 + 19968), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v152, 16);
								break 'b14;
							} else {
								i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v152, v189, v193);
								v206 = (cx.fp as u64 + 23040);
								cpy(at((cx.fp as u64 + 19968), iota(0), 16), [(v206 as u64); 16], &v152, 16);
								break 'b14;
							}
						}
						'b17: {
							cpy(at((cx.fp as u64 + 16128), iota(0), 16), at((cx.fp as u64 + 19968), iota(0), 16), &v152, 16);
							v210 = fla(cx.fp as u64 + 20480, 16);
							v211 = (l64(v82)[first(&v152)] as u64);
							v213 = eq64(v82, splat64(v211 as u64));
							v214 = bic_r(v152, v213);
							v215 = orr_r(v214, v196);
							v216 = any(&v215);
							if v216 {
								i0f127fdee437cd2b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v152, v82, v182);
								v219 = fla(cx.fp as u64 + 23040, 16);
								cpy(at((cx.fp as u64 + 20480), iota(0), 16), at((cx.fp as u64 + 23040), iota(0), 16), &v152, 16);
								break 'b17;
							} else {
								iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v152, v211, v193);
								v223 = (cx.fp as u64 + 23040);
								cpy(at((cx.fp as u64 + 20480), iota(0), 16), [(v223 as u64); 16], &v152, 16);
								break 'b17;
							}
						}
						cpy(at((cx.fp as u64 + 17152), iota(0), 16), at((cx.fp as u64 + 20480), iota(0), 16), &v152, 16);
						v227 = bic_r(v152, v47);
						v228 = any(&v227);
						if v228 {
							v231 = bsl_r(v227, add_r(v91, splat(1u32 as u32)), v91);
							(v90, v91, v92, v93, v94, v95, v96, v97, v98) = (v227, v231, v163, v162, v170, v169, v181, v178, v180);
							continue 'l6;
						} else {
							(v101, v102, v103) = (v163, v170, v180);
							break 'b11;
						}
					} else {
						(v101, v102, v103) = (v92, v94, v98);
						break 'b11;
					}
				} else {
					(v101, v102, v103) = (v92, v94, v98);
					break 'b11;
				}
			}
			v104 = fla(cx.fp as u64 + 21504, 104);
			cpy(at((cx.fp as u64 + 21504), iota(0), 104), [(v25 as u64); 16], &v48, 104);
			v106 = fla(cx.fp as u64 + 21548, 104);
			v107 = ld_u32(((cx.fp as u64 + 21548)) as *const u8, iota(0), 104);
			v109 = add_r(mul_r(splat(2u32 as u32), v30), v29);
			v110 = fla(cx.fp as u64 + 21596, 104);
			v111 = ld_u32(((cx.fp as u64 + 21596)) as *const u8, iota(0), 104);
			v115 = add_r(v107, mul_r(add_r(mul_r(v109, v111), v27), splat(64u32 as u32)));
			{ let i = words1(v115); stj_u64(v48, v101, |j| ((0u64.wrapping_add((v26 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v119 = add_r(v115, splat(8u32 as u32));
			{ let i = words1(v119); stj_u64(v48, v102, |j| ((0u64.wrapping_add((v26 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v123 = add_r(v115, splat(16u32 as u32));
			v125 = add64(splat64(v26 as u64), cat_w(v123, R([vdupq_n_u32(0); 1])));
			v126 = ld_u64(((cx.fp as u64 + 16128)) as *const u8, iota(0), 16);
			{ let i = words1(v123); stj_u64(v48, v126, |j| ((0u64.wrapping_add((v26 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v128 = add_r(v115, splat(24u32 as u32));
			v130 = add64(splat64(v26 as u64), cat_w(v128, R([vdupq_n_u32(0); 1])));
			v131 = fla(cx.fp as u64 + 16136, 16);
			v132 = ld_u64(((cx.fp as u64 + 16136)) as *const u8, iota(0), 16);
			{ let i = words1(v128); stj_u64(v48, v132, |j| ((0u64.wrapping_add((v26 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v134 = add_r(v115, splat(32u32 as u32));
			v136 = add64(splat64(v26 as u64), cat_w(v134, R([vdupq_n_u32(0); 1])));
			v137 = ld_u64(((cx.fp as u64 + 17152)) as *const u8, iota(0), 16);
			{ let i = words1(v134); stj_u64(v48, v137, |j| ((0u64.wrapping_add((v26 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v139 = add_r(v115, splat(40u32 as u32));
			v141 = add64(splat64(v26 as u64), cat_w(v139, R([vdupq_n_u32(0); 1])));
			v142 = fla(cx.fp as u64 + 17160, 16);
			v143 = ld_u64(((cx.fp as u64 + 17160)) as *const u8, iota(0), 16);
			{ let i = words1(v139); stj_u64(v48, v143, |j| ((0u64.wrapping_add((v26 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v145 = add_r(v115, splat(56u32 as u32));
			{ let i = words1(v145); stj_u32(v48, v103, |j| ((0u64.wrapping_add((v26 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `k0_pass_stmts_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff9dca3586719ef1(cx: Cx) {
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
	ife4e8ce1e4c753d3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_sketch_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffb3d72a5d86beb0(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	'b5: {
		v3 = k;
		v12 = (l64(a0)[first(&v3)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a3)[first(&v3)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v3, 208);
					break 'b6;
				} else {
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 45056, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v3)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v3, v49);
				v51 = any(&v50);
				if v51 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v43, v45);
					v54 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v47, v45);
					v58 = fla(cx.fp as u64 + 28672, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
			v62 = (((v41 as u64)) as *const u32).read_unaligned();
			v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v62 as u32));
			v64 = fla(cx.fp as u64 + 25600, 64);
			cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
			v66 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
			v68 = lda_u32(add64(v66, splat64(8u64 as u64)), v3);
			v70 = cne_r(v68, splat(0u32 as u32));
			v71 = bic_r(v3, v70);
			v72 = any(&v71);
			if v72 {
				v74 = fla(cx.fp as u64 + 25600, 208);
				cpy(at((cx.fp as u64 + 25600), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v71, 208);
				v76 = fla(cx.fp as u64 + 25784, 208);
				v77 = ld_u64(((cx.fp as u64 + 25784)) as *const u8, iota(0), 208);
				v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v71);
				v80 = bsl_r(v71, v79, splat(0u32 as u32));
				v29 = v80;
				break 'b5;
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = iad3b5a976527314c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

