//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_enc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85a1fcec031b97d7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: i64;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: i64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v178: bool;
	let mut v168: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v180: R<1>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v208: bool;
	let mut v333: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v353: R<1>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v322: R<1>;
	let mut v326: R<1>;
	let mut v425: R<1>;
	v6 = k;
	v10 = 0u32;
	v19 = 0i64;
	v32 = add64(a0, splat64(328u64 as u64));
	v33 = lda_u32(v32, v6);
	v34 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v33); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v35 = lda_u32(v32, v6);
	v36 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v35); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v37 = add64(a0, splat64(240u64 as u64));
	v39 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v40 = i0bd2835c8fa92152(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v37, v39, v34);
	v42 = ceq_r(v40, splat(0u32 as u32));
	v43 = and_r(v6, v42);
	v44 = bic_r(v6, v43);
	v45 = any(&v44);
	if v45 {
		'b5: {
			v47 = fla(cx.fp as u64 + 12288, 32);
			v49 = lda_u32(add64(a0, splat64(312u64 as u64)), v44);
			v51 = ceq_r(v49, splat(2u32 as u32));
			v52 = bic_r(v44, v51);
			v53 = mul_r(v36, splat(128u32 as u32));
			v55 = bsl_r(v52, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v56 = fla(cx.fp as u64 + 13312, 32);
			v57 = (l64(v37)[first(&v44)] as u64);
			v59 = eq64(v37, splat64(v57 as u64));
			v60 = bic_r(v44, v59);
			v61 = any(&v60);
			if v61 {
				i742ad923433ab0b3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, v37, v34, splat(0u32 as u32), v55);
				v65 = fla(cx.fp as u64 + 41984, 32);
				cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 41984), &v44, 32);
				break 'b5;
			} else {
				ib5ec4806afe30df4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, v57, v34, 0u32, v55);
				v69 = fla(cx.fp as u64 + 41984, 32);
				cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 41984), &v44, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyb((cx.fp as u64 + 12288), (cx.fp as u64 + 13312), &v44, 32);
			v73 = fla(cx.fp as u64 + 12304, 32);
			v74 = ld_u32(((cx.fp as u64 + 12304)) as *const u8, iota(0), 32);
			v75 = sub_r(v53, v74);
			v76 = fla(cx.fp as u64 + 12308, 32);
			v77 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v78 = add_r(v75, splat(128u32 as u32));
			v80 = clt_r(v77, v78);
			v81 = bic_r(v44, v80);
			v82 = bsl_r(v81, v78, v77);
			v83 = ceq_r(v40, splat(6u32 as u32));
			v84 = ic83c629e0cb8aafd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, splat(0u32 as u32));
			v85 = ie41f592940290efb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, splat(0u32 as u32), v83);
			v86 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v88 = ic83c629e0cb8aafd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, sub_r(v86, splat(1u32 as u32)));
			v89 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v91 = ie41f592940290efb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, sub_r(v89, splat(1u32 as u32)), v83);
			v92 = cgt_r(v75, splat(0u32 as u32));
			v93 = v92;
			v94 = and_r(v44, v93);
			v95 = bic_r(v44, v93);
			v96 = any(&v94);
			if v96 {
				v99 = ic83c629e0cb8aafd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v94, a0, v47, sub_r(v75, splat(1u32 as u32)));
				v102 = v99;
				break 'b8;
			} else {
				v102 = splat64(v19 as u64);
				break 'b8;
			}
		}
		'b11: {
			v103 = bsl_w(v95, splat64((0i64 as i64) as u64), v102);
			if v96 {
				v106 = ie41f592940290efb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v94, a0, v47, sub_r(v75, splat(1u32 as u32)), v83);
				v109 = v106;
				break 'b11;
			} else {
				v109 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v110 = bsl_w(v95, splat64((0i64 as i64) as u64), v109);
		(v112, v113) = (v44, splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v114 = any(&v112);
				if v114 {
					v117 = clt_r(v113, v40);
					v118 = and_r(v112, v117);
					v119 = any(&v118);
					if v119 {
						v122 = fla(cx.fp as u64 + 15104, 48);
						v123 = cat_w(v113, R([vdupq_n_u32(0); 1]));
						v124 = mul64(v123, splat64(8u64 as u64));
						v125 = add64(v122, v124);
						v126 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v118, v113, v84, v85);
						sta_u64(v125, v118, v126);
						v128 = fla(cx.fp as u64 + 16640, 48);
						v129 = add64(v128, v124);
						v130 = lda_u64(v125, v118);
						v131 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v118, v113, v88, v91);
						v132 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
						v133 = ic51b3481f70696ac(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v118, v130, v131, v132);
						sta_u64(v129, v118, v133);
						v135 = fla(cx.fp as u64 + 18176, 48);
						sta_u64(add64(v135, v124), v118, splat64((9223372036854775807i64 as i64) as u64));
						v138 = fla(cx.fp as u64 + 19712, 48);
						v139 = add64(v138, v124);
						v140 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v139, v118, splat64(v140 as u64));
						v142 = fla(cx.fp as u64 + 21248, 48);
						v143 = add64(v142, v124);
						v144 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v118, v113, v103, v110);
						sta_u64(v143, v118, v144);
						v146 = fla(cx.fp as u64 + 22784, 48);
						v147 = add64(v146, v124);
						sta_u64(v147, v118, splat64(((!0u64)) as u64));
						v150 = fla(cx.fp as u64 + 25856, 48);
						sta_u64(add64(v150, v124), v118, splat64((9223372036854775807i64 as i64) as u64));
						v153 = fla(cx.fp as u64 + 24320, 48);
						sta_u64(add64(v153, v124), v118, splat64(0u64 as u64));
						v156 = fla(cx.fp as u64 + 27392, 48);
						sta_u64(add64(v156, v124), v118, splat64(v140 as u64));
						v159 = fla(cx.fp as u64 + 28928, 24);
						sta_u32(add64(v159, mul64(v123, splat64(4u64 as u64))), v118, splat(0u32 as u32));
						v163 = bic_r(v118, v43);
						v164 = any(&v163);
						if v164 {
							v168 = bsl_r(v163, add_r(v113, splat(1u32 as u32)), v113);
							(v112, v113) = (v163, v168);
							continue 'l12;
						} else {
							(v171, v172, v173, v174, v175, v176, v177) = (v44, v75, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v92, splat(v10 as u32));
							break 'b17;
						}
					} else {
						(v171, v172, v173, v174, v175, v176, v177) = (v44, v75, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v92, splat(v10 as u32));
						break 'b17;
					}
				} else {
					(v171, v172, v173, v174, v175, v176, v177) = (v44, v75, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v92, splat(v10 as u32));
					break 'b17;
				}
			}
			'l17: loop {
				'b24: {
					v178 = any(&v171);
					if v178 {
						v183 = clt_r(v172, v82);
						v184 = and_r(v171, v183);
						v185 = any(&v184);
						if v185 {
							v188 = ic83c629e0cb8aafd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v184, a0, v47, v172);
							v189 = ie41f592940290efb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v184, a0, v47, v172, v83);
							v190 = v188;
							v193 = sub64(v190, v189);
							v194 = eor_r(v188, v189);
							v200 = bsl_r(v184, orr_r(v173, and_r(v83, lt64s(and_r(v194, eor_r(v188, v193)), splat64((0i64 as i64) as u64)))), v173);
							(v203, v204, v205, v206, v207) = (v184, splat(0u32 as u32), v174, v175, v177);
							'l25: loop {
								'b33: {
									v208 = any(&v203);
									if v208 {
										v218 = clt_r(v204, v40);
										v219 = and_r(v203, v218);
										v220 = any(&v219);
										if v220 {
											v223 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v219, v204, v188, v189);
											v224 = fla(cx.fp as u64 + 18176, 48);
											v225 = cat_w(v204, R([vdupq_n_u32(0); 1]));
											v226 = mul64(v225, splat64(8u64 as u64));
											v227 = add64(v224, v226);
											v228 = lda_u64(v227, v219);
											v230 = lt64s(v223, v228);
											v231 = and_r(v219, v230);
											v232 = bic_r(v219, v230);
											v233 = bsl_w(v231, v223, v205);
											v234 = lda_u64(v227, v232);
											v235 = bsl_w(v232, v234, v233);
											sta_u64(v227, v219, v235);
											v237 = fla(cx.fp as u64 + 19712, 48);
											v238 = add64(v237, v226);
											v239 = lda_u64(v238, v219);
											v241 = lt64s(v239, v223);
											v242 = and_r(v219, v241);
											v243 = bic_r(v219, v241);
											v244 = bsl_w(v242, v223, v206);
											v245 = lda_u64(v238, v243);
											v246 = bsl_w(v243, v245, v244);
											sta_u64(v238, v219, v246);
											v248 = fla(cx.fp as u64 + 28928, 24);
											v250 = add64(v248, mul64(v225, splat64(4u64 as u64)));
											v251 = ceq_r(v176, R([vdupq_n_u32(0); 1]));
											v252 = v251;
											v253 = bic_r(v219, v252);
											v254 = fla(cx.fp as u64 + 21248, 48);
											v255 = add64(v254, v226);
											v256 = lda_u64(v255, v253);
											v259 = orr_r(v251, ne64(v223, v256));
											v260 = and_r(v219, v259);
											v261 = bic_r(v219, v259);
											v263 = bsl_r(v261, splat(0u32 as u32), bsl_r(v260, splat(1u32 as u32), v207));
											v264 = lda_u32(v250, v219);
											sta_u32(v250, v219, add_r(v264, v263));
											sta_u64(v255, v219, v223);
											v268 = fla(cx.fp as u64 + 33280, 16);
											v269 = fla(cx.fp as u64 + 15104, 48);
											v271 = lda_u64(add64(v269, v226), v219);
											v272 = fla(cx.fp as u64 + 16640, 48);
											v274 = lda_u64(add64(v272, v226), v219);
											v275 = fla(cx.fp as u64 + 33792, 16);
											i16296a7bc62db161(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v219, v223, v271, v172, v274);
											v277 = fla(cx.fp as u64 + 41472, 16);
											cpyb((cx.fp as u64 + 33792), (cx.fp as u64 + 41472), &v219, 16);
											cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 33792), &v219, 16);
											v280 = fla(cx.fp as u64 + 34304, 16);
											v281 = fla(cx.fp as u64 + 22784, 48);
											v282 = add64(v281, v226);
											v283 = lda_u64(v282, v219);
											{ let i = words1(iota(0)); stj_u64(v219, v283, |j| (((cx.fp as u64 + 34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v285 = fla(cx.fp as u64 + 34312, 16);
											v286 = fla(cx.fp as u64 + 25856, 48);
											v287 = add64(v286, v226);
											v288 = lda_u64(v287, v219);
											{ let i = words1(iota(0)); stj_u64(v219, v288, |j| (((cx.fp as u64 + 34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v290 = fla(cx.fp as u64 + 34816, 16);
											v291 = fla(cx.fp as u64 + 24320, 48);
											v292 = add64(v291, v226);
											v293 = lda_u64(v292, v219);
											{ let i = words1(iota(0)); stj_u64(v219, v293, |j| (((cx.fp as u64 + 34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v295 = fla(cx.fp as u64 + 34824, 16);
											v296 = fla(cx.fp as u64 + 27392, 48);
											v297 = add64(v296, v226);
											v298 = lda_u64(v297, v219);
											{ let i = words1(iota(0)); stj_u64(v219, v298, |j| (((cx.fp as u64 + 34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v300 = fla(cx.fp as u64 + 35328, 16);
											i11f0a35fbba01111(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v219, v280, v268);
											v302 = fla(cx.fp as u64 + 38400, 16);
											cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 38400), &v219, 16);
											cpyb((cx.fp as u64 + 34304), (cx.fp as u64 + 35328), &v219, 16);
											v305 = fla(cx.fp as u64 + 35840, 16);
											ia787b3a12c616551(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v219, v290, v268);
											cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 38400), &v219, 16);
											cpyb((cx.fp as u64 + 34816), (cx.fp as u64 + 35840), &v219, 16);
											v309 = ld_u64(((cx.fp as u64 + 34304)) as *const u8, iota(0), 16);
											sta_u64(v282, v219, v309);
											v311 = ld_u64(((cx.fp as u64 + 34312)) as *const u8, iota(0), 16);
											sta_u64(v287, v219, v311);
											v313 = ld_u64(((cx.fp as u64 + 34816)) as *const u8, iota(0), 16);
											sta_u64(v292, v219, v313);
											v315 = ld_u64(((cx.fp as u64 + 34824)) as *const u8, iota(0), 16);
											sta_u64(v297, v219, v315);
											v317 = bic_r(v219, v43);
											v318 = any(&v317);
											if v318 {
												v322 = bsl_r(v317, add_r(v204, splat(1u32 as u32)), v204);
												(v203, v204, v205, v206, v207) = (v317, v322, v235, v246, v263);
												continue 'l25;
											} else {
												(v210, v211, v212) = (v235, v246, v263);
												break 'b33;
											}
										} else {
											(v210, v211, v212) = (v205, v206, v207);
											break 'b33;
										}
									} else {
										(v210, v211, v212) = (v205, v206, v207);
										break 'b33;
									}
								}
								v213 = bic_r(v184, v43);
								v214 = bsl_r(v213, splat(if true { u32::MAX } else { 0 }), v176);
								v215 = any(&v213);
								if v215 {
									v326 = bsl_r(v213, add_r(v172, splat(1u32 as u32)), v172);
									(v171, v172, v173, v174, v175, v176, v177) = (v213, v326, v200, v210, v211, v214, v212);
									continue 'l17;
								} else {
									v180 = v200;
									break 'b24;
								}
							}
						} else {
							v180 = v173;
							break 'b24;
						}
					} else {
						v180 = v173;
						break 'b24;
					}
				}
				(v329, v330, v331, v332) = (v44, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32));
				'l26: loop {
					v333 = any(&v329);
					if v333 {
						v336 = clt_r(v330, v40);
						v337 = and_r(v329, v336);
						v338 = any(&v337);
						if v338 {
							v341 = fla(cx.fp as u64 + 36864, 104);
							cpy(at((cx.fp as u64 + 36864), iota(0), 104), l64(v37), &v337, 104);
							v343 = fla(cx.fp as u64 + 36900, 104);
							v344 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 104);
							v345 = fla(cx.fp as u64 + 36952, 104);
							v346 = ld_u32(((cx.fp as u64 + 36952)) as *const u8, iota(0), 104);
							v353 = bsl_r(v337, add_r(v344, mul_r(add_r(mul_r(add_r(mul_r(v34, v346), v36), splat(6u32 as u32)), v330), splat(64u32 as u32))), v331);
							v354 = lda_u64(v37, v337);
							v356 = add64(v354, cat_w(v353, R([vdupq_n_u32(0); 1])));
							v357 = fla(cx.fp as u64 + 18176, 48);
							v358 = cat_w(v330, R([vdupq_n_u32(0); 1]));
							v359 = mul64(v358, splat64(8u64 as u64));
							v361 = lda_u64(add64(v357, v359), v337);
							sta_u64(v356, v337, v361);
							v363 = lda_u64(v37, v337);
							v366 = add64(v363, cat_w(add_r(v353, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
							v367 = fla(cx.fp as u64 + 19712, 48);
							v369 = lda_u64(add64(v367, v359), v337);
							sta_u64(v366, v337, v369);
							v371 = lda_u64(v37, v337);
							v374 = add64(v371, cat_w(add_r(v353, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
							v375 = fla(cx.fp as u64 + 22784, 48);
							v377 = lda_u64(add64(v375, v359), v337);
							sta_u64(v374, v337, v377);
							v379 = lda_u64(v37, v337);
							v382 = add64(v379, cat_w(add_r(v353, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
							v383 = fla(cx.fp as u64 + 25856, 48);
							v385 = lda_u64(add64(v383, v359), v337);
							sta_u64(v382, v337, v385);
							v387 = lda_u64(v37, v337);
							v390 = add64(v387, cat_w(add_r(v353, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
							v391 = fla(cx.fp as u64 + 24320, 48);
							v393 = lda_u64(add64(v391, v359), v337);
							sta_u64(v390, v337, v393);
							v395 = lda_u64(v37, v337);
							v398 = add64(v395, cat_w(add_r(v353, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
							v399 = fla(cx.fp as u64 + 27392, 48);
							v401 = lda_u64(add64(v399, v359), v337);
							sta_u64(v398, v337, v401);
							v403 = lda_u64(v37, v337);
							v406 = add64(v403, cat_w(add_r(v353, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
							v407 = fla(cx.fp as u64 + 28928, 24);
							v410 = lda_u32(add64(v407, mul64(v358, splat64(4u64 as u64))), v337);
							v413 = and_r(ceq_r(v330, splat(0u32 as u32)), v180);
							v414 = and_r(v337, v413);
							v415 = bic_r(v337, v413);
							v417 = bsl_r(v415, splat(0u32 as u32), bsl_r(v414, splat(65536u32 as u32), v332));
							sta_u32(v406, v337, orr_r(v410, v417));
							v420 = bic_r(v337, v43);
							v421 = any(&v420);
							if v421 {
								v425 = bsl_r(v420, add_r(v330, splat(1u32 as u32)), v330);
								(v329, v330, v331, v332) = (v420, v425, v353, v417);
								continue 'l26;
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
		}
	} else {
		return ;
	}
}

/// `wv_flips`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i868726b683139811(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: u32;
	let mut v53: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
			v31 = lda_u32(add64(v27, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v36 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v37 = and_r(v1, v36);
			v38 = bic_r(v1, v37);
			v39 = any(&v38);
			if v39 {
				'b8: {
					v45 = add64(a0, splat64(184u64 as u64));
					v46 = lda_u64(v45, v38);
					v47 = (a4 > (0i64 as i32));
					if v47 {
						v52 = 3u32;
						break 'b8;
					} else {
						v52 = 2u32;
						break 'b8;
					}
				}
				'b11: {
					v53 = mul_r(splat(8u32 as u32), a2);
					v59 = lda_u32(add64(v46, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v53, splat(v52 as u32)))), R([vdupq_n_u32(0); 1]))), v38);
					v60 = lda_u64(v45, v38);
					if v47 {
						v64 = 2u32;
						break 'b11;
					} else {
						v64 = 3u32;
						break 'b11;
					}
				}
				'b14: {
					v70 = lda_u32(add64(v60, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v53, splat(v64 as u32)))), R([vdupq_n_u32(0); 1]))), v38);
					v71 = i2c667e8ab1f5795f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v38, a0, a1, a2, v59, a3, v70);
					v72 = ceq_r(v71, splat(4294967295u32 as u32));
					v73 = v72;
					v74 = and_r(v38, v73);
					v75 = any(&v74);
					if v75 {
						v77 = i2c667e8ab1f5795f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v74, a0, a1, a2, v59, a3, v59);
						v79 = bsl_r(v74, ceq_r(v77, a3), v72);
						v82 = v79;
						break 'b14;
					} else {
						v82 = v72;
						break 'b14;
					}
				}
				v83 = bsl_r(v38, v82, splat(if true { u32::MAX } else { 0 }));
				v43 = v83;
				break 'b5;
			} else {
				v43 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v41 = i1af23176f3b0874a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, a1, a2, a3, a4);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i868da4eb938391a6(cx: Cx) {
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
	ic74c054df247cf00(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86c156b577987fd8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = ibc76f91b322d8604(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = id6ebd3fe66b35027(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = if3ebd1067b99cc74(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `sk_labels_begin`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86ed16562d52500d(cx: Cx, k: R<1>, a0: u64) {
	let mut v5: R<1>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86f3ad3f99968fe0(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v11: i64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = i473bcbace9c9f4c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, splat(a2 as u32));
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i3bcacb247f48eeb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = i473bcbace9c9f4c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, splat(0u32 as u32));
			v29 = i3bcacb247f48eeb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, v28, a1);
			v31 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 1]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<1, 2>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<1, 2>(cat_w(v33, R([vdupq_n_u32(0); 1]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i872548fad3a5140c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i2c3db309f32ad5d2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `wv_end_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i879e570bba20ec17(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v1)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
			v35 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v28, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
			v36 = i5d834b8bb1a14319(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v35);
			v38 = ceq_r(v36, splat(0u32 as u32));
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				v46 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v39, a0, v35, splat(a4 as u32));
				v50 = lda_u32(add64(a0, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v39);
				v51 = iff679e1f709ab253(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v39, a1, v50);
				v52 = bsl_r(v39, v51, splat(4294967295u32 as u32));
				v44 = v52;
				break 'b5;
			} else {
				v44 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v42 = i97146dbc3a816d5f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, v20, a3, a4);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `chains_finish`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i883011432e2d7e4e(cx: Cx) {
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
	i3b1bb70f21dc2bf5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8908ffca2c90087c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: R<1>, a6: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v35: i32;
	let mut v36: bool;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v69: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: u32;
	let mut v67: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v80: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v145: bool;
	let mut v132: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v147: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v210: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v234: bool;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v224: R<1>;
	let mut v248: R<1>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v290: R<2>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	'b3: {
		v4 = k;
		v13 = 0u32;
		v35 = 0i32;
		v36 = false;
		v38 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v44 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v38.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v46 == 0u32)) {
			v69 = splat(a6 as u32);
			break 'b3;
		} else {
			v50 = a0.wrapping_add(208u64);
			v51 = (cx.fp as u64 + 18944);
			{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v51 as u64) as *mut u8, 48); }
			v53 = (((v51 as u64)) as *const u64).read_unaligned();
			v54 = (cx.fp as u64 + 18968);
			v55 = (((v54 as u64)) as *const u32).read_unaligned();
			v56 = add_r(splat(v55 as u32), a2);
			v60 = ld_u32((0u64.wrapping_add((v53 as u64))) as *const u8, ix_on(v4, v56), 4);
			v61 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, v60);
			v62 = i2ea4dad9c708f397(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v4, v42, a1);
			v64 = 328u32.wrapping_add(4u32.wrapping_mul(v46));
			v67 = (((v40.wrapping_add(((v64 as u64))) as u64)) as *const u32).read_unaligned();
			(v71, v72, v73, v74, v75, v76, v77) = (v4, splat(0u32 as u32), splat(4294967295u32 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
			'l4: loop {
				'b9: {
					v78 = any(&v71);
					if v78 {
						v87 = clt_r(v72, splat(v67 as u32));
						v90 = and_r(v87, ceq_r(v73, splat(4294967295u32 as u32)));
						v91 = and_r(v71, v90);
						v92 = any(&v91);
						if v92 {
							'b14: {
								v95 = bsl_r(v91, splat(v64 as u32), v74);
								v96 = add_r(v95, splat(4u32 as u32));
								v97 = mul_r(splat(5u32 as u32), v72);
								v100 = add_r(v96, mul_r(splat(4u32 as u32), add_r(v97, splat(0u32 as u32))));
								v103 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v91, v100), 1);
								v104 = bsl_r(v91, v103, v75);
								v105 = ceq_r(v104, a2);
								v106 = v105;
								v107 = and_r(v91, v106);
								v108 = any(&v107);
								if v108 {
									v111 = bsl_r(v107, splat(v64 as u32), v76);
									v112 = add_r(v111, splat(4u32 as u32));
									v115 = add_r(v112, mul_r(splat(4u32 as u32), add_r(v97, splat(1u32 as u32))));
									v118 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v107, v115), 1);
									v119 = bsl_r(v107, v118, v77);
									v121 = bsl_r(v107, ceq_r(v119, v62), v105);
									(v124, v125, v126) = (v121, v111, v119);
									break 'b14;
								} else {
									(v124, v125, v126) = (v105, v76, v77);
									break 'b14;
								}
							}
							v127 = v124;
							v128 = and_r(v91, v127);
							v129 = bsl_r(v128, v72, v73);
							if v92 {
								v132 = bsl_r(v91, add_r(v72, splat(1u32 as u32)), v72);
								(v71, v72, v73, v74, v75, v76, v77) = (v91, v132, v129, v95, v104, v125, v126);
								continue 'l4;
							} else {
								v80 = v129;
								break 'b9;
							}
						} else {
							v80 = v73;
							break 'b9;
						}
					} else {
						v80 = v73;
						break 'b9;
					}
				}
				v82 = ceq_r(v80, splat(4294967295u32 as u32));
				v83 = and_r(v4, v82);
				v84 = bic_r(v4, v83);
				v85 = any(&v84);
				if v85 {
					v137 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v140, v141, v142, v143, v144) = (v84, splat(0u32 as u32), splat(v13 as u32), v137, splat(v13 as u32));
					'l15: loop {
						'b22: {
							v145 = any(&v140);
							if v145 {
								v181 = add_r(a1, splat(8u32 as u32));
								v184 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v140, v181), 1);
								v185 = bsl_r(v140, v184, v142);
								v187 = clt_r(v141, v185);
								v188 = and_r(v140, v187);
								v189 = any(&v188);
								if v189 {
									'b26: {
										v195 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v141.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v196 = and_r(v188, v195);
										v197 = any(&v196);
										if v197 {
											v204 = bsl_r(v196, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v141)))), v144);
											v205 = i4f8ea8c67ee67f19(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v196, a0, v204);
											v206 = v205;
											v210 = bsl_r(v196, mul_r(eor_r(v143, (lo::<1, 2>(v206))), splat(2246822519u32 as u32)), v143);
											v215 = bsl_r(v196, mul_r(eor_r(v210, (lo::<1, 2>(shr64(v206, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v143);
											(v218, v219) = (v215, v204);
											break 'b26;
										} else {
											(v218, v219) = (v143, v144);
											break 'b26;
										}
									}
									v220 = bic_r(v188, v83);
									v221 = any(&v220);
									if v221 {
										v224 = bsl_r(v220, add_r(v141, splat(1u32 as u32)), v141);
										(v140, v141, v142, v143, v144) = (v220, v224, v185, v218, v219);
										continue 'l15;
									} else {
										v147 = v218;
										break 'b22;
									}
								} else {
									v147 = v143;
									break 'b22;
								}
							} else {
								v147 = v143;
								break 'b22;
							}
						}
						v149 = eor_r(v147, R(core::array::from_fn(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v151 = lda_u32(add64(v61, splat64(344u64 as u64)), v84);
						v152 = sub_r(v151, splat(1u32 as u32));
						v153 = v64.wrapping_add(4u32);
						v154 = mul_r(splat(5u32 as u32), v80);
						v157 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(4u32 as u32))));
						v160 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v157), 1);
						v163 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(3u32 as u32))));
						v166 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v163), 1);
						v169 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(2u32 as u32))));
						v172 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v169), 1);
						v176 = add_r(v166, mul_r(splat(4u32 as u32), and_r(v149, sub_r(v172, splat(1u32 as u32)))));
						v179 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v176), 1);
						(v227, v228, v229, v230, v231, v232, v233) = (v84, v179, splat(v35 as u32), v83, splat(if v36 { u32::MAX } else { 0 }), splat(a6 as u32), splat(a6 as u32));
						'l25: loop {
							'b33: {
								v234 = any(&v227);
								if v234 {
									v243 = cne_r(v228, splat(0u32 as u32));
									v244 = and_r(v227, v243);
									v245 = any(&v244);
									if v245 {
										'b38: {
											v248 = sub_r(v228, splat(1u32 as u32));
											v250 = lda_u64(add64(v61, splat64(600u64 as u64)), v244);
											v251 = mul_r(splat(4u32 as u32), v248);
											v256 = lda_u32(add64(v61, add64(v250, cat_w(v251, R([vdupq_n_u32(0); 1])))), v244);
											v257 = bsl_r(v244, v256, v229);
											v259 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v257.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v260 = and_r(v244, v259);
											v261 = bic_r(v244, v260);
											v262 = bic_r(v261, v230);
											v263 = any(&v262);
											if v263 {
												'b39: {
													v266 = fla(cx.fp as u64 + 13312, 48);
													cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v50 as u64); 8], &v262, 48);
													v268 = fla(cx.fp as u64 + 13356, 48);
													v269 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
													v270 = ceq_r(v269, splat(4u32 as u32));
													v271 = v270;
													v272 = and_r(v262, v271);
													v273 = fla(cx.fp as u64 + 13348, 48);
													v274 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
													v277 = bsl_r(v262, and_r(v270, ceq_r(v274, splat(1u32 as u32))), v231);
													v278 = v277;
													v279 = and_r(v262, v278);
													v280 = any(&v279);
													if v280 {
														v290 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v279, v61, v248, v152);
														v293 = bsl_r(v279, ge64s(v290, splat64(((v44 as i64)) as u64)), v277);
														v296 = v293;
														break 'b39;
													} else {
														v296 = v277;
														break 'b39;
													}
												}
												v297 = v296;
												v298 = and_r(v262, v297);
												v299 = orr_r(v260, v298);
												v300 = bic_r(v262, v299);
												v301 = bic_r(v300, v230);
												v302 = any(&v301);
												if v302 {
													v304 = iddb9c9eaf42bc22f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v301, splat64(a0 as u64), a1, v61, v248);
													v306 = ceq_r(v304, R([vdupq_n_u32(0); 1]));
													v307 = and_r(v301, v306);
													v308 = orr_r(v299, v307);
													v309 = bic_r(v301, v308);
													v310 = bic_r(v309, v230);
													v311 = any(&v310);
													if v311 {
														v315 = i9326912c928026ec(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v310, splat64(a0 as u64), a1, orr_r(v248, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), splat64(a4 as u64), a5, v232);
														v316 = bsl_r(v310, v315, v232);
														if a3 {
															v319 = bsl_r(v310, v315, v233);
															v320 = orr_r(v230, v310);
															(v283, v284, v285, v286) = (v320, v277, v316, v319);
															break 'b38;
														} else {
															(v283, v284, v285, v286) = (v230, v277, v316, v233);
															break 'b38;
														}
													} else {
														(v283, v284, v285, v286) = (v230, v277, v232, v233);
														break 'b38;
													}
												} else {
													(v283, v284, v285, v286) = (v230, v277, v232, v233);
													break 'b38;
												}
											} else {
												(v283, v284, v285, v286) = (v230, v231, v232, v233);
												break 'b38;
											}
										}
										v287 = bic_r(v244, v283);
										v288 = any(&v287);
										if v288 {
											v323 = add_r(v160, v251);
											v326 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v287, v323), 1);
											v327 = bsl_r(v287, v326, v228);
											(v227, v228, v229, v230, v231, v232, v233) = (v287, v327, v257, v283, v284, v285, v286);
											continue 'l25;
										} else {
											(v236, v237, v238) = (v283, v285, v286);
											break 'b33;
										}
									} else {
										(v236, v237, v238) = (v230, v232, v233);
										break 'b33;
									}
								} else {
									(v236, v237, v238) = (v230, v232, v233);
									break 'b33;
								}
							}
							v239 = bic_r(v84, v236);
							v240 = bsl_r(v239, v237, v238);
							v69 = v240;
							break 'b3;
						}
					}
				} else {
					v69 = splat(a6 as u32);
					break 'b3;
				}
			}
		}
	}
	return v69;
}

/// `consolidate_encsum`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i890ea406d26230f4(cx: Cx) {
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
	i2375fa5b37a093b5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_held_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i894d82627fad6519(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: i64;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v92: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	'b5: {
		v2 = k;
		v18 = 0i64;
		v19 = add_r(a8, splat(8u32 as u32));
		v22 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v19), 1);
		v24 = ceq_r(a9, splat(4294967295u32 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = fla(cx.fp as u64 + 9472, 352);
				v30 = fla(cx.fp as u64 + 20736, 352);
				i09b12fcc914a4d7b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v26, a0, a9);
				v32 = fla(cx.fp as u64 + 50688, 352);
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 50688), &v26, 352);
				cpyb((cx.fp as u64 + 9472), (cx.fp as u64 + 20736), &v26, 352);
				v35 = fla(cx.fp as u64 + 9772, 352);
				v37 = clt_r(v22, splat(2u32 as u32));
				v38 = bic_r(v26, v37);
				{ let i = words1(iota(0)); stj_u32(v26, bsl_r(v38, splat(2u32 as u32), v22), |j| (((cx.fp as u64 + 9772)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v41 = fla(cx.fp as u64 + 9752, 352);
				{ let i = words1(iota(0)); stj_u64(v26, splat64(16u64 as u64), |j| (((cx.fp as u64 + 9752)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v44 = cgt_r(v22, splat(0u32 as u32));
				v45 = and_r(v26, v44);
				v46 = any(&v45);
				if v46 {
					v51 = fla(cx.fp as u64 + 9736, 352);
					v52 = if656c08924722c63(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v45, a0, a1, a2, a3, a4, a5, a6, a7, a8, 0u32);
					{ let i = words1(iota(0)); stj_u64(v45, v52, |j| (((cx.fp as u64 + 9736)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v57 = cgt_r(v22, splat(1u32 as u32));
				v58 = and_r(v26, v57);
				v59 = any(&v58);
				if v59 {
					v61 = fla(cx.fp as u64 + 9744, 352);
					v62 = if656c08924722c63(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v58, a0, a1, a2, a3, a4, a5, a6, a7, a8, 1u32);
					{ let i = words1(iota(0)); stj_u64(v58, v62, |j| (((cx.fp as u64 + 9744)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v66 = ica8681224a3ae36d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v26, v29);
			(v68, v69, v70, v71, v72) = (v26, v66, splat64(v18 as u64), v25, splat(4294967295u32 as u32));
			'l10: loop {
				'b15: {
					v73 = any(&v68);
					if v73 {
						v81 = cne_r(v69, splat(4294967295u32 as u32));
						v82 = and_r(v68, v81);
						v83 = any(&v82);
						if v83 {
							(v88, v89, v90, v91) = (v82, splat(2u32 as u32), splat(if true { u32::MAX } else { 0 }), v70);
							'l16: loop {
								'b21: {
									v92 = any(&v88);
									if v92 {
										v106 = and_r(clt_r(v89, v22), v90);
										v107 = and_r(v88, v106);
										v108 = any(&v107);
										if v108 {
											v111 = i9b3819060d836aab(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v107, a0, a9, v69);
											v112 = fla(cx.fp as u64 + 39680, 80);
											ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v107, a0, v111);
											v114 = fla(cx.fp as u64 + 51712, 80);
											cpyb((cx.fp as u64 + 39680), (cx.fp as u64 + 51712), &v107, 80);
											v116 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v107, v112, v69, v89);
											v117 = bsl_w(v107, v116, v91);
											v118 = (words1(v89)[first(&v107)] as u32);
											v119 = i761cb00c3ce58270(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v107, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a7, a8, v118);
											v121 = bsl_r(v107, eq64(v117, v119), v90);
											v122 = bic_r(v107, v71);
											v123 = any(&v122);
											if v123 {
												v127 = bsl_r(v122, add_r(v89, splat(1u32 as u32)), v89);
												(v88, v89, v90, v91) = (v122, v127, v121, v117);
												continue 'l16;
											} else {
												(v94, v95) = (v121, v117);
												break 'b21;
											}
										} else {
											(v94, v95) = (v90, v91);
											break 'b21;
										}
									} else {
										(v94, v95) = (v90, v91);
										break 'b21;
									}
								}
								v96 = bic_r(v82, v71);
								v97 = v94;
								v98 = and_r(v96, v97);
								v99 = bsl_r(v98, v69, v72);
								v100 = orr_r(v71, v98);
								v101 = bic_r(v82, v100);
								v102 = any(&v101);
								if v102 {
									v130 = ica8681224a3ae36d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v101, v29);
									v131 = bsl_r(v101, v130, v69);
									(v68, v69, v70, v71, v72) = (v101, v131, v95, v100, v99);
									continue 'l10;
								} else {
									(v75, v76) = (v100, v99);
									break 'b15;
								}
							}
						} else {
							(v75, v76) = (v71, v72);
							break 'b15;
						}
					} else {
						(v75, v76) = (v71, v72);
						break 'b15;
					}
				}
				v77 = bic_r(v26, v75);
				v78 = bsl_r(v77, splat(4294967295u32 as u32), v76);
				v49 = v78;
				break 'b5;
			}
		} else {
			v49 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v49;
}

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i896d48fffbb4c817(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: R<2>;
	let mut v133: u64;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: R<1>;
	let mut v151: R<1>;
	v7 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 40960);
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v7, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v7, v99);
		v101 = bic_r(v7, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla(cx.fp as u64 + 19968, 48);
				v115 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v54, v115);
				v118 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v120 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v121 = fla(cx.fp as u64 + 21504, 48);
				v123 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v124 = bic_r(v101, v123);
				v125 = any(&v124);
				if v125 {
					i64cd8e412ca97cf5(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v68, splat64(v116 as u64), splat64(0u64 as u64), 2u32, v118, v120);
					v129 = fla(cx.fp as u64 + 27136, 48);
					cpyb((cx.fp as u64 + 21504), (cx.fp as u64 + 27136), &v101, 48);
					break 'b13;
				} else {
					ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v68, v116, 0u64, 2u32, v118, v120);
					v133 = (cx.fp as u64 + 27136);
					cpy(at((cx.fp as u64 + 21504), iota(0), 48), [(v133 as u64); 8], &v101, 48);
					break 'b13;
				}
			}
			cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 21504), &v101, 48);
			v137 = if611ac99791f9739(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v113, v82);
			v139 = ceq_r(v137, R([vdupq_n_u32(0); 1]));
			v140 = and_r(v101, v139);
			v141 = orr_r(v100, v140);
			v142 = bic_r(v101, v141);
			v143 = any(&v142);
			if v143 {
				v146 = (((v68.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v147 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v142, v54, v146);
				v149 = { let b = bits(&v142); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v147.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v151 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v149));
				{ let i = words1(v151); stj_u32(v142, v82, |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8996ecfb952b6129(cx: Cx) {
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
	i1b93cfdb05974f4e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a39ffb34f6c9563(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v54: u32;
	let mut v47: u8;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: R<1>;
	let mut v57: u32;
	let mut v61: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v64: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v82: u64;
	let mut v85: u64;
	let mut v77: u32;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v99: u32;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41, v42, v43, v44) = (v4, v30, v11, v11, v11, v12, 0u64);
					'l11: loop {
						'b15: {
							v47 = (((base_on(&v38, (a0.wrapping_add(((v39 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v48 = (v47 as u32);
							v49 = v48.wrapping_sub(48u32);
							if ((v49 < 10u32)) {
								v61 = if any(&v38) { v49 } else { v40 };
								(v67, v68) = (v61, v41);
								break 'b15;
							} else {
								'b20: {
									v64 = ((v48 | 32u32)).wrapping_sub(97u32);
									if ((v64 < 6u32)) {
										v72 = if any(&v38) { v64.wrapping_add(10u32) } else { v41 };
										v76 = v72;
										break 'b20;
									} else {
										v74 = if any(&v38) { 16u32 } else { v41 };
										v76 = v74;
										break 'b20;
									}
								}
								v77 = if any(&v38) { v76 } else { v40 };
								(v67, v68) = (v77, v76);
								break 'b15;
							}
						}
						'b21: {
							if ((v67 == 16u32)) {
								v79 = if any(&v38) { 4294967295u32 } else { v42 };
								v80 = orr_r(v43, v38);
								(v88, v89, v90) = (v80, v79, v44);
								break 'b21;
							} else {
								v82 = v44.wrapping_mul(16u64);
								v85 = if any(&v38) { v82.wrapping_add(((v67 as u64))) } else { v44 };
								if ((v85 > 4294967295u64)) {
									v94 = if any(&v38) { 4294967295u32 } else { v42 };
									v95 = orr_r(v43, v38);
									(v88, v89, v90) = (v95, v94, v85);
									break 'b21;
								} else {
									(v88, v89, v90) = (v43, v42, v85);
									break 'b21;
								}
							}
						}
						v91 = bic_r(v38, v88);
						v92 = any(&v91);
						if v92 {
							v99 = if any(&v91) { v39.wrapping_add(1u32) } else { v39 };
							if v92 {
								if ((v99 < a2)) {
									(v38, v39, v40, v41, v42, v43, v44) = (v91, v99, v67, v68, v89, v88, v90);
									continue 'l11;
								} else {
									(v52, v53, v54) = (v88, v90, v89);
									break 'b12;
								}
							} else {
								(v52, v53, v54) = (v88, v90, v89);
								break 'b12;
							}
						} else {
							(v52, v53, v54) = (v88, v90, v89);
							break 'b12;
						}
					}
				} else {
					(v52, v53, v54) = (v12, 0u64, v11);
					break 'b12;
				}
			}
			v55 = bic_r(v4, v52);
			v57 = if any(&v55) { ((v53 as u32)) } else { v54 };
			v36 = v57;
			break 'b8;
		}
	}
	return v36;
}

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a3d564f04ff6f5a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = if2cc4109614a0839(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `merge_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a47d97ce92271e2(cx: Cx) {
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
	if7c87809365a78bd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a634453ac9d7830(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v0 = k;
		v10 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 4294967295u32);
		if v18 {
			v21 = (v17.checked_div(8u32).unwrap_or(0) == v10);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v26 = v17.checked_rem(8u32).unwrap_or(0);
			v29 = v26;
			break 'b6;
		} else {
			v29 = 4294967295u32;
			break 'b6;
		}
	}
	return v29;
}

/// `ukl_stc_u32`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a963b020ee9eeec(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v28: R<2>;
	let mut v33: bool;
	v2 = k;
	v8 = (l64(a0)[first(&v2)] as u64);
	v10 = eq64(a0, splat64(v8 as u64));
	v11 = bic_r(v2, v10);
	v12 = any(&v11);
	if v12 {
		'b5: {
			v20 = ceq_r(and_r((lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
			v21 = and_r(v2, v20);
			v22 = bic_r(v2, v20);
			v23 = any(&v21);
			if v23 {
				v28 = add64(a0, a1);
				sta_u32(v28, v21, (lo::<1, 2>(a2)));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v33 = any(&v22);
		if v33 {
			i6f2e65309bf6afc3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0, a1, a2, 32u32);
			return ;
		} else {
			return ;
		}
	} else {
		ie0fe530915cb73a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1, a2);
		return ;
	}
}

/// `k0_atom`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ae1585335e366a8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: i64;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	'b5: {
		v0 = k;
		v13 = (l64(a0)[first(&v0)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = (l64(a1)[first(&v0)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a6)[first(&v0)] as u64);
		v24 = eq64(a6, splat64(v22 as u64));
		v25 = bic_r(v0, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = fla(cx.fp as u64 + 1792, 8);
			v30 = ie537adcb54630034(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a5, v29, a6);
			v32 = cne_r(v30, splat(4294967295u32 as u32));
			v33 = and_r(v0, v32);
			v34 = bic_r(v0, v33);
			v35 = any(&v34);
			if v35 {
				'b8: {
					v42 = lda_u64(add64(a0, splat64(168u64 as u64)), v34);
					v43 = cat_w(a2, R([vdupq_n_u32(0); 1]));
					v44 = sx64(a3);
					v45 = ((-1i64 as i32) as i64);
					v46 = ld64n((cx.fp as u64 + 1792) as u64);
					i07cbd5adc1dd9805(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v34, a1, 1u32, v42, v43, v44, v45, a4, v46);
					v48 = icd80f968e08dc288(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v34, a0, a5, 30u32);
					v50 = ceq_r(v48, splat(4294967295u32 as u32));
					v51 = bic_r(v34, v50);
					v52 = any(&v51);
					if v52 {
						v55 = ie83edea5382bfc98(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v51, a0, a1, a2, a3, v48, a6);
						v56 = bsl_r(v51, v55, splat(4294967295u32 as u32));
						v59 = v56;
						break 'b8;
					} else {
						v59 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v60 = bsl_r(v34, v59, v30);
				v39 = v60;
				break 'b5;
			} else {
				v39 = v30;
				break 'b5;
			}
		} else {
			v37 = i8333499894afcd55(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v13, v17, a2, a3, a4, a5, v22);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `same_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b41e5724a053f3e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v49: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, splat(a2 as u32));
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<1, 2>(shrv64(splat64(a1 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
					v37 = i0e0b31d932cf8b5f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a3, v36);
					v38 = i0e0b31d932cf8b5f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `wv_count_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c03bd76ea1df4c1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	'b5: {
		v1 = k;
		v23 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
		v24 = if1621e3466bd0831(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v23);
		v26 = ceq_r(v24, splat(4294967295u32 as u32));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v33 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v27);
				v34 = i95bdbb76c05aadb0(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v27, a0, v23, v24);
				v35 = fla(cx.fp as u64 + 16640, 80);
				v36 = (l64(a0)[first(&v27)] as u64);
				v38 = eq64(a0, splat64(v36 as u64));
				v39 = bic_r(v27, v38);
				v40 = any(&v39);
				if v40 {
					ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v27, a0, v34);
					v46 = fla(cx.fp as u64 + 28672, 80);
					cpyb((cx.fp as u64 + 16640), (cx.fp as u64 + 28672), &v27, 80);
					break 'b6;
				} else {
					ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v27, v36, v34);
					v50 = fla(cx.fp as u64 + 28672, 80);
					cpyb((cx.fp as u64 + 16640), (cx.fp as u64 + 28672), &v27, 80);
					break 'b6;
				}
			}
			v53 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v27, v35, v24, v33);
			v54 = bsl_w(v27, v53, splat64((0i64 as i64) as u64));
			v43 = v54;
			break 'b5;
		} else {
			v43 = splat64((0i64 as i64) as u64);
			break 'b5;
		}
	}
	return v43;
}

/// `ch_kf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c07052169919586(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v85: R<2>;
	v0 = k;
	v12 = fla(cx.fp as u64 + 7680, 208);
	cpy(at((cx.fp as u64 + 7680), iota(0), 208), l64(a0), &v0, 176);
	v14 = fla(cx.fp as u64 + 7856, 208);
	v15 = lda_u64(a1, v0);
	v17 = eq64(v15, splat64(18446744073709551615u64 as u64));
	v18 = bic_r(v0, v17);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v18, (lo::<1, 2>(v15)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7856)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 7860, 208);
	v24 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v26 = eq64(v24, splat64(18446744073709551615u64 as u64));
	v27 = bic_r(v0, v26);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v27, (lo::<1, 2>(v24)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7860)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 7864, 208);
	v33 = lda_u64(add64(a1, splat64(16u64 as u64)), v0);
	v35 = eq64(v33, splat64(18446744073709551615u64 as u64));
	v36 = bic_r(v0, v35);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v36, (lo::<1, 2>(v33)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7864)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v40 = fla(cx.fp as u64 + 7868, 208);
	v42 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
	v44 = eq64(v42, splat64(18446744073709551615u64 as u64));
	v45 = bic_r(v0, v44);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v45, (lo::<1, 2>(v42)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7868)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v49 = fla(cx.fp as u64 + 7872, 208);
	v51 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
	v53 = eq64(v51, splat64(18446744073709551615u64 as u64));
	v54 = bic_r(v0, v53);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v54, (lo::<1, 2>(v51)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7872)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 7876, 208);
	v60 = lda_u64(add64(a1, splat64(40u64 as u64)), v0);
	v62 = eq64(v60, splat64(18446744073709551615u64 as u64));
	v63 = bic_r(v0, v62);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v63, (lo::<1, 2>(v60)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7876)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v67 = fla(cx.fp as u64 + 7880, 208);
	v69 = lda_u64(add64(a1, splat64(48u64 as u64)), v0);
	v71 = eq64(v69, splat64(18446744073709551615u64 as u64));
	v72 = bic_r(v0, v71);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v72, (lo::<1, 2>(v69)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7880)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v76 = fla(cx.fp as u64 + 7884, 208);
	v78 = lda_u64(add64(a1, splat64(56u64 as u64)), v0);
	v80 = eq64(v78, splat64(18446744073709551615u64 as u64));
	v81 = bic_r(v0, v80);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v81, (lo::<1, 2>(v78)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7884)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v85 = fla(cx.fp as u64 + 14336, 208);
	cpyb((cx.fp as u64 + 14336), (cx.fp as u64 + 7680), &v0, 208);
	return ;
}

