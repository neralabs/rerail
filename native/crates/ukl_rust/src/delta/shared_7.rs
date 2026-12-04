//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_enc`, called.
pub(super) unsafe fn i123b0d7b8af16151(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v6: R<2>;
	let mut v10: u32;
	let mut v19: i64;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v97: R<4>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: i64;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v150: R<4>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v169: bool;
	let mut v159: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v171: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v199: bool;
	let mut v353: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v239: R<4>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v265: R<4>;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v271: R<4>;
	let mut v272: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v291: R<4>;
	let mut v292: u64;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: u64;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v361: R<4>;
	let mut v363: R<4>;
	let mut v364: R<2>;
	let mut v365: R<4>;
	let mut v366: R<2>;
	let mut v373: R<2>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v380: R<4>;
	let mut v382: R<2>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v387: R<4>;
	let mut v389: R<2>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v394: R<4>;
	let mut v396: R<2>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v401: R<4>;
	let mut v403: R<2>;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v408: R<4>;
	let mut v410: R<2>;
	let mut v412: R<4>;
	let mut v413: R<4>;
	let mut v415: R<4>;
	let mut v417: R<2>;
	let mut v419: R<4>;
	let mut v420: R<4>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v305: R<4>;
	let mut v309: u64;
	let mut v346: R<2>;
	let mut v438: R<2>;
	let mut v313: R<4>;
	let mut v314: u64;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v322: R<4>;
	let mut v326: u64;
	let mut v330: R<4>;
	let mut v332: R<4>;
	let mut v334: R<4>;
	let mut v336: R<4>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v342: R<2>;
	v6 = k;
	v10 = 0u32;
	v19 = 0i64;
	v33 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v35 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v37 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v38 = a0.wrapping_add(240u64);
	v39 = (((v38 as u64)) as *const u64).read_unaligned();
	v40 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(splat(v33 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v41 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(splat(v33 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v42 = ib77c9eae1029ec0f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v38, v35, v40);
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
			if044ffe7b7597a8a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, v38, v40, 0u32, v57);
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
			v75 = ic9ae3984188516e9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, splat(0u32 as u32));
			v76 = i504d63842f0e88b7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, splat(0u32 as u32), v74);
			v77 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v79 = ic9ae3984188516e9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, sub_r(v77, splat(1u32 as u32)));
			v80 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v82 = i504d63842f0e88b7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, sub_r(v80, splat(1u32 as u32)), v74);
			v83 = cgt_r(v66, splat(0u32 as u32));
			v84 = v83;
			v85 = and_r(v46, v84);
			v86 = bic_r(v46, v84);
			v87 = any(&v85);
			if v87 {
				v90 = ic9ae3984188516e9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v85, splat64(a0 as u64), v49, sub_r(v66, splat(1u32 as u32)));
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
				v97 = i504d63842f0e88b7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v85, splat64(a0 as u64), v49, sub_r(v66, splat(1u32 as u32)), v74);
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
						v114 = cat_w(v104, R([vdupq_n_u32(0); 2]));
						v115 = mul64(v114, splat64(8u64 as u64));
						v116 = add64(v113, v115);
						v117 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v75, v76);
						sta_u64(v116, v109, v117);
						v119 = fla(cx.fp as u64 + 16640, 48);
						v120 = add64(v119, v115);
						v121 = lda_u64(v116, v109);
						v122 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v79, v82);
						v123 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
						v124 = i6dae0164186af02d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v121, v122, v123);
						sta_u64(v120, v109, v124);
						v126 = fla(cx.fp as u64 + 18176, 48);
						sta_u64(add64(v126, v115), v109, splat64((9223372036854775807i64 as i64) as u64));
						v129 = fla(cx.fp as u64 + 19712, 48);
						v130 = add64(v129, v115);
						v131 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v130, v109, splat64(v131 as u64));
						v133 = fla(cx.fp as u64 + 21248, 48);
						v134 = add64(v133, v115);
						v135 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v94, v101);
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
							v179 = ic9ae3984188516e9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, splat64(a0 as u64), v49, v163);
							v180 = i504d63842f0e88b7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, splat64(a0 as u64), v49, v163, v74);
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
												v214 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v195, v179, v180);
												v215 = fla(cx.fp as u64 + 18176, 48);
												v216 = cat_w(v195, R([vdupq_n_u32(0); 2]));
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
												v242 = ceq_r(v167, R([vdupq_n_u32(0); 2]));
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
												i2a5a7b8a80d15475(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v214, v262, v163, v265);
												v268 = fla(cx.fp as u64 + 41472, 16);
												cpy(at((cx.fp as u64 + 33792), iota(0), 16), at((cx.fp as u64 + 41472), iota(0), 16), &v210, 16);
												cpy(at((cx.fp as u64 + 33280), iota(0), 16), at((cx.fp as u64 + 33792), iota(0), 16), &v210, 16);
												v271 = fla(cx.fp as u64 + 34304, 16);
												v272 = fla(cx.fp as u64 + 22784, 48);
												v273 = add64(v272, v217);
												v274 = lda_u64(v273, v210);
												{ let i = words2(iota(0)); stj_u64(v210, v274, |j| (((cx.fp as u64 + 34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v276 = fla(cx.fp as u64 + 34312, 16);
												v277 = fla(cx.fp as u64 + 25856, 48);
												v278 = add64(v277, v217);
												v279 = lda_u64(v278, v210);
												{ let i = words2(iota(0)); stj_u64(v210, v279, |j| (((cx.fp as u64 + 34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v281 = fla(cx.fp as u64 + 34816, 16);
												v282 = fla(cx.fp as u64 + 24320, 48);
												v283 = add64(v282, v217);
												v284 = lda_u64(v283, v210);
												{ let i = words2(iota(0)); stj_u64(v210, v284, |j| (((cx.fp as u64 + 34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v286 = fla(cx.fp as u64 + 34824, 16);
												v287 = fla(cx.fp as u64 + 27392, 48);
												v288 = add64(v287, v217);
												v289 = lda_u64(v288, v210);
												{ let i = words2(iota(0)); stj_u64(v210, v289, |j| (((cx.fp as u64 + 34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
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
													i4f6132819c91a982(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v271, v259);
													v305 = fla(cx.fp as u64 + 38400, 16);
													cpy(at((cx.fp as u64 + 35328), iota(0), 16), at((cx.fp as u64 + 38400), iota(0), 16), &v210, 16);
													break 'b42;
												} else {
													i12bca9c9a8d9613e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v292, v296);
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
													i0cba071281cdb38e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v281, v259);
													v322 = fla(cx.fp as u64 + 38400, 16);
													cpy(at((cx.fp as u64 + 35840), iota(0), 16), at((cx.fp as u64 + 38400), iota(0), 16), &v210, 16);
													break 'b45;
												} else {
													if5bf256f8c7cb0e6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v314, v296);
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
							v375 = add64(splat64(v39 as u64), cat_w(v373, R([vdupq_n_u32(0); 2])));
							v376 = fla(cx.fp as u64 + 18176, 48);
							v377 = cat_w(v350, R([vdupq_n_u32(0); 2]));
							v378 = mul64(v377, splat64(8u64 as u64));
							v380 = lda_u64(add64(v376, v378), v357);
							{ let i = words2(v373); stj_u64(v357, v380, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v382 = add_r(v373, splat(8u32 as u32));
							v384 = add64(splat64(v39 as u64), cat_w(v382, R([vdupq_n_u32(0); 2])));
							v385 = fla(cx.fp as u64 + 19712, 48);
							v387 = lda_u64(add64(v385, v378), v357);
							{ let i = words2(v382); stj_u64(v357, v387, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v389 = add_r(v373, splat(16u32 as u32));
							v391 = add64(splat64(v39 as u64), cat_w(v389, R([vdupq_n_u32(0); 2])));
							v392 = fla(cx.fp as u64 + 22784, 48);
							v394 = lda_u64(add64(v392, v378), v357);
							{ let i = words2(v389); stj_u64(v357, v394, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v396 = add_r(v373, splat(24u32 as u32));
							v398 = add64(splat64(v39 as u64), cat_w(v396, R([vdupq_n_u32(0); 2])));
							v399 = fla(cx.fp as u64 + 25856, 48);
							v401 = lda_u64(add64(v399, v378), v357);
							{ let i = words2(v396); stj_u64(v357, v401, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v403 = add_r(v373, splat(32u32 as u32));
							v405 = add64(splat64(v39 as u64), cat_w(v403, R([vdupq_n_u32(0); 2])));
							v406 = fla(cx.fp as u64 + 24320, 48);
							v408 = lda_u64(add64(v406, v378), v357);
							{ let i = words2(v403); stj_u64(v357, v408, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v410 = add_r(v373, splat(40u32 as u32));
							v412 = add64(splat64(v39 as u64), cat_w(v410, R([vdupq_n_u32(0); 2])));
							v413 = fla(cx.fp as u64 + 27392, 48);
							v415 = lda_u64(add64(v413, v378), v357);
							{ let i = words2(v410); stj_u64(v357, v415, |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v417 = add_r(v373, splat(56u32 as u32));
							v419 = add64(splat64(v39 as u64), cat_w(v417, R([vdupq_n_u32(0); 2])));
							v420 = fla(cx.fp as u64 + 28928, 24);
							v423 = lda_u32(add64(v420, mul64(v377, splat64(4u64 as u64))), v357);
							v426 = and_r(ceq_r(v350, splat(0u32 as u32)), v171);
							v427 = and_r(v357, v426);
							v428 = bic_r(v357, v426);
							v430 = bsl_r(v428, splat(0u32 as u32), bsl_r(v427, splat(65536u32 as u32), v352));
							{ let i = words2(v417); stj_u32(v357, orr_r(v423, v430), |j| ((0u64.wrapping_add((v39 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `wave_head_settle_items`'s chunk of every lane.
pub(super) unsafe fn i124d8959db25fbbb(cx: Cx) {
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
	iad89dbebd1d9ece8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_child`, called.
pub(super) unsafe fn i125562016da45159(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v7: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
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
			v21 = ieec14a7304f7d4a5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v18, v19, v20, a1);
			(v27, v28, v29, v30, v31) = (v0, v21, splat(v7 as u32), splat(v7 as u32), v4);
			'l3: loop {
				'b9: {
					v32 = any(&v27);
					if v32 {
						v40 = cne_r(v28, splat(4294967295u32 as u32));
						v41 = and_r(v27, v40);
						v42 = any(&v41);
						if v42 {
							v45 = i4aa7c36e865c152f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v41, a0, v28);
							v49 = bsl_r(v41, R(core::array::from_fn(|r| vshlq_u32(and_r(v45, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v29);
							v51 = ceq_r(v49, splat(a2 as u32));
							v52 = and_r(v41, v51);
							v53 = bsl_r(v52, v28, v30);
							v54 = orr_r(v31, v52);
							v55 = bic_r(v41, v54);
							v56 = any(&v55);
							if v56 {
								v59 = i86b3ec673fa41e38(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v55, a0, a1, v28);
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
			v23 = i954b75713a03b28b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `merge_enc_items_inner`, called.
pub(super) unsafe fn i125ea0bae1bbfe44(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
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
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i6f756476c37c951e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i031b77eb57febd36(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `k0_pass_count_items_inner`, called.
pub(super) unsafe fn i1272e3eb4ed8ad65(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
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
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ia92ff3d22bed9edc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i3f1db03bad59a399(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_val`, called.
pub(super) unsafe fn i127e7f28ea9ded6d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v60: R<2>;
	let mut v65: R<4>;
	'b5: {
		v1 = k;
		v10 = 0i64;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a3)[first(&v1)] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v31 = lda_u32(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 2]))), v1);
				v33 = ceq_r(v31, splat(2u32 as u32));
				v34 = and_r(v1, v33);
				v35 = bic_r(v1, v33);
				v36 = any(&v34);
				if v36 {
					v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v34);
					v46 = if6e6f962af637fbf(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, a1, a2, a3, a4, v45);
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat64(v10 as u64);
					break 'b6;
				}
			}
			v50 = any(&v35);
			if v50 {
				v55 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
				v56 = cat_w(v55, R([vdupq_n_u32(0); 2]));
				v60 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
				v65 = bsl_w(v35, orr_r(v56, shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v49);
				v40 = v65;
				break 'b5;
			} else {
				v40 = v49;
				break 'b5;
			}
		} else {
			v38 = i9739349a5d01b20c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, a2, v22, a4, a5);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `enc_sample`, called.
pub(super) unsafe fn i12a6b83dccf286a3(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<2>;
	let mut v27: i64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<4>;
	let mut v38: i64;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v58: u64;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v70: u32;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: bool;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v113: u32;
	let mut v245: u32;
	let mut v82: u32;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v97: u32;
	let mut v99: u32;
	let mut v120: u32;
	let mut v123: i64;
	let mut v127: i64;
	let mut v128: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v138: i64;
	let mut v140: u64;
	let mut v144: u64;
	let mut v146: u64;
	let mut v150: i64;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v180: u64;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<4>;
	let mut v191: u64;
	let mut v195: R<4>;
	let mut v196: u64;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<4>;
	let mut v207: u64;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: R<2>;
	let mut v219: u64;
	let mut v220: u64;
	let mut v223: u64;
	let mut v227: u64;
	let mut v228: R<4>;
	let mut v232: u32;
	let mut v235: u32;
	let mut v240: u32;
	'b4: {
		v2 = k;
		v27 = 0i64;
		v28 = a0.wrapping_add(240u64);
		v29 = (((v28 as u64)) as *const u64).read_unaligned();
		v30 = fla(cx.fp as u64 + 12544, 88);
		v31 = (cx.fp as u64 + 15360);
		i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v29, a4);
		v33 = (cx.fp as u64 + 29696);
		{ let f = [(v33 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v31 as u64) as *mut u8, 88); }
		cpy(at((cx.fp as u64 + 12544), iota(0), 88), [(v31 as u64); 8], &v2, 88);
		{ let i = words2(iota(0)); stj_u64(v2, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v37 = fla(cx.fp as u64 + 12552, 88);
		v38 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words2(iota(0)); stj_u64(v2, splat64(v38 as u64), |j| (((cx.fp as u64 + 12552)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v40 = fla(cx.fp as u64 + 12560, 88);
		v41 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
		{ let i = words2(iota(0)); stj_u64(v2, v41, |j| (((cx.fp as u64 + 12560)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v43 = add64(v30, splat64(40u64 as u64));
		v44 = (cx.fp as u64 + 26112);
		(((v44 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v47 = (cx.fp as u64 + 26120);
		(((v47 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v49 = (cx.fp as u64 + 26624);
		{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v51 = (cx.fp as u64 + 18176);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v51 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12544).wrapping_add(40u64), iota(0), 88), [(v51 as u64); 8], &v2, 16);
		v54 = add64(v30, splat64(56u64 as u64));
		(((v44 as u64)) as *mut u64).write_unaligned(0u64);
		(((v47 as u64)) as *mut i64).write_unaligned(v38);
		{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v58 = (cx.fp as u64 + 18688);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v58 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12544).wrapping_add(56u64), iota(0), 88), [(v58 as u64); 8], &v2, 16);
		v61 = fla(cx.fp as u64 + 12616, 88);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12616)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v63 = fla(cx.fp as u64 + 12624, 88);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 12624)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v65 = fla(cx.fp as u64 + 12628, 88);
		v66 = i3a40ebde172c7f2e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		{ let i = words2(iota(0)); stj_u32(v2, v66, |j| (((cx.fp as u64 + 12628)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		if ((0u32 < a3)) {
			(v70, v71, v72, v73) = (0u32, splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64));
			'l3: loop {
				'b9: {
					v74 = v70.checked_div(128u32).unwrap_or(0);
					v75 = any(&v2);
					if v75 {
						'b10: {
							v106 = v74.wrapping_mul(128u32);
							v107 = v70.wrapping_add(256u32);
							v108 = (v107 < a3);
							if v108 {
								v113 = v107;
								break 'b10;
							} else {
								v113 = a3;
								break 'b10;
							}
						}
						if ((v106 < v113)) {
							(v82, v83, v84, v85) = (v74, v71, v72, v73);
							'l17: loop {
								'b22: {
									v86 = (cx.fp as u64 + 26112);
									{ let f = [(v28 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v86 as u64) as *mut u8, 104); }
									v88 = (cx.fp as u64 + 26148);
									v89 = (((v88 as u64)) as *const u32).read_unaligned();
									v90 = (cx.fp as u64 + 26200);
									v91 = (((v90 as u64)) as *const u32).read_unaligned();
									v97 = v89.wrapping_add(a1.wrapping_mul(v91).wrapping_add(v82).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
									v99 = a3.wrapping_sub(v82.wrapping_mul(128u32));
									if ((128u32 < v99)) {
										v120 = 128u32;
										break 'b22;
									} else {
										v120 = v99;
										break 'b22;
									}
								}
								'b25: {
									v123 = (((v29.wrapping_add(((v97 as u64))) as u64)) as *const i64).read_unaligned();
									v127 = (((v29.wrapping_add(((v97.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
									v128 = (cx.fp as u64 + 20736);
									v132 = (((v29.wrapping_add(((v97.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
									(((v128 as u64)) as *mut u64).write_unaligned(v132);
									v134 = (cx.fp as u64 + 20744);
									v138 = (((v29.wrapping_add(((v97.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
									(((v134 as u64)) as *mut i64).write_unaligned(v138);
									v140 = (cx.fp as u64 + 21248);
									v144 = (((v29.wrapping_add(((v97.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
									(((v140 as u64)) as *mut u64).write_unaligned(v144);
									v146 = (cx.fp as u64 + 21256);
									v150 = (((v29.wrapping_add(((v97.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
									(((v146 as u64)) as *mut i64).write_unaligned(v150);
									v152 = ld_u64(((cx.fp as u64 + 12544)) as *const u8, iota(0), 88);
									v154 = lt64s(splat64(v123 as u64), v152);
									v155 = and_r(v2, v154);
									v156 = bic_r(v2, v154);
									v157 = bsl_w(v155, splat64(v123 as u64), v83);
									v158 = ld_u64(((cx.fp as u64 + 12544)) as *const u8, iota(0), 88);
									v159 = bsl_w(v156, v158, v157);
									{ let i = words2(iota(0)); stj_u64(v2, v159, |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v161 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
									v163 = lt64s(v161, splat64(v127 as u64));
									v164 = and_r(v2, v163);
									v165 = bic_r(v2, v163);
									v166 = bsl_w(v164, splat64(v127 as u64), v84);
									v167 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
									v168 = bsl_w(v165, v167, v166);
									{ let i = words2(iota(0)); stj_u64(v2, v168, |j| (((cx.fp as u64 + 12552)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v170 = ld_u64(((cx.fp as u64 + 12560)) as *const u8, iota(0), 88);
									v172 = lt64s(v170, splat64(v123 as u64));
									v173 = and_r(v2, v172);
									v174 = bic_r(v2, v172);
									v175 = bsl_w(v173, splat64(v123 as u64), v85);
									v176 = ld_u64(((cx.fp as u64 + 12560)) as *const u8, iota(0), 88);
									v177 = bsl_w(v174, v176, v175);
									{ let i = words2(iota(0)); stj_u64(v2, v177, |j| (((cx.fp as u64 + 12560)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v179 = fla(cx.fp as u64 + 21760, 16);
									v180 = (l64(v43)[first(&v2)] as u64);
									v182 = eq64(v43, splat64(v180 as u64));
									v183 = bic_r(v2, v182);
									v184 = any(&v183);
									if v184 {
										i4f6132819c91a982(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v43, splat64(v128 as u64));
										v187 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 21760), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b25;
									} else {
										i12bca9c9a8d9613e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v180, v128);
										v191 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 21760), iota(0), 16), [(v191 as u64); 8], &v2, 16);
										break 'b25;
									}
								}
								'b28: {
									cpy(at((cx.fp as u64 + 12544).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 21760), iota(0), 16), &v2, 16);
									v195 = fla(cx.fp as u64 + 22272, 16);
									v196 = (l64(v54)[first(&v2)] as u64);
									v198 = eq64(v54, splat64(v196 as u64));
									v199 = bic_r(v2, v198);
									v200 = any(&v199);
									if v200 {
										i0cba071281cdb38e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v54, splat64(v140 as u64));
										v203 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 22272), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b28;
									} else {
										if5bf256f8c7cb0e6(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v196, v140);
										v207 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22272), iota(0), 16), [(v207 as u64); 8], &v2, 16);
										break 'b28;
									}
								}
								cpy(at((cx.fp as u64 + 12544).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 22272), iota(0), 16), &v2, 16);
								v214 = (((v29.wrapping_add(((v97.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
								v215 = (v214 & 65535u32);
								v216 = ld_u32(((cx.fp as u64 + 12624)) as *const u8, iota(0), 88);
								{ let i = words2(iota(0)); stj_u32(v2, add_r(v216, splat(v215 as u32)), |j| (((cx.fp as u64 + 12624)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								v219 = (v120 as u64);
								v220 = (v127 as u64);
								v223 = (v220.wrapping_sub(((v123 as u64))).leading_zeros() as u64);
								v227 = v219.wrapping_mul(((64u32.wrapping_sub(((v223 as u32))) as u64)));
								v228 = ld_u64(((cx.fp as u64 + 12616)) as *const u8, iota(0), 88);
								{ let i = words2(iota(0)); stj_u64(v2, add64(v228, splat64(v227 as u64)), |j| (((cx.fp as u64 + 12616)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								if v75 {
									v232 = v82.wrapping_add(1u32);
									if v75 {
										'b35: {
											v235 = v232.wrapping_mul(128u32);
											if v108 {
												v240 = v107;
												break 'b35;
											} else {
												v240 = a3;
												break 'b35;
											}
										}
										if ((v235 < v240)) {
											(v82, v83, v84, v85) = (v232, v159, v168, v177);
											continue 'l17;
										} else {
											(v102, v103, v104) = (v159, v168, v177);
											break 'b9;
										}
									} else {
										(v102, v103, v104) = (v159, v168, v177);
										break 'b9;
									}
								} else {
									(v102, v103, v104) = (v159, v168, v177);
									break 'b9;
								}
							}
						} else {
							(v102, v103, v104) = (v71, v72, v73);
							break 'b9;
						}
					} else {
						(v102, v103, v104) = (v71, v72, v73);
						break 'b9;
					}
				}
				if v75 {
					v245 = v70.wrapping_add(2048u32);
					if v75 {
						if ((v245 < a3)) {
							(v70, v71, v72, v73) = (v245, v102, v103, v104);
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v77 = fla(cx.fp as u64 + 23040, 88);
	cpy(at((cx.fp as u64 + 23040), iota(0), 88), at((cx.fp as u64 + 12544), iota(0), 88), &v2, 88);
	return ;
}

/// `i128_min`, called.
pub(super) unsafe fn i12bca9c9a8d9613e(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v5: i64;
	let mut v7: i64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: bool;
	let mut v15: bool;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: i64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v5 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v7 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v9 = (((a0 as u64)) as *const u64).read_unaligned();
		v10 = (v5 < v7);
		if v10 {
			v15 = v10;
			break 'b3;
		} else {
			v13 = (v5 == v7);
			if v13 {
				v18 = (v8 < v9);
				v15 = v18;
				break 'b3;
			} else {
				v15 = v13;
				break 'b3;
			}
		}
	}
	'b8: {
		v16 = (cx.fp as u64 + 3328);
		if v15 {
			v23 = v8;
			break 'b8;
		} else {
			v23 = v9;
			break 'b8;
		}
	}
	'b11: {
		(((v16 as u64)) as *mut u64).write_unaligned(v23);
		v25 = (cx.fp as u64 + 3336);
		if v15 {
			v29 = v5;
			break 'b11;
		} else {
			v29 = v7;
			break 'b11;
		}
	}
	(((v25 as u64)) as *mut i64).write_unaligned(v29);
	v31 = (cx.fp as u64 + 4096);
	{ let f = [(v16 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v31 as u64) as *mut u8, 16); }
	v33 = (cx.fp as u64 + 1024);
	{ let f = [(v31 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v33 as u64) as *mut u8, 16); }
	v35 = (cx.fp as u64 + 1536);
	{ let f = [(v33 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v35 as u64) as *mut u8, 16); }
	return ;
}

/// `merge_xpasses_inner`, called.
pub(super) unsafe fn i12c27686f697d6de(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v82: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v142: u64;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<4>;
	let mut v154: R<4>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: u64;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<4>;
	let mut v186: R<4>;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v219: R<4>;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v230: R<4>;
	let mut v232: R<2>;
	let mut v233: u32;
	let mut v237: bool;
	let mut v239: R<4>;
	let mut v240: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v253: R<4>;
	let mut v257: R<4>;
	let mut v260: R<4>;
	let mut v261: u64;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: u64;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v274: R<4>;
	let mut v278: u64;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v288: bool;
	let mut v291: R<4>;
	let mut v295: R<4>;
	let mut v298: R<2>;
	let mut v299: R<4>;
	let mut v302: R<4>;
	let mut v306: R<4>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<4>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	v7 = k;
	v47 = (l64(a3)[first(&v7)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v7, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 100352);
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v7, v61);
		v63 = bic_r(v7, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words2(v59)[first(&v63)] as u32);
				v69 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(8u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v63);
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
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v129, v130, false);
					v132 = fla(cx.fp as u64 + 102912, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102912), iota(0), 208), &v124, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v124, 208);
					v135 = fla(cx.fp as u64 + 33280, 64);
					v136 = add64(v76, splat64(4u64 as u64));
					v137 = lda_u32(v136, v124);
					v138 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 20172, 208);
					v140 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v141 = fla(cx.fp as u64 + 35328, 64);
					v142 = (l64(v138)[first(&v124)] as u64);
					v144 = eq64(v138, splat64(v142 as u64));
					v145 = bic_r(v124, v144);
					v146 = any(&v145);
					if v146 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v138, v140);
						v150 = fla(cx.fp as u64 + 86528, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v124, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v142, v140);
						v154 = fla(cx.fp as u64 + 86528, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v124, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v124, 64);
					v158 = lda_u32(v136, v124);
					v159 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v158);
					v160 = fla(cx.fp as u64 + 37632, 104);
					v162 = lda_u32(add64(v76, splat64(8u64 as u64)), v124);
					v163 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v162);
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
						i2028ebf8e384ae26(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v163, v127, v168);
						v182 = fla(cx.fp as u64 + 109056, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v124, 104);
						break 'b15;
					} else {
						i1d6e6aca1fe97a2f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v170, v174, v168);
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
						{ let i = words2(iota(0)); stj_u64(v203, v209, |j| (((cx.fp as u64 + 85504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v211 = fla(cx.fp as u64 + 85512, 16);
						v212 = fla(cx.fp as u64 + 83480, 64);
						v213 = ld_u32(((cx.fp as u64 + 83480)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u32(v203, v213, |j| (((cx.fp as u64 + 85512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v215 = fla(cx.fp as u64 + 85516, 16);
						v216 = fla(cx.fp as u64 + 83500, 64);
						v217 = ld_u32(((cx.fp as u64 + 83500)) as *const u8, iota(0), 64);
						{ let i = words2(iota(0)); stj_u32(v203, v217, |j| (((cx.fp as u64 + 85516)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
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
						i2d5bd1a203fa3da2(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v203, v221, v223, 24u32, v224, v233, v228, v232, v95);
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
							ib845d93f09488f9d(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127, v159);
							v253 = fla(cx.fp as u64 + 120320, 472);
							cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v204, 472);
							break 'b23;
						} else {
							i893f1b1fb5a7da85(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240, v244);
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
							id50502d03de48862(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v160, v239, v159);
							v274 = fla(cx.fp as u64 + 111104, 280);
							cpy(at((cx.fp as u64 + 45056), iota(0), 280), at((cx.fp as u64 + 111104), iota(0), 280), &v204, 280);
							break 'b26;
						} else {
							i23287b9cb206c9c0(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v261, v265, v244);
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
							i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v291 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b29;
						} else {
							i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
							v295 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b29;
						}
					}
					'b32: {
						v298 = ld_u32(((cx.fp as u64 + 69120)) as *const u8, iota(0), 216);
						v299 = fla(cx.fp as u64 + 76032, 216);
						if v288 {
							i80fce0c3f9505c4c(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v302 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b32;
						} else {
							i52106eecc1218f7b(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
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
					i1a80e4d6cfa26a57(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v260, v281, 32u32, v282, v284, v286, v316, sub_r(v95, v200));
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
		ie9f25f3841930f33(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `ix_rank`, called.
pub(super) unsafe fn i12dc599746917742(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b4: {
		v1 = k;
		v7 = 0u32;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v16 = and_r(a2, splat(((!63u32)) as u32));
			v17 = add_r(v16, splat(64u32 as u32));
			v19 = clt_r(v17, a1);
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, a1, v17);
			(v27, v28, v29, v30) = (v1, v16, splat(v7 as u32), v16);
			'l3: loop {
				v31 = any(&v27);
				if v31 {
					v34 = clt_r(v28, v21);
					v35 = and_r(v27, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = cne_r(v28, a2);
							v40 = v39;
							v41 = and_r(v35, v40);
							v42 = any(&v41);
							if v42 {
								v45 = i6efe364eb7f06ad1(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v41, a0, v28, a2);
								v46 = bsl_r(v41, v45, v39);
								v49 = v46;
								break 'b11;
							} else {
								v49 = v39;
								break 'b11;
							}
						}
						v50 = v49;
						v51 = and_r(v35, v50);
						v52 = bic_r(v35, v50);
						v54 = bsl_r(v52, splat(0u32 as u32), bsl_r(v51, splat(1u32 as u32), v29));
						v56 = bsl_r(v35, add_r(v30, v54), v30);
						if v36 {
							v59 = bsl_r(v35, add_r(v28, splat(1u32 as u32)), v28);
							(v27, v28, v29, v30) = (v35, v59, v54, v56);
							continue 'l3;
						} else {
							v25 = v56;
							break 'b4;
						}
					} else {
						v25 = v30;
						break 'b4;
					}
				} else {
					v25 = v30;
					break 'b4;
				}
			}
		} else {
			v23 = i33272ae86a0b5d5e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `clif_f17_length`, called.
#[inline]
pub(super) unsafe fn i138a51a1539d0638(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v1 = k;
	v8 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = i1aa0ba8139ab61a7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<2, 4>(v8)), 2u32, 3u32, a3);
	return v12;
}

/// `wv_adder`, called.
pub(super) unsafe fn i13d4ca10833bde3c(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v33: R<2>;
	let mut v58: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v7 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	(v24, v25, v26, v27, v28) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), v5);
	'l1: loop {
		'b6: {
			v29 = any(&v24);
			if v29 {
				v37 = cle_r(v25, splat(v22 as u32));
				v38 = and_r(v24, v37);
				v39 = any(&v38);
				if v39 {
					v42 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v38, splat64(a0 as u64), splat(a1 as u32), v25);
					v43 = add_r(v42, splat(24u32 as u32));
					v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v43), 1);
					v47 = bsl_r(v38, v46, v26);
					v49 = ceq_r(v47, a2);
					v50 = and_r(v38, v49);
					v51 = bsl_r(v50, v42, v27);
					v52 = orr_r(v28, v50);
					v53 = bic_r(v38, v52);
					v54 = any(&v53);
					if v54 {
						v58 = bsl_r(v53, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26, v27, v28) = (v53, v58, v47, v51, v52);
						continue 'l1;
					} else {
						(v31, v32) = (v52, v51);
						break 'b6;
					}
				} else {
					(v31, v32) = (v28, v27);
					break 'b6;
				}
			} else {
				(v31, v32) = (v28, v27);
				break 'b6;
			}
		}
		v33 = bic_r(v1, v31);
		return bsl_r(v33, splat(4294967295u32 as u32), v32);
	}
}

/// `consolidate_pscan_items_inner`, called.
pub(super) unsafe fn i13da78def11a42f9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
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
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ib68b12bae52d3beb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i029e525a5c58680a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `ix_less`, called.
pub(super) unsafe fn i13ece7298b01d73b(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v100: bool;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v143: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v117: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v139: R<2>;
	'b5: {
		v0 = k;
		v19 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(256u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0 as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v35 = bsl_r(v0, { let w0 = words2(a1); let w1 = words2(splat(v19 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v36 = bsl_r(v0, { let w0 = words2(a2); let w1 = words2(splat(v19 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v38 = cne_r(v35, v36);
		v39 = and_r(v0, v38);
		v40 = clt_r(v35, v36);
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v45 = cge_r(v35, splat(v21 as u32));
				v46 = and_r(v41, v45);
				v47 = any(&v46);
				if v47 {
					v53 = ia6b6c37dc709e7cd(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v23, sub_r(v35, splat(v21 as u32)));
					v54 = a0.wrapping_add(40u64);
					v56 = i0e5e0bd49fbea5d3(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words2(a1); let w1 = words2(splat(v19 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v53);
					v58 = i0e5e0bd49fbea5d3(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words2(a2); let w1 = words2(splat(v19 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v53);
					v60 = ne64(v56, v58);
					v61 = bic_r(v46, v60);
					v63 = and_r(lt64s(v56, v58), splat(1));
					v68 = bsl_r(v46, cne_r(bsl_r(v61, and_r(clt_r(a1, a2), splat(1)), v63), R([vdupq_n_u32(0); 2])), v40);
					v69 = orr_r(v39, v46);
					(v72, v73) = (v69, v68);
					break 'b6;
				} else {
					(v72, v73) = (v39, v40);
					break 'b6;
				}
			}
			v74 = bic_r(v41, v72);
			v75 = any(&v74);
			if v75 {
				'b12: {
					v78 = cge_r(v35, splat(v25 as u32));
					v79 = and_r(v74, v78);
					v80 = any(&v79);
					if v80 {
						v84 = add_r(splat(v27 as u32), mul_r(v35, splat(120u32 as u32)));
						v85 = add_r(v84, splat(0u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v79, v85), 1);
						(v96, v97, v98, v99) = (v79, splat(0u32 as u32), v73, v72);
						'l11: loop {
							'b19: {
								v100 = any(&v96);
								if v100 {
									v110 = clt_r(v97, v88);
									v111 = and_r(v96, v110);
									v112 = any(&v111);
									if v112 {
										v117 = add64(add64(splat64(v29 as u64), cat_w(v84, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, cat_w(mul_r(splat(2u32 as u32), v97), R([vdupq_n_u32(0); 2]))), v111);
										v122 = v121;
										v123 = a0.wrapping_add(40u64);
										v125 = i0e5e0bd49fbea5d3(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words2(a1); let w1 = words2(splat(v19 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v122);
										v127 = i0e5e0bd49fbea5d3(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words2(a2); let w1 = words2(splat(v19 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v122);
										v129 = ne64(v125, v127);
										v130 = and_r(v111, v129);
										v132 = bsl_r(v130, lt64s(v125, v127), v98);
										v133 = orr_r(v99, v130);
										v134 = bic_r(v111, v133);
										v135 = any(&v134);
										if v135 {
											v139 = bsl_r(v134, add_r(v97, splat(1u32 as u32)), v97);
											(v96, v97, v98, v99) = (v134, v139, v132, v133);
											continue 'l11;
										} else {
											(v102, v103) = (v133, v132);
											break 'b19;
										}
									} else {
										(v102, v103) = (v99, v98);
										break 'b19;
									}
								} else {
									(v102, v103) = (v99, v98);
									break 'b19;
								}
							}
							v104 = bic_r(v79, v102);
							v106 = bsl_r(v104, clt_r(a1, a2), v103);
							v107 = orr_r(v102, v104);
							(v91, v92) = (v107, v106);
							break 'b12;
						}
					} else {
						(v91, v92) = (v72, v73);
						break 'b12;
					}
				}
				v93 = bic_r(v74, v91);
				v94 = any(&v93);
				if v94 {
					v143 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a1));
					v146 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v143), 1);
					v148 = and_r((lo::<2, 4>(v146)), splat(v34 as u32));
					v150 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a2));
					v153 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v150), 1);
					v155 = and_r((lo::<2, 4>(v153)), splat(v34 as u32));
					v157 = cne_r(v148, v155);
					v158 = and_r(v93, v157);
					v160 = bsl_r(v158, clt_r(v148, v155), v92);
					v161 = orr_r(v91, v158);
					v162 = bic_r(v93, v161);
					v164 = bsl_r(v162, clt_r(a1, a2), v160);
					v50 = v164;
					break 'b5;
				} else {
					v50 = v92;
					break 'b5;
				}
			} else {
				v50 = v73;
				break 'b5;
			}
		} else {
			v50 = v40;
			break 'b5;
		}
	}
	return v50;
}

/// `ch_kf`, called.
pub(super) unsafe fn i143301b178990149(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v85: R<4>;
	v0 = k;
	v12 = fla(cx.fp as u64 + 7680, 208);
	cpy(at((cx.fp as u64 + 7680), iota(0), 208), l64(a0), &v0, 176);
	v14 = fla(cx.fp as u64 + 7856, 208);
	v15 = lda_u64(a1, v0);
	v17 = eq64(v15, splat64(18446744073709551615u64 as u64));
	v18 = bic_r(v0, v17);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v18, (lo::<2, 4>(v15)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7856)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 7860, 208);
	v24 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v26 = eq64(v24, splat64(18446744073709551615u64 as u64));
	v27 = bic_r(v0, v26);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v27, (lo::<2, 4>(v24)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7860)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 7864, 208);
	v33 = lda_u64(add64(a1, splat64(16u64 as u64)), v0);
	v35 = eq64(v33, splat64(18446744073709551615u64 as u64));
	v36 = bic_r(v0, v35);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v36, (lo::<2, 4>(v33)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7864)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v40 = fla(cx.fp as u64 + 7868, 208);
	v42 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
	v44 = eq64(v42, splat64(18446744073709551615u64 as u64));
	v45 = bic_r(v0, v44);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v45, (lo::<2, 4>(v42)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7868)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v49 = fla(cx.fp as u64 + 7872, 208);
	v51 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
	v53 = eq64(v51, splat64(18446744073709551615u64 as u64));
	v54 = bic_r(v0, v53);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v54, (lo::<2, 4>(v51)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7872)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 7876, 208);
	v60 = lda_u64(add64(a1, splat64(40u64 as u64)), v0);
	v62 = eq64(v60, splat64(18446744073709551615u64 as u64));
	v63 = bic_r(v0, v62);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v63, (lo::<2, 4>(v60)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7876)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v67 = fla(cx.fp as u64 + 7880, 208);
	v69 = lda_u64(add64(a1, splat64(48u64 as u64)), v0);
	v71 = eq64(v69, splat64(18446744073709551615u64 as u64));
	v72 = bic_r(v0, v71);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v72, (lo::<2, 4>(v69)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7880)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v76 = fla(cx.fp as u64 + 7884, 208);
	v78 = lda_u64(add64(a1, splat64(56u64 as u64)), v0);
	v80 = eq64(v78, splat64(18446744073709551615u64 as u64));
	v81 = bic_r(v0, v80);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v81, (lo::<2, 4>(v78)), splat(4294967295u32 as u32)), |j| (((cx.fp as u64 + 7884)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
	v85 = fla(cx.fp as u64 + 14336, 208);
	cpy(at((cx.fp as u64 + 14336), iota(0), 208), at((cx.fp as u64 + 7680), iota(0), 208), &v0, 208);
	return ;
}

/// `wave_filter_scan_inner`, called.
pub(super) unsafe fn i144fed0736156587(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v41: u32;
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
	let mut v157: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v206: R<2>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v235: R<4>;
	let mut v236: u64;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v248: R<4>;
	let mut v249: u64;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v263: R<4>;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v310: u32;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v333: R<2>;
	let mut v335: R<4>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v346: bool;
	let mut v365: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v354: R<2>;
	let mut v356: R<4>;
	let mut v361: R<2>;
	v11 = k;
	v41 = 0u32;
	v57 = (l64(a3)[first(&v11)] as u64);
	v59 = eq64(a3, splat64(v57 as u64));
	v60 = bic_r(v11, v59);
	v61 = any(&v60);
	if v61 {
		v63 = (cx.fp as u64 + 7936);
		v64 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v66 = (cx.fp as u64 + 41984);
		{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v64 as u64) as *mut u8, 176); }
		{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v63 as u64) as *mut u8, 176); }
		v69 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
		v71 = ceq_r(v69, splat(4294967295u32 as u32));
		v72 = and_r(v11, v71);
		v73 = bic_r(v11, v72);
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
				(v151, v152, v153, v154, v155, v156) = (v134, splat(0u32 as u32), splat(v41 as u32), splat(v41 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v157 = any(&v151);
						if v157 {
							v163 = clt_r(v152, v144);
							v164 = and_r(v151, v163);
							v165 = any(&v164);
							if v165 {
								'b20: {
									v169 = lda_u32(add64(v142, splat64(324u64 as u64)), v164);
									v170 = bsl_r(v164, v169, v153);
									v175 = bsl_r(v164, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v170, v152), splat(3u32 as u32)))), v154);
									v178 = lda_u32(add64(v142, cat_w(v175, R([vdupq_n_u32(0); 2]))), v164);
									v181 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v178.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
									v182 = and_r(v164, v181);
									v183 = bic_r(v164, v182);
									v184 = bic_r(v183, v133);
									v185 = any(&v184);
									if v185 {
										v188 = (words2(v148)[first(&v184)] as u32);
										v189 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v184, v139, v142, v152, v188);
										v190 = v189;
										v191 = and_r(v184, v190);
										v192 = bic_r(v184, v190);
										v193 = and_r(v178, splat(268435455u32 as u32));
										v195 = bsl_r(v191, add_r(v155, v193), v155);
										v197 = bsl_r(v192, add_r(v156, v193), v156);
										(v200, v201) = (v195, v197);
										break 'b20;
									} else {
										(v200, v201) = (v155, v156);
										break 'b20;
									}
								}
								v202 = bic_r(v164, v133);
								v203 = any(&v202);
								if v203 {
									v206 = bsl_r(v202, add_r(v152, splat(1u32 as u32)), v152);
									(v151, v152, v153, v154, v155, v156) = (v202, v206, v170, v175, v200, v201);
									continue 'l10;
								} else {
									(v159, v160) = (v201, v200);
									break 'b15;
								}
							} else {
								(v159, v160) = (v156, v155);
								break 'b15;
							}
						} else {
							(v159, v160) = (v156, v155);
							break 'b15;
						}
					}
					if v135 {
						'b25: {
							v210 = lda_u32(add64(v92, splat64(4u64 as u64)), v134);
							v212 = cne_r(v210, splat(0u32 as u32));
							v213 = bic_r(v134, v212);
							v214 = any(&v213);
							if v214 {
								v218 = lda_u32(add64(v86, splat64(16u64 as u64)), v213);
								v219 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v213, v63, v218);
								v221 = lda_u32(add64(v219, splat64(320u64 as u64)), v213);
								v222 = bsl_r(v213, v221, splat(0u32 as u32));
								v225 = v222;
								break 'b25;
							} else {
								v225 = splat(0u32 as u32);
								break 'b25;
							}
						}
						v226 = add64(v86, splat64(28u64 as u64));
						v227 = lda_u32(v226, v134);
						v228 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v63, v227);
						v230 = lda_u32(add64(v228, splat64(320u64 as u64)), v134);
						v231 = mul_r(splat(4u32 as u32), v147);
						v235 = cat_w(add_r(splat(384u32 as u32), mul_r(v231, add_r(v225, v159))), R([vdupq_n_u32(0); 2]));
						v236 = (l64(v102)[first(&v134)] as u64);
						v237 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v134, v236, 4u32, v235);
						v239 = ceq_r(v237, R([vdupq_n_u32(0); 2]));
						v240 = and_r(v134, v239);
						v241 = orr_r(v133, v240);
						v242 = bic_r(v134, v241);
						v243 = any(&v242);
						if v243 {
							v248 = cat_w(add_r(splat(384u32 as u32), mul_r(v231, add_r(v230, v160))), R([vdupq_n_u32(0); 2]));
							v249 = (l64(v102)[first(&v242)] as u64);
							v250 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v242, v249, 7u32, v248);
							v252 = ceq_r(v250, R([vdupq_n_u32(0); 2]));
							v253 = and_r(v242, v252);
							v254 = orr_r(v241, v253);
							v255 = bic_r(v242, v254);
							v256 = any(&v255);
							if v256 {
								v260 = lda_u32(add64(v86, splat64(16u64 as u64)), v255);
								v261 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v255, v63, v260);
								v262 = lda_u32(v226, v255);
								v263 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v255, v63, v262);
								v265 = lda_u32(add64(v86, splat64(24u64 as u64)), v255);
								v266 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v255, v63, v265);
								(v269, v270, v271, v272, v273, v274, v275, v276, v277, v278) = (v255, splat(0u32 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), v230, splat(v41 as u32), splat(v41 as u32), v225);
								'l30: loop {
									'b35: {
										v279 = any(&v269);
										if v279 {
											v285 = clt_r(v270, v144);
											v286 = and_r(v269, v285);
											v287 = any(&v286);
											if v287 {
												'b42: {
													v290 = add64(v142, splat64(324u64 as u64));
													v291 = lda_u32(v290, v286);
													v292 = bsl_r(v286, v291, v271);
													v297 = bsl_r(v286, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v292, v270), splat(3u32 as u32)))), v272);
													v300 = lda_u32(add64(v142, cat_w(v297, R([vdupq_n_u32(0); 2]))), v286);
													v303 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v300.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
													v304 = and_r(v286, v303);
													v305 = bic_r(v286, v304);
													v306 = bic_r(v305, v254);
													v307 = any(&v306);
													if v307 {
														'b43: {
															v310 = (words2(v148)[first(&v306)] as u32);
															v311 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v306, v139, v142, v270, v310);
															v312 = v311;
															v313 = and_r(v306, v312);
															v314 = bic_r(v306, v312);
															v315 = any(&v313);
															if v315 {
																v327 = lda_u32(v290, v313);
																v328 = bsl_r(v313, v327, v273);
																v333 = bsl_r(v313, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v328, v270), splat(3u32 as u32)))), v274);
																v335 = add64(v142, cat_w(v333, R([vdupq_n_u32(0); 2])));
																sta_u32(v335, v313, orr_r(splat(1342177280u32 as u32), v275));
																v340 = bsl_r(v313, add_r(v275, and_r(v300, splat(268435455u32 as u32))), v275);
																(v343, v344, v345) = (v328, v333, v340);
																break 'b43;
															} else {
																(v343, v344, v345) = (v273, v274, v275);
																break 'b43;
															}
														}
														v346 = any(&v314);
														if v346 {
															v348 = lda_u32(v290, v314);
															v349 = bsl_r(v314, v348, v276);
															v354 = bsl_r(v314, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v349, v270), splat(3u32 as u32)))), v277);
															v356 = add64(v142, cat_w(v354, R([vdupq_n_u32(0); 2])));
															sta_u32(v356, v314, orr_r(splat(1342177280u32 as u32), v278));
															v361 = bsl_r(v314, add_r(v278, and_r(v300, splat(268435455u32 as u32))), v278);
															(v318, v319, v320, v321, v322, v323) = (v343, v344, v345, v349, v354, v361);
															break 'b42;
														} else {
															(v318, v319, v320, v321, v322, v323) = (v343, v344, v345, v276, v277, v278);
															break 'b42;
														}
													} else {
														(v318, v319, v320, v321, v322, v323) = (v273, v274, v275, v276, v277, v278);
														break 'b42;
													}
												}
												v324 = bic_r(v286, v254);
												v325 = any(&v324);
												if v325 {
													v365 = bsl_r(v324, add_r(v270, splat(1u32 as u32)), v270);
													(v269, v270, v271, v272, v273, v274, v275, v276, v277, v278) = (v324, v365, v292, v297, v318, v319, v320, v321, v322, v323);
													continue 'l30;
												} else {
													(v281, v282) = (v323, v320);
													break 'b35;
												}
											} else {
												(v281, v282) = (v278, v275);
												break 'b35;
											}
										} else {
											(v281, v282) = (v278, v275);
											break 'b35;
										}
									}
									if v256 {
										sta_u32(add64(v261, splat64(320u64 as u64)), v255, v281);
										sta_u32(add64(v261, splat64(324u64 as u64)), v255, v147);
										sta_u32(add64(v263, splat64(320u64 as u64)), v255, v282);
										sta_u32(add64(v263, splat64(324u64 as u64)), v255, v147);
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
		i3145331202aa9335(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, a0, a1, a2, v57, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

