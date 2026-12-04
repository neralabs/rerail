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
pub(super) unsafe fn i720fabbb9d79ed54(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: i64;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: i64;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v169: bool;
	let mut v159: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v171: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v199: bool;
	let mut v353: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v292: u64;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: u64;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v366: R<1>;
	let mut v373: R<1>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v382: R<1>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v389: R<1>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v396: R<1>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<2>;
	let mut v403: R<1>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v410: R<1>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v305: R<2>;
	let mut v309: u64;
	let mut v346: R<1>;
	let mut v438: R<1>;
	let mut v313: R<2>;
	let mut v314: u64;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v322: R<2>;
	let mut v326: u64;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v342: R<1>;
	v6 = k;
	v10 = 0u32;
	v19 = 0i64;
	v33 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v35 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v37 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v38 = a0.wrapping_add(240u64);
	v39 = (((v38 as u64)) as *const u64).read_unaligned();
	v40 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(splat(v33 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v41 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(splat(v33 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v42 = i2b91e206a284762c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v38, v35, v40);
	v44 = ceq_r(v42, splat(0u32 as u32));
	v45 = and_r(v6, v44);
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		'b5: {
			v49 = fla(cx.fp as u64 + 12288, 32);
			if ((v37 == 2u32)) {
				v54 = R(core::array::from_fn(|r| vshlq_u32(mul_r(v41, splat(128u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v57 = v54;
				break 'b5;
			} else {
				v57 = splat(0u32 as u32);
				break 'b5;
			}
		}
		'b8: {
			v58 = fla(cx.fp as u64 + 13312, 32);
			i699a9ef568c62170(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, v38, v40, 0u32, v57);
			v60 = fla(cx.fp as u64 + 41984, 32);
			cpy(at((cx.fp as u64 + 13312), iota(0), 32), at((cx.fp as u64 + 41984), iota(0), 32), &v46, 32);
			cpy(at((cx.fp as u64 + 12288), iota(0), 32), at((cx.fp as u64 + 13312), iota(0), 32), &v46, 32);
			v63 = mul_r(v41, splat(128u32 as u32));
			v64 = fla(cx.fp as u64 + 12304, 32);
			v65 = ld_u32(((cx.fp as u64 + 12304)) as *const u8, iota(0), 32);
			v66 = sub_r(v63, v65);
			v67 = fla(cx.fp as u64 + 12308, 32);
			v68 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v69 = add_r(v66, splat(128u32 as u32));
			v71 = clt_r(v68, v69);
			v72 = bic_r(v46, v71);
			v73 = bsl_r(v72, v69, v68);
			v74 = ceq_r(v42, splat(6u32 as u32));
			v75 = i21125b9b528a70dc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, splat(0u32 as u32));
			v76 = iae85ae575f2c5393(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, splat(0u32 as u32), v74);
			v77 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v79 = i21125b9b528a70dc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, sub_r(v77, splat(1u32 as u32)));
			v80 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v82 = iae85ae575f2c5393(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, sub_r(v80, splat(1u32 as u32)), v74);
			v83 = cgt_r(v66, splat(0u32 as u32));
			v84 = v83;
			v85 = and_r(v46, v84);
			v86 = bic_r(v46, v84);
			v87 = any(&v85);
			if v87 {
				v90 = i21125b9b528a70dc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v85, splat64(a0 as u64), v49, sub_r(v66, splat(1u32 as u32)));
				v93 = v90;
				break 'b8;
			} else {
				v93 = splat64(v19 as u64);
				break 'b8;
			}
		}
		'b11: {
			v94 = bsl_w(v86, splat64((0i64 as i64) as u64), v93);
			if v87 {
				v97 = iae85ae575f2c5393(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v85, splat64(a0 as u64), v49, sub_r(v66, splat(1u32 as u32)), v74);
				v100 = v97;
				break 'b11;
			} else {
				v100 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v101 = bsl_w(v86, splat64((0i64 as i64) as u64), v100);
		(v103, v104) = (v46, splat(0u32 as u32));
		'l12: loop {
			'b17: {
				v105 = any(&v103);
				if v105 {
					v108 = clt_r(v104, v42);
					v109 = and_r(v103, v108);
					v110 = any(&v109);
					if v110 {
						v113 = fla(cx.fp as u64 + 15104, 48);
						v114 = cat_w(v104, R([vdupq_n_u32(0); 1]));
						v115 = mul64(v114, splat64(8u64 as u64));
						v116 = add64(v113, v115);
						v117 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v75, v76);
						sta_u64(v116, v109, v117);
						v119 = fla(cx.fp as u64 + 16640, 48);
						v120 = add64(v119, v115);
						v121 = lda_u64(v116, v109);
						v122 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v79, v82);
						v123 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
						v124 = ic081386701267437(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v121, v122, v123);
						sta_u64(v120, v109, v124);
						v126 = fla(cx.fp as u64 + 18176, 48);
						sta_u64(add64(v126, v115), v109, splat64((9223372036854775807i64 as i64) as u64));
						v129 = fla(cx.fp as u64 + 19712, 48);
						v130 = add64(v129, v115);
						v131 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v130, v109, splat64(v131 as u64));
						v133 = fla(cx.fp as u64 + 21248, 48);
						v134 = add64(v133, v115);
						v135 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v94, v101);
						sta_u64(v134, v109, v135);
						v137 = fla(cx.fp as u64 + 22784, 48);
						v138 = add64(v137, v115);
						sta_u64(v138, v109, splat64(((!0u64)) as u64));
						v141 = fla(cx.fp as u64 + 25856, 48);
						sta_u64(add64(v141, v115), v109, splat64((9223372036854775807i64 as i64) as u64));
						v144 = fla(cx.fp as u64 + 24320, 48);
						sta_u64(add64(v144, v115), v109, splat64(0u64 as u64));
						v147 = fla(cx.fp as u64 + 27392, 48);
						sta_u64(add64(v147, v115), v109, splat64(v131 as u64));
						v150 = fla(cx.fp as u64 + 28928, 24);
						sta_u32(add64(v150, mul64(v114, splat64(4u64 as u64))), v109, splat(0u32 as u32));
						v154 = bic_r(v109, v45);
						v155 = any(&v154);
						if v155 {
							v159 = bsl_r(v154, add_r(v104, splat(1u32 as u32)), v104);
							(v103, v104) = (v154, v159);
							continue 'l12;
						} else {
							(v162, v163, v164, v165, v166, v167, v168) = (v46, v66, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v83, splat(v10 as u32));
							break 'b17;
						}
					} else {
						(v162, v163, v164, v165, v166, v167, v168) = (v46, v66, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v83, splat(v10 as u32));
						break 'b17;
					}
				} else {
					(v162, v163, v164, v165, v166, v167, v168) = (v46, v66, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v83, splat(v10 as u32));
					break 'b17;
				}
			}
			'l17: loop {
				'b24: {
					v169 = any(&v162);
					if v169 {
						v174 = clt_r(v163, v73);
						v175 = and_r(v162, v174);
						v176 = any(&v175);
						if v176 {
							v179 = i21125b9b528a70dc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, splat64(a0 as u64), v49, v163);
							v180 = iae85ae575f2c5393(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, splat64(a0 as u64), v49, v163, v74);
							v181 = v179;
							v184 = sub64(v181, v180);
							v185 = eor_r(v179, v180);
							v191 = bsl_r(v175, orr_r(v164, and_r(v74, lt64s(and_r(v185, eor_r(v179, v184)), splat64((0i64 as i64) as u64)))), v164);
							(v194, v195, v196, v197, v198) = (v175, splat(0u32 as u32), v165, v166, v168);
							'l25: loop {
								'b33: {
									v199 = any(&v194);
									if v199 {
										v209 = clt_r(v195, v42);
										v210 = and_r(v194, v209);
										v211 = any(&v210);
										if v211 {
											'b42: {
												v214 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v195, v179, v180);
												v215 = fla(cx.fp as u64 + 18176, 48);
												v216 = cat_w(v195, R([vdupq_n_u32(0); 1]));
												v217 = mul64(v216, splat64(8u64 as u64));
												v218 = add64(v215, v217);
												v219 = lda_u64(v218, v210);
												v221 = lt64s(v214, v219);
												v222 = and_r(v210, v221);
												v223 = bic_r(v210, v221);
												v224 = bsl_w(v222, v214, v196);
												v225 = lda_u64(v218, v223);
												v226 = bsl_w(v223, v225, v224);
												sta_u64(v218, v210, v226);
												v228 = fla(cx.fp as u64 + 19712, 48);
												v229 = add64(v228, v217);
												v230 = lda_u64(v229, v210);
												v232 = lt64s(v230, v214);
												v233 = and_r(v210, v232);
												v234 = bic_r(v210, v232);
												v235 = bsl_w(v233, v214, v197);
												v236 = lda_u64(v229, v234);
												v237 = bsl_w(v234, v236, v235);
												sta_u64(v229, v210, v237);
												v239 = fla(cx.fp as u64 + 28928, 24);
												v241 = add64(v239, mul64(v216, splat64(4u64 as u64)));
												v242 = ceq_r(v167, R([vdupq_n_u32(0); 1]));
												v243 = v242;
												v244 = bic_r(v210, v243);
												v245 = fla(cx.fp as u64 + 21248, 48);
												v246 = add64(v245, v217);
												v247 = lda_u64(v246, v244);
												v250 = orr_r(v242, ne64(v214, v247));
												v251 = and_r(v210, v250);
												v252 = bic_r(v210, v250);
												v254 = bsl_r(v252, splat(0u32 as u32), bsl_r(v251, splat(1u32 as u32), v198));
												v255 = lda_u32(v241, v210);
												sta_u32(v241, v210, add_r(v255, v254));
												sta_u64(v246, v210, v214);
												v259 = fla(cx.fp as u64 + 33280, 16);
												v260 = fla(cx.fp as u64 + 15104, 48);
												v262 = lda_u64(add64(v260, v217), v210);
												v263 = fla(cx.fp as u64 + 16640, 48);
												v265 = lda_u64(add64(v263, v217), v210);
												v266 = fla(cx.fp as u64 + 33792, 16);
												if9ddc1b400822626(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v214, v262, v163, v265);
												v268 = fla(cx.fp as u64 + 41472, 16);
												cpy(at((cx.fp as u64 + 33792), iota(0), 16), at((cx.fp as u64 + 41472), iota(0), 16), &v210, 16);
												cpy(at((cx.fp as u64 + 33280), iota(0), 16), at((cx.fp as u64 + 33792), iota(0), 16), &v210, 16);
												v271 = fla(cx.fp as u64 + 34304, 16);
												v272 = fla(cx.fp as u64 + 22784, 48);
												v273 = add64(v272, v217);
												v274 = lda_u64(v273, v210);
												{ let i = words1(iota(0)); stj_u64(v210, v274, |j| (((cx.fp as u64 + 34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v276 = fla(cx.fp as u64 + 34312, 16);
												v277 = fla(cx.fp as u64 + 25856, 48);
												v278 = add64(v277, v217);
												v279 = lda_u64(v278, v210);
												{ let i = words1(iota(0)); stj_u64(v210, v279, |j| (((cx.fp as u64 + 34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v281 = fla(cx.fp as u64 + 34816, 16);
												v282 = fla(cx.fp as u64 + 24320, 48);
												v283 = add64(v282, v217);
												v284 = lda_u64(v283, v210);
												{ let i = words1(iota(0)); stj_u64(v210, v284, |j| (((cx.fp as u64 + 34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v286 = fla(cx.fp as u64 + 34824, 16);
												v287 = fla(cx.fp as u64 + 27392, 48);
												v288 = add64(v287, v217);
												v289 = lda_u64(v288, v210);
												{ let i = words1(iota(0)); stj_u64(v210, v289, |j| (((cx.fp as u64 + 34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v291 = fla(cx.fp as u64 + 35328, 16);
												v292 = (l64(v271)[first(&v210)] as u64);
												v294 = eq64(v271, splat64(v292 as u64));
												v295 = bic_r(v210, v294);
												v296 = (l64(v259)[first(&v210)] as u64);
												v298 = eq64(v259, splat64(v296 as u64));
												v299 = bic_r(v210, v298);
												v300 = orr_r(v295, v299);
												v301 = any(&v300);
												if v301 {
													ibf2c3c1a4b20636b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v271, v259);
													v305 = fla(cx.fp as u64 + 38400, 16);
													cpy(at((cx.fp as u64 + 35328), iota(0), 16), at((cx.fp as u64 + 38400), iota(0), 16), &v210, 16);
													break 'b42;
												} else {
													i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v292, v296);
													v309 = (cx.fp as u64 + 38400);
													cpy(at((cx.fp as u64 + 35328), iota(0), 16), [(v309 as u64); 8], &v210, 16);
													break 'b42;
												}
											}
											'b45: {
												cpy(at((cx.fp as u64 + 34304), iota(0), 16), at((cx.fp as u64 + 35328), iota(0), 16), &v210, 16);
												v313 = fla(cx.fp as u64 + 35840, 16);
												v314 = (l64(v281)[first(&v210)] as u64);
												v316 = eq64(v281, splat64(v314 as u64));
												v317 = bic_r(v210, v316);
												v318 = orr_r(v317, v299);
												v319 = any(&v318);
												if v319 {
													i9e73e10269ec79ab(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v281, v259);
													v322 = fla(cx.fp as u64 + 38400, 16);
													cpy(at((cx.fp as u64 + 35840), iota(0), 16), at((cx.fp as u64 + 38400), iota(0), 16), &v210, 16);
													break 'b45;
												} else {
													i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v314, v296);
													v326 = (cx.fp as u64 + 38400);
													cpy(at((cx.fp as u64 + 35840), iota(0), 16), [(v326 as u64); 8], &v210, 16);
													break 'b45;
												}
											}
											cpy(at((cx.fp as u64 + 34816), iota(0), 16), at((cx.fp as u64 + 35840), iota(0), 16), &v210, 16);
											v330 = ld_u64(((cx.fp as u64 + 34304)) as *const u8, iota(0), 16);
											sta_u64(v273, v210, v330);
											v332 = ld_u64(((cx.fp as u64 + 34312)) as *const u8, iota(0), 16);
											sta_u64(v278, v210, v332);
											v334 = ld_u64(((cx.fp as u64 + 34816)) as *const u8, iota(0), 16);
											sta_u64(v283, v210, v334);
											v336 = ld_u64(((cx.fp as u64 + 34824)) as *const u8, iota(0), 16);
											sta_u64(v288, v210, v336);
											v338 = bic_r(v210, v45);
											v339 = any(&v338);
											if v339 {
												v342 = bsl_r(v338, add_r(v195, splat(1u32 as u32)), v195);
												(v194, v195, v196, v197, v198) = (v338, v342, v226, v237, v254);
												continue 'l25;
											} else {
												(v201, v202, v203) = (v226, v237, v254);
												break 'b33;
											}
										} else {
											(v201, v202, v203) = (v196, v197, v198);
											break 'b33;
										}
									} else {
										(v201, v202, v203) = (v196, v197, v198);
										break 'b33;
									}
								}
								v204 = bic_r(v175, v45);
								v205 = bsl_r(v204, splat(if true { u32::MAX } else { 0 }), v167);
								v206 = any(&v204);
								if v206 {
									v346 = bsl_r(v204, add_r(v163, splat(1u32 as u32)), v163);
									(v162, v163, v164, v165, v166, v167, v168) = (v204, v346, v191, v201, v202, v205, v203);
									continue 'l17;
								} else {
									v171 = v191;
									break 'b24;
								}
							}
						} else {
							v171 = v164;
							break 'b24;
						}
					} else {
						v171 = v164;
						break 'b24;
					}
				}
				(v349, v350, v351, v352) = (v46, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32));
				'l26: loop {
					v353 = any(&v349);
					if v353 {
						v356 = clt_r(v350, v42);
						v357 = and_r(v349, v356);
						v358 = any(&v357);
						if v358 {
							v361 = fla(cx.fp as u64 + 36864, 104);
							cpy(at((cx.fp as u64 + 36864), iota(0), 104), [(v38 as u64); 8], &v357, 104);
							v363 = fla(cx.fp as u64 + 36900, 104);
							v364 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 104);
							v365 = fla(cx.fp as u64 + 36952, 104);
							v366 = ld_u32(((cx.fp as u64 + 36952)) as *const u8, iota(0), 104);
							v373 = bsl_r(v357, add_r(v364, mul_r(add_r(mul_r(add_r(mul_r(v40, v366), v41), splat(6u32 as u32)), v350), splat(64u32 as u32))), v351);
							v375 = add64(splat64(v39 as u64), cat_w(v373, R([vdupq_n_u32(0); 1])));
							v376 = fla(cx.fp as u64 + 18176, 48);
							v377 = cat_w(v350, R([vdupq_n_u32(0); 1]));
							v378 = mul64(v377, splat64(8u64 as u64));
							v380 = lda_u64(add64(v376, v378), v357);
							{ let i = words1(v373); stj_u64(v357, v380, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v382 = add_r(v373, splat(8u32 as u32));
							v384 = add64(splat64(v39 as u64), cat_w(v382, R([vdupq_n_u32(0); 1])));
							v385 = fla(cx.fp as u64 + 19712, 48);
							v387 = lda_u64(add64(v385, v378), v357);
							{ let i = words1(v382); stj_u64(v357, v387, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v389 = add_r(v373, splat(16u32 as u32));
							v391 = add64(splat64(v39 as u64), cat_w(v389, R([vdupq_n_u32(0); 1])));
							v392 = fla(cx.fp as u64 + 22784, 48);
							v394 = lda_u64(add64(v392, v378), v357);
							{ let i = words1(v389); stj_u64(v357, v394, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v396 = add_r(v373, splat(24u32 as u32));
							v398 = add64(splat64(v39 as u64), cat_w(v396, R([vdupq_n_u32(0); 1])));
							v399 = fla(cx.fp as u64 + 25856, 48);
							v401 = lda_u64(add64(v399, v378), v357);
							{ let i = words1(v396); stj_u64(v357, v401, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v403 = add_r(v373, splat(32u32 as u32));
							v405 = add64(splat64(v39 as u64), cat_w(v403, R([vdupq_n_u32(0); 1])));
							v406 = fla(cx.fp as u64 + 24320, 48);
							v408 = lda_u64(add64(v406, v378), v357);
							{ let i = words1(v403); stj_u64(v357, v408, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v410 = add_r(v373, splat(40u32 as u32));
							v412 = add64(splat64(v39 as u64), cat_w(v410, R([vdupq_n_u32(0); 1])));
							v413 = fla(cx.fp as u64 + 27392, 48);
							v415 = lda_u64(add64(v413, v378), v357);
							{ let i = words1(v410); stj_u64(v357, v415, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v417 = add_r(v373, splat(56u32 as u32));
							v419 = add64(splat64(v39 as u64), cat_w(v417, R([vdupq_n_u32(0); 1])));
							v420 = fla(cx.fp as u64 + 28928, 24);
							v423 = lda_u32(add64(v420, mul64(v377, splat64(4u64 as u64))), v357);
							v426 = and_r(ceq_r(v350, splat(0u32 as u32)), v171);
							v427 = and_r(v357, v426);
							v428 = bic_r(v357, v426);
							v430 = bsl_r(v428, splat(0u32 as u32), bsl_r(v427, splat(65536u32 as u32), v352));
							{ let i = words1(v417); stj_u32(v357, orr_r(v423, v430), |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v433 = bic_r(v357, v45);
							v434 = any(&v433);
							if v434 {
								v438 = bsl_r(v433, add_r(v350, splat(1u32 as u32)), v350);
								(v349, v350, v351, v352) = (v433, v438, v373, v430);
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

/// `state_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7210e2bd56db7272(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v13 = ceq_r(a1, splat(4294967295u32 as u32));
			v14 = bic_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla(cx.fp as u64 + 5888, 80);
					v22 = (l64(a0)[first(&v14)] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v14, a0, a1);
						v30 = fla(cx.fp as u64 + 17920, 80);
						cpy(at((cx.fp as u64 + 5888), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v14, 80);
						break 'b8;
					} else {
						i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v14, v22, a1);
						v34 = fla(cx.fp as u64 + 17920, 80);
						cpy(at((cx.fp as u64 + 5888), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v14, 80);
						break 'b8;
					}
				}
				v38 = ld_u32(((cx.fp as u64 + 5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v39 = bsl_r(v14, v38, splat(0u32 as u32));
				v19 = v39;
				break 'b5;
			} else {
				v19 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v17 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7222588c03adf0e3(cx: Cx) {
	let mut v11: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v98: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: u64;
	let mut v128: u32;
	let mut v129: bool;
	let mut v143: R<1>;
	let mut v140: u32;
	let mut v141: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v144: bool;
	let mut v152: R<1>;
	let mut v148: u32;
	let mut v150: R<1>;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v176: u64;
	let mut v177: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v185: u32;
	let mut v160: u32;
	let mut v154: i32;
	let mut v156: R<1>;
	let mut v190: u32;
	let mut v194: bool;
	let mut v200: u32;
	let mut v201: u32;
	let mut v211: u32;
	let mut v206: u32;
	let mut v207: u32;
	let mut v208: u32;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v218: u32;
	let mut v225: u32;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: u32;
	let mut v258: R<2>;
	let mut v263: R<1>;
	let mut v264: u32;
	let mut v265: R<1>;
	let mut v261: R<2>;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v305: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: u32;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: u32;
	let mut v281: R<1>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v288: u32;
	let mut v290: R<2>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: bool;
	let mut v328: R<2>;
	let mut v329: R<1>;
	let mut v430: R<1>;
	let mut v431: u32;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v440: R<1>;
	let mut v444: R<1>;
	let mut v445: u32;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v454: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: u32;
	let mut v467: u32;
	let mut v468: u32;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v354: R<1>;
	let mut v355: u32;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v367: u32;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v411: u32;
	let mut v386: R<2>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v395: R<2>;
	let mut v399: u32;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v402: u32;
	let mut v403: u32;
	let mut v406: u64;
	let mut v407: u32;
	let mut v409: u32;
	let mut v422: u32;
	'b5: {
		v11 = R([vdupq_n_u32(u32::MAX); 1]);
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v44 = (cx.tg as u64 + 0);
		v45 = 0u32;
		v55 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v39 != 0)) {
			v61 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v65 = (((v39.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v61 >= v65)) {
				return;
			} else {
				v70 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v75 = (((v39.wrapping_add((((v40.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v70 >= v75)) {
					return;
				} else {
					v79 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v84 = (((v39.wrapping_add((((v40.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v79 >= v84)) {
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
	v89 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v90 = iota(cx.lid0);
	v91 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v92 = (cx.fp as u64 + 16896);
	v93 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v12, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38);
	v95 = (cx.fp as u64 + 60416);
	{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v93 as u64) as *mut u8, 176); }
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v92 as u64) as *mut u8, 176); }
	v98 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v17, v15, v89);
	if ((v98 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v102 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v17, v15, v98);
			v106 = v13.wrapping_add((((v98.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v109 = v14.wrapping_add(((v98.wrapping_mul(v57) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = v16.wrapping_add(v115);
			v117 = v17.wrapping_add(v115);
			v118 = v89.wrapping_sub(v102);
			v120 = ceq_r(v90, splat(0u32 as u32));
			v121 = any(&v120);
			if v121 {
				'b17: {
					v123 = v44.wrapping_add(0u64);
					v128 = (((v116.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v129 = (v118 >= v128);
					if v129 {
						v143 = splat(if v129 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v140 = (((v117.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v141 = (v140 != 0u32);
							if v141 {
								v152 = splat(if v141 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v148 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v150 = bsl_r(v120, splat(if ((v148 != 0u32)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
								v152 = v150;
								break 'b24;
							}
						}
						v154 = (words1(and_r(v152, splat(1)))[first(&v120)] as i32);
						v156 = bsl_r(v120, splat(if ((v154 != 0)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v143 = v156;
						break 'b17;
					}
				}
				'b27: {
					v144 = (words1(v143)[first(&v120)] != 0);
					if v144 {
						v160 = 1u32;
						break 'b27;
					} else {
						v160 = 0u32;
						break 'b27;
					}
				}
				(((v123 as u64)) as *mut u32).write_unaligned(v160);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v134 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v135 = (v134 != 0u32);
		if v135 {
			return;
		} else {
			'b28: {
				v165 = (((v106.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v166 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v92, v165);
				v167 = (cx.fp as u64 + 43520);
				{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v167 as u64) as *mut u8, 176); }
				v169 = (((v109 as u64)) as *const u64).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v11, v167, ((v169 as u32)));
				v173 = (((v106.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v174 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v92, v173);
				v176 = (((v171.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v177 = (v176 as u32);
				v181 = v166.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v177)) as u64)));
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v185 = 400u32.wrapping_add(4u32.wrapping_mul(v177.wrapping_add(1u32)));
				if ((v182 > 0u32)) {
					v190 = v182;
					break 'b28;
				} else {
					v190 = 1u32;
					break 'b28;
				}
			}
			v194 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v117, 2u32, ((v185.wrapping_add(40u32.wrapping_mul(v190)) as u64)));
			if ((!v194)) {
				return;
			} else {
				'b34: {
					if ((0u32 < v118)) {
						(v200, v201) = (0u32, 0u32);
						'l33: loop {
							v206 = (((v166.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v200)) as u64))) as u64)) as *const u32).read_unaligned();
							v207 = v201.wrapping_add(v206);
							v208 = v200.wrapping_add(1u32);
							if ((v208 < v118)) {
								(v200, v201) = (v208, v207);
								continue 'l33;
							} else {
								v211 = v207;
								break 'b34;
							}
						}
					} else {
						v211 = 0u32;
						break 'b34;
					}
				}
				v212 = fla(cx.fp as u64 + 30720, 168);
				v213 = fla(cx.fp as u64 + 36096, 168);
				ib0a1e1aa1f768694(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v92, v171, v174, v118);
				v215 = fla(cx.fp as u64 + 55296, 168);
				cpy(at((cx.fp as u64 + 36096), iota(0), 168), at((cx.fp as u64 + 55296), iota(0), 168), &v11, 168);
				cpy(at((cx.fp as u64 + 30720), iota(0), 168), at((cx.fp as u64 + 36096), iota(0), 168), &v11, 168);
				v218 = idda1526ffeb8d6a0(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v11, v92, v171, v118);
				if ((0u32 < v218)) {
					(v225, v226, v227, v228, v229, v230, v231, v232, v233, v234, v235) = (0u32, splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), v211, splat(v45 as u32), splat(v45 as u32));
					'l39: loop {
						'b42: {
							v236 = add_r(splat(v225 as u32), v90);
							v237 = clt_r(v236, splat(v218 as u32));
							v238 = v237;
							v239 = any(&v238);
							if v239 {
								v243 = ifdbd17aef6d7329f(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v238, v212, v236);
								v244 = bsl_r(v238, v243, v237);
								v247 = v244;
								break 'b42;
							} else {
								v247 = v237;
								break 'b42;
							}
						}
						'b51: {
							v248 = fla(cx.fp as u64 + 42496, 8);
							v249 = v247;
							v250 = bic_r(v11, v249);
							v252 = bsl_r(v250, splat(0u32 as u32), bsl_r(v249, splat(1u32 as u32), v226));
							v253 = and_r(v90, splat(7));
							v254 = R(core::array::from_fn(|r| vshlq_u32(v90.0[r], vdupq_n_s32(-3))));
							v255 = v91.checked_div(8u32).unwrap_or(0);
							if ((v255 <= 1u32)) {
								v258 = fla(cx.fp as u64 + 45568, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
								(v263, v264, v265) = (v252, 1u32, v227);
								'l45: loop {
									v266 = { let v = words1(v263); let l = words1(splat(v264 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v267 = iota(cx.lid0 % 32);
									v269 = cge_r(v267, splat(v264 as u32));
									v270 = bic_r(v11, v269);
									v272 = bsl_r(v270, v263, bsl_r(v269, v266, v265));
									v274 = cge_r(v253, splat(v264 as u32));
									v276 = bsl_r(v274, add_r(v263, v272), v263);
									v277 = v264.wrapping_shl(1u32 as u32);
									if ((v277 < 8u32)) {
										(v263, v264, v265) = (v276, v277, v272);
										continue 'l45;
									} else {
										v281 = { let v = words1(v276); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v281; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
										v283 = fla(cx.fp as u64 + 45312, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v276, v252), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v286 = fla(cx.fp as u64 + 45316, 8);
										v287 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
										v288 = (((cx.fp as u64 + 45568).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v288 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v290 = fla(cx.fp as u64 + 46592, 8);
										cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 45312), iota(0), 8), &v11, 8);
										(v293, v294, v295, v296) = (v272, v228, v229, v230);
										break 'b51;
									}
								}
							} else {
								v261 = fla(cx.fp as u64 + 45568, 4);
								(v303, v304, v305) = (v252, 1u32, v228);
								'l46: loop {
									v306 = { let v = words1(v303); let l = words1(splat(v304 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v307 = iota(cx.lid0 % 32);
									v309 = cge_r(v307, splat(v304 as u32));
									v310 = bic_r(v11, v309);
									v312 = bsl_r(v310, v303, bsl_r(v309, v306, v305));
									v314 = cge_r(v253, splat(v304 as u32));
									v316 = bsl_r(v314, add_r(v303, v312), v303);
									v317 = v304.wrapping_shl(1u32 as u32);
									if ((v317 < 8u32)) {
										(v303, v304, v305) = (v316, v317, v312);
										continue 'l46;
									} else {
										'b56: {
											{ let v: R<1> = v316; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(8 * r), v.0[r]); } }
											v323 = ceq_r(v253, splat(7u32 as u32));
											v324 = any(&v323);
											if v324 {
												v328 = add64(splat64(v44 as u64), mul64(cat_w(v254, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v329 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
												{ let i = words1(v254); stj_u32(v323, v329, |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b70: {
											if ((v255 <= 8u32)) {
												v337 = clt_r(v253, splat(v255 as u32));
												v338 = bic_r(v11, v337);
												v342 = ld_u32(base_on(&v337, 0u64.wrapping_add((v44 as u64))), ix_on(v337, v253), 4);
												v344 = bsl_r(v338, splat(0u32 as u32), bsl_r(v337, v342, v229));
												(v354, v355, v356) = (v344, 1u32, v230);
												'l62: loop {
													v357 = { let v = words1(v354); let l = words1(splat(v355 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v359 = cge_r(v307, splat(v355 as u32));
													v360 = bic_r(v11, v359);
													v362 = bsl_r(v360, v354, bsl_r(v359, v357, v356));
													v364 = cge_r(v253, splat(v355 as u32));
													v366 = bsl_r(v364, add_r(v354, v362), v354);
													v367 = v355.wrapping_shl(1u32 as u32);
													if ((v367 < 8u32)) {
														(v354, v355, v356) = (v366, v367, v362);
														continue 'l62;
													} else {
														v371 = fla(cx.fp as u64 + 45312, 8);
														v372 = sub_r(v366, v344);
														v374 = { let v = words1(v372); let l = words1(and_r(v254, splat(7u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v375 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v374, v375), v252), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v379 = fla(cx.fp as u64 + 45316, 8);
														v380 = { let v = words1(v366); let l = words1(splat(7u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v380, |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v347, v348) = (v344, v362);
														break 'b70;
													}
												}
											} else {
												'b69: {
													if v121 {
														'b73: {
															if v121 {
																if ((0u32 < v255)) {
																	(v402, v403) = (0u32, 0u32);
																	'l74: loop {
																		v406 = v44.wrapping_add((((v402 as u64)).wrapping_mul(4u64)));
																		v407 = (((v406 as u64)) as *const u32).read_unaligned();
																		(((v406 as u64)) as *mut u32).write_unaligned(v403);
																		v409 = v403.wrapping_add(v407);
																		if v121 {
																			v422 = v402.wrapping_add(1u32);
																			if v121 {
																				if ((v422 < v255)) {
																					(v402, v403) = (v422, v409);
																					continue 'l74;
																				} else {
																					v411 = v409;
																					break 'b73;
																				}
																			} else {
																				v411 = v409;
																				break 'b73;
																			}
																		} else {
																			v411 = v409;
																			break 'b73;
																		}
																	}
																} else {
																	v411 = 0u32;
																	break 'b73;
																}
															} else {
																v411 = 0u32;
																break 'b73;
															}
														}
														(((v44.wrapping_add((((v255 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v411);
														break 'b69;
													} else {
														break 'b69;
													}
												}
												v386 = fla(cx.fp as u64 + 45312, 8);
												v390 = ld_u32((0u64.wrapping_add((v44 as u64))) as *const u8, v254, 4);
												v391 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(8 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v390, v391), v252), |j| (((cx.fp as u64 + 45312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v395 = fla(cx.fp as u64 + 45316, 8);
												v399 = (((v44.wrapping_add((((v255 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v399 as u32), |j| (((cx.fp as u64 + 45316)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v347, v348) = (v229, v230);
												break 'b70;
											}
										}
										v350 = fla(cx.fp as u64 + 45312, 8);
										v351 = fla(cx.fp as u64 + 46592, 8);
										cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 45312), iota(0), 8), &v11, 8);
										(v293, v294, v295, v296) = (v227, v312, v347, v348);
										break 'b51;
									}
								}
							}
						}
						'b57: {
							v297 = fla(cx.fp as u64 + 46592, 8);
							v298 = fla(cx.fp as u64 + 42752, 8);
							cpy(at((cx.fp as u64 + 42752), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v11, 8);
							cpy(at((cx.fp as u64 + 42496), iota(0), 8), at((cx.fp as u64 + 42752), iota(0), 8), &v11, 8);
							v301 = any(&v249);
							if v301 {
								v430 = bsl_r(v249, splat(v185 as u32), v231);
								v431 = (((v181 as u64)) as *const u32).read_unaligned();
								v432 = bsl_r(v249, splat(v431 as u32), v232);
								v434 = add_r(v430, mul_r(splat(32u32 as u32), v432));
								v435 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v440 = add_r(v434, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v233 as u32), v435)), splat(0u32 as u32))));
								{ let i = words1(v440); stj_u32(v249, splat(v118 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v444 = bsl_r(v249, splat(v185 as u32), v234);
								v445 = (((v181 as u64)) as *const u32).read_unaligned();
								v446 = bsl_r(v249, splat(v445 as u32), v235);
								v448 = add_r(v444, mul_r(splat(32u32 as u32), v446));
								v449 = ld_u32(((cx.fp as u64 + 42496)) as *const u8, iota(0), 8);
								v454 = add_r(v448, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(splat(v233 as u32), v449)), splat(1u32 as u32))));
								{ let i = words1(v454); stj_u32(v249, v236, |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v460, v461, v462, v463) = (v430, v432, v444, v446);
								break 'b57;
							} else {
								(v460, v461, v462, v463) = (v231, v232, v234, v235);
								break 'b57;
							}
						}
						v464 = fla(cx.fp as u64 + 42500, 8);
						v465 = ld_u32(((cx.fp as u64 + 42500)) as *const u8, iota(0), 8);
						v466 = (((cx.fp as u64 + 42500).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
						v467 = v233.wrapping_add(v466);
						v468 = v225.wrapping_add(v91);
						if ((v468 < v218)) {
							(v225, v226, v227, v228, v229, v230, v231, v232, v233, v234, v235) = (v468, v252, v293, v294, v295, v296, v460, v461, v467, v462, v463);
							continue 'l39;
						} else {
							return;
						}
					}
				} else {
					return;
				}
			}
		}
	}
}

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i725bf193e560bb33(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72acc777bfc2597a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72f4082a014b8dd1(cx: Cx) {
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
	ia75888c912861067(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `order_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72f8162ff15107c9(cx: Cx) {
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
	i1626988e7dc60802(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_pstarts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73133646baf12f9f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a2));
		v14 = add64(splat64(v8 as u64), cat_w(v12, R([vdupq_n_u32(0); 1])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i59547e2446cece3d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, a2);
			v22 = i59547e2446cece3d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	{ let i = words1(v12); stj_u32(v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `ch_measure`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i733c14d9eb9c951a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v4: R<1>;
	let mut v16: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v160: i64;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	v4 = k;
	v16 = 0i64;
	v25 = (l64(a0)[first(&v4)] as u64);
	v27 = eq64(a0, splat64(v25 as u64));
	v28 = bic_r(v4, v27);
	v29 = (l64(a1)[first(&v4)] as u64);
	v31 = eq64(a1, splat64(v29 as u64));
	v32 = bic_r(v4, v31);
	v33 = orr_r(v28, v32);
	v34 = any(&v33);
	if v34 {
		v37 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
		v39 = add64(a1, cat_w(v37, R([vdupq_n_u32(0); 1])));
		sta_u32(v39, v4, splat(0u32 as u32));
		v43 = add64(a1, cat_w(add_r(v37, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
		sta_u32(v43, v4, splat(0u32 as u32));
		v47 = add64(a1, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
		sta_u32(v47, v4, splat(0u32 as u32));
		v51 = add64(a1, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
		sta_u32(v51, v4, splat(0u32 as u32));
		v53 = i8c4ee0fc794641f9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
		v55 = ceq_r(v53, splat(4294967295u32 as u32));
		v56 = and_r(v4, v55);
		v57 = bic_r(v4, v56);
		v58 = any(&v57);
		if v58 {
			v62 = add64(a0, splat64(176u64 as u64));
			v63 = lda_u32(v62, v57);
			v64 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, v63, a2, splat(0u32 as u32));
			v65 = lda_u32(v62, v57);
			v66 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, v65, a2, splat(1u32 as u32));
			v67 = i3bdaf0fc32110651(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, a1, v64, v66);
			v68 = i0c96f13fccd23004(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, v64, v66, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81) = (v57, v68, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32), splat(0u32 as u32));
			'l5: loop {
				'b10: {
					v82 = any(&v71);
					if v82 {
						v91 = cne_r(v72, splat(4294967295u32 as u32));
						v92 = and_r(v71, v91);
						v93 = any(&v92);
						if v93 {
							'b15: {
								v96 = add64(a0, splat64(180u64 as u64));
								v97 = lda_u32(v96, v92);
								v98 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v92, a0, v97, v72, splat(2u32 as u32));
								v99 = bsl_w(v92, v98, v73);
								v100 = lda_u32(v96, v92);
								v101 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v92, a0, v100, v72, splat(3u32 as u32));
								v102 = bsl_w(v92, v101, v74);
								v103 = bsl_r(v92, splat(if false { u32::MAX } else { 0 }), v75);
								v104 = i29e34b9cd55f5b42(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v92, a0, v64, v66, v99, v102);
								v106 = bsl_r(v92, add_r(v76, splat(1u32 as u32)), v76);
								v108 = bsl_r(v92, add_r(v77, v104), v77);
								v109 = cgt_r(v104, splat(16u32 as u32));
								v112 = and_r(v109, ceq_r(v78, splat(0u32 as u32)));
								v113 = and_r(v92, v112);
								v114 = bsl_r(v113, splat(2u32 as u32), v78);
								v115 = lda_u32(v96, v92);
								v116 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v92, a0, v115, v72, splat(4u32 as u32));
								v118 = lda_u32(add64(a1, splat64(412u64 as u64)), v92);
								v120 = bsl_w(v92, cat_w(v118, R([vdupq_n_u32(0); 1])), v79);
								v122 = eq64(v116, v120);
								v123 = and_r(v92, v122);
								v124 = bic_r(v92, v123);
								v125 = bic_r(v124, v56);
								v126 = any(&v125);
								if v126 {
									v130 = bsl_r(v125, add_r(v80, splat(1u32 as u32)), v80);
									v131 = lda_u32(v96, v125);
									v132 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v125, a0, v131, v72, splat(5u32 as u32));
									v133 = i9a7c904f268fd79a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v125, a1, v132, v104);
									v135 = ceq_r(v133, splat(4294967295u32 as u32));
									v136 = and_r(v125, v135);
									v137 = bic_r(v125, v135);
									v139 = bsl_r(v136, add_r(v81, splat(1u32 as u32)), v81);
									v140 = ceq_r(v67, R([vdupq_n_u32(0); 1]));
									v142 = and_r(v140, cne_r(v133, splat(6u32 as u32)));
									v145 = and_r(v142, ceq_r(v114, splat(0u32 as u32)));
									v146 = and_r(v137, v145);
									v147 = bsl_r(v146, splat(3u32 as u32), v114);
									(v150, v151, v152) = (v147, v130, v139);
									break 'b15;
								} else {
									(v150, v151, v152) = (v114, v80, v81);
									break 'b15;
								}
							}
							v153 = bic_r(v92, v56);
							v154 = any(&v153);
							if v154 {
								v156 = i0c96f13fccd23004(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v153, a0, v64, v66, v103, v99, v102);
								v157 = bsl_r(v153, v156, v72);
								(v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81) = (v153, v157, v99, v102, v103, v106, v108, v150, v120, v151, v152);
								continue 'l5;
							} else {
								(v84, v85, v86, v87, v88) = (v106, v150, v108, v151, v152);
								break 'b10;
							}
						} else {
							(v84, v85, v86, v87, v88) = (v76, v78, v77, v80, v81);
							break 'b10;
						}
					} else {
						(v84, v85, v86, v87, v88) = (v76, v78, v77, v80, v81);
						break 'b10;
					}
				}
				if v58 {
					'b20: {
						v160 = ((-1i64 as i32) as i64);
						v161 = i29e34b9cd55f5b42(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v57, a0, v64, v66, splat64(v160 as u64), splat64(v160 as u64));
						v163 = cgt_r(v84, splat(64u32 as u32));
						v164 = and_r(v57, v163);
						v165 = bic_r(v57, v163);
						v166 = bsl_r(v164, splat(1u32 as u32), v85);
						v167 = cgt_r(v161, splat(16u32 as u32));
						v170 = and_r(v167, ceq_r(v166, splat(0u32 as u32)));
						v171 = and_r(v165, v170);
						v172 = bsl_r(v171, splat(2u32 as u32), v166);
						v174 = cne_r(v172, splat(0u32 as u32));
						v175 = and_r(v57, v174);
						v176 = any(&v175);
						if v176 {
							sta_u32(v51, v175, v172);
							v180 = orr_r(v56, v175);
							v183 = v180;
							break 'b20;
						} else {
							v183 = v56;
							break 'b20;
						}
					}
					v184 = bic_r(v57, v183);
					v185 = any(&v184);
					if v185 {
						v187 = v67;
						v188 = bic_r(v184, v187);
						v190 = add_r(v84, bsl_r(v188, splat(1u32 as u32), splat(0u32 as u32)));
						v193 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v190, splat(1u32 as u32))));
						sta_u32(v39, v184, add_r(v193, mul_r(splat(4u32 as u32), add_r(v86, v161))));
						sta_u32(v43, v184, bsl_r(v188, add_r(splat(2u32 as u32), v87), splat(1u32 as u32)));
						sta_u32(v47, v184, orr_r(v190, R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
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
		i1f1dec9cabb56348(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v25, v29, a2);
		return ;
	}
}

/// `merge_xpasses_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7349ddc856199ecc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									v167 = i9688ac4ff7dcc72c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i11fbb5789ef6d02c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i737e4d6d04e11f69(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v257: R<2>;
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
	let mut v295: R<2>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v306: R<2>;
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
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v129, v130, true);
					v132 = fla(cx.fp as u64 + 102912, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102912), iota(0), 208), &v124, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v124, 208);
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
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v138, v140);
						v150 = fla(cx.fp as u64 + 86528, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v124, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v142, v140);
						v154 = fla(cx.fp as u64 + 86528, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v124, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v124, 64);
					v158 = lda_u32(v136, v124);
					v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v158);
					v160 = fla(cx.fp as u64 + 37632, 104);
					v162 = lda_u32(add64(v76, splat64(12u64 as u64)), v124);
					v163 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v162);
					v164 = fla(cx.fp as u64 + 83456, 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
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
						iaa5b5fe0fa022755(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v163, v127, v168);
						v182 = fla(cx.fp as u64 + 109056, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v124, 104);
						break 'b15;
					} else {
						i0e7a1ea1ff37c9af(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v170, v174, v168);
						v186 = fla(cx.fp as u64 + 109056, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v124, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v124, 104);
					v190 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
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
						cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v203, 64);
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
						cpy(at((cx.fp as u64 + 86016), iota(0), 16), at((cx.fp as u64 + 85504), iota(0), 16), &v203, 16);
						v221 = fla(cx.fp as u64 + 44544, 16);
						cpy(at((cx.fp as u64 + 44544), iota(0), 16), at((cx.fp as u64 + 86016), iota(0), 16), &v203, 16);
						v223 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v224 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v225 = fla(cx.fp as u64 + 33296, 64);
						v226 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
						v227 = fla(cx.fp as u64 + 33300, 64);
						v228 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
						cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v203, 64);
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
							i841e7dde3674aa8f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127, v159);
							v253 = fla(cx.fp as u64 + 120320, 472);
							cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v204, 472);
							break 'b23;
						} else {
							ia31f438979078db6(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240, v244);
							v257 = fla(cx.fp as u64 + 120320, 472);
							cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v204, 472);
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
							ia05d0c2d0e14138e(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v160, v239, v159);
							v274 = fla(cx.fp as u64 + 111104, 280);
							cpy(at((cx.fp as u64 + 45056), iota(0), 280), at((cx.fp as u64 + 111104), iota(0), 280), &v204, 280);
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
							i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v291 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b29;
						} else {
							i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
							v295 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b29;
						}
					}
					'b32: {
						v298 = ld_u32(((cx.fp as u64 + 69120)) as *const u8, iota(0), 216);
						v299 = fla(cx.fp as u64 + 76032, 216);
						if v288 {
							i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v302 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b32;
						} else {
							i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
							v306 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b32;
						}
					}
					v310 = ld_u32(((cx.fp as u64 + 76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v311 = add_r(v298, v310);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v204, 64);
					v313 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v315 = lda_u32(add64(v313, splat64(4u64 as u64)), v204);
					v316 = mul_r(v311, v315);
					i0efa91ed73d1a4e6(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v260, v281, 32u32, v282, v284, v286, v316, sub_r(v95, v200));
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
		icb7db60c174ef912(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `src_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73924261010607eb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v24: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	v1 = k;
	v7 = 0u32;
	v11 = and_r(a2, splat(((!63u32)) as u32));
	v12 = add_r(v11, splat(64u32 as u32));
	v14 = clt_r(v12, a1);
	v15 = bic_r(v1, v14);
	v16 = bsl_r(v15, a1, v12);
	(v18, v19, v20, v21) = (v1, v11, splat(v7 as u32), v11);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v27 = clt_r(v19, v16);
				v28 = and_r(v18, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v19, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i493f63f28a944319(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v34, a0, v19, a2);
							v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v38.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v40 = ceq_r(v38, splat((0i64 as i32) as u32));
							v44 = bsl_r(v34, orr_r(v39, and_r(v40, clt_r(v19, a2))), v32);
							v47 = v44;
							break 'b9;
						} else {
							v47 = v32;
							break 'b9;
						}
					}
					v48 = v47;
					v49 = and_r(v28, v48);
					v50 = bic_r(v28, v48);
					v52 = bsl_r(v50, splat(0u32 as u32), bsl_r(v49, splat(1u32 as u32), v20));
					v54 = bsl_r(v28, add_r(v21, v52), v21);
					if v29 {
						v57 = bsl_r(v28, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v28, v57, v52, v54);
						continue 'l1;
					} else {
						v24 = v54;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73ada1ac712e10e4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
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
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v43: R<1>;
	v1 = k;
	v13 = (l64(a0)[first(&v1)] as u64);
	v15 = eq64(a0, splat64(v13 as u64));
	v16 = bic_r(v1, v15);
	v17 = (l64(a1)[first(&v1)] as u64);
	v19 = eq64(a1, splat64(v17 as u64));
	v20 = bic_r(v1, v19);
	v21 = orr_r(v16, v20);
	v22 = (l64(a2)[first(&v1)] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v1, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v30 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
		v32 = lda_u32(add64(a2, splat64(220u64 as u64)), v1);
		v35 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v32, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
		(v39, v40) = (v1, splat(1u32 as u32));
		'l3: loop {
			'b8: {
				v41 = any(&v39);
				if v41 {
					v49 = clt_r(v40, v35);
					v50 = and_r(v39, v49);
					v51 = any(&v50);
					if v51 {
						v55 = bsl_r(v50, mul_r(v40, splat(2u32 as u32)), v40);
						(v39, v40) = (v50, v55);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v43 = i75eab1432b382111(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v1, a1, v30, v40, a3);
			sta_u64(add64(a1, cat_w(v43, R([vdupq_n_u32(0); 1]))), v1, splat64(0u64 as u64));
			return ;
		}
	} else {
		i9cb51f5d94fc2363(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3);
		return ;
	}
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73d3b841a483b1c7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 37376);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v6, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v6, v95);
		v97 = bic_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v122 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `probe_of_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73ff7d96a7e7bd60(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: R<2>, a5: u32) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 6912, 352);
	v8 = (cx.fp as u64 + 18176);
	i94c6d4f9acf8f49a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v0, a0, a1);
	v10 = (cx.fp as u64 + 58368);
	{ let f = [(v10 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v8 as u64) as *mut u8, 352); }
	cpy(at((cx.fp as u64 + 6912), iota(0), 352), [(v8 as u64); 8], &v0, 352);
	v13 = fla(cx.fp as u64 + 7212, 352);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a5 as u32), |j| (((cx.fp as u64 + 7212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 7088, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 7088)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7208, 352);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 7208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 7192, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 7200, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64 + 7200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 29696, 352);
	cpy(at((cx.fp as u64 + 29696), iota(0), 352), at((cx.fp as u64 + 6912), iota(0), 352), &v0, 352);
	return ;
}

/// `consolidate_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i743064b1303c0653(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 208);
				v25 = fla(cx.fp as u64 + 14080, 208);
				v26 = any(&v16);
				if v26 {
					i4c302e6cdbd9fd37(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i3ac5000f71b513c8(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v2)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v2, v50);
				v52 = any(&v51);
				if v52 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v44, v46);
					v55 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v48, v46);
					v59 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v63 as u32));
			v65 = fla(cx.fp as u64 + 39424, 64);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v67 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v2);
			v71 = cne_r(v69, splat(0u32 as u32));
			v72 = bic_r(v2, v71);
			v73 = any(&v72);
			if v73 {
				'b14: {
					v75 = fla(cx.fp as u64 + 39424, 208);
					cpy(at((cx.fp as u64 + 39424), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v72, 208);
					v77 = fla(cx.fp as u64 + 39608, 208);
					v78 = ld_u64(((cx.fp as u64 + 39608)) as *const u8, iota(0), 208);
					v80 = lda_u32(add64(v78, splat64(0u64 as u64)), v72);
					v81 = add_r(v80, splat(8u32 as u32));
					v82 = fla(cx.fp as u64 + 25088, 216);
					v83 = (l64(v24)[first(&v72)] as u64);
					v85 = eq64(v24, splat64(v83 as u64));
					v86 = bic_r(v72, v85);
					v87 = any(&v86);
					if v87 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v91 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b14;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v83);
						v95 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b14;
					}
				}
				'b17: {
					v98 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v99 = fla(cx.fp as u64 + 32000, 216);
					if v87 {
						i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v102 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b17;
					} else {
						i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v83);
						v106 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b17;
					}
				}
				v110 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v111 = add_r(v98, v110);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v72, 64);
				v113 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v115 = lda_u32(add64(v113, splat64(4u64 as u64)), v72);
				v116 = mul_r(v111, v115);
				v118 = cgt_r(v81, v116);
				v119 = bic_r(v72, v118);
				v121 = bsl_r(v72, bsl_r(v119, v116, v81), splat(0u32 as u32));
				v30 = v121;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = if476248396d1bfd3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i743d0a619a194e06(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	v1 = k;
	v10 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<1, 2>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<1, 2>(v10);
	v14 = i4fe43e6d8ebc1b10(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
	v15 = lo::<1, 2>(v14);
	(v17, v18, v19) = (v1, splat(1u32 as u32), v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(v18, v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i0af69fe33fbb62a8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), v18));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v38 = bsl_r(v26, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19) = (v26, v38, v34);
						continue 'l1;
					} else {
						v22 = v34;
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

