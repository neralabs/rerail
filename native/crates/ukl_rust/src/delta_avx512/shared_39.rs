//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `phase_enc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i560d8e19abc93355(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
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
	v42 = i845a633be13f91c8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v38, v35, v40);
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
			if1304e34ef8d576e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, v38, v40, 0u32, v57);
			v60 = fla(cx.fp as u64 + 41984, 32);
			cpyb((cx.fp as u64 + 13312), (cx.fp as u64 + 41984), &v46, 32);
			cpyb((cx.fp as u64 + 12288), (cx.fp as u64 + 13312), &v46, 32);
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
			v75 = i5b6110a12692a3b3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, splat(0u32 as u32));
			v76 = if67d987eede702f4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, splat(0u32 as u32), v74);
			v77 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v79 = i5b6110a12692a3b3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, sub_r(v77, splat(1u32 as u32)));
			v80 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
			v82 = if67d987eede702f4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v46, splat64(a0 as u64), v49, sub_r(v80, splat(1u32 as u32)), v74);
			v83 = cgt_r(v66, splat(0u32 as u32));
			v84 = v83;
			v85 = and_r(v46, v84);
			v86 = bic_r(v46, v84);
			v87 = any(&v85);
			if v87 {
				v90 = i5b6110a12692a3b3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v85, splat64(a0 as u64), v49, sub_r(v66, splat(1u32 as u32)));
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
				v97 = if67d987eede702f4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v85, splat64(a0 as u64), v49, sub_r(v66, splat(1u32 as u32)), v74);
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
						v117 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v75, v76);
						sta_u64(v116, v109, v117);
						v119 = fla(cx.fp as u64 + 16640, 48);
						v120 = add64(v119, v115);
						v121 = lda_u64(v116, v109);
						v122 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v79, v82);
						v123 = ld_u32(((cx.fp as u64 + 12308)) as *const u8, iota(0), 32);
						v124 = ia90ab351844bcc15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v121, v122, v123);
						sta_u64(v120, v109, v124);
						v126 = fla(cx.fp as u64 + 18176, 48);
						sta_u64(add64(v126, v115), v109, splat64((9223372036854775807i64 as i64) as u64));
						v129 = fla(cx.fp as u64 + 19712, 48);
						v130 = add64(v129, v115);
						v131 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v130, v109, splat64(v131 as u64));
						v133 = fla(cx.fp as u64 + 21248, 48);
						v134 = add64(v133, v115);
						v135 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v109, v104, v94, v101);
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
							v179 = i5b6110a12692a3b3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, splat64(a0 as u64), v49, v163);
							v180 = if67d987eede702f4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v175, splat64(a0 as u64), v49, v163, v74);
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
												v214 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v195, v179, v180);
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
												i6d2993c4d4eaedce(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v214, v262, v163, v265);
												v268 = fla(cx.fp as u64 + 41472, 16);
												cpyb((cx.fp as u64 + 33792), (cx.fp as u64 + 41472), &v210, 16);
												cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 33792), &v210, 16);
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
													iaa0c83e6a1b9bb3d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v271, v259);
													v305 = fla(cx.fp as u64 + 38400, 16);
													cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 38400), &v210, 16);
													break 'b42;
												} else {
													i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v292, v296);
													v309 = (cx.fp as u64 + 38400);
													cpy(at((cx.fp as u64 + 35328), iota(0), 16), [(v309 as u64); 16], &v210, 16);
													break 'b42;
												}
											}
											'b45: {
												cpyb((cx.fp as u64 + 34304), (cx.fp as u64 + 35328), &v210, 16);
												v313 = fla(cx.fp as u64 + 35840, 16);
												v314 = (l64(v281)[first(&v210)] as u64);
												v316 = eq64(v281, splat64(v314 as u64));
												v317 = bic_r(v210, v316);
												v318 = orr_r(v317, v299);
												v319 = any(&v318);
												if v319 {
													i98d4623904159fd1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v281, v259);
													v322 = fla(cx.fp as u64 + 38400, 16);
													cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 38400), &v210, 16);
													break 'b45;
												} else {
													iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, v314, v296);
													v326 = (cx.fp as u64 + 38400);
													cpy(at((cx.fp as u64 + 35840), iota(0), 16), [(v326 as u64); 16], &v210, 16);
													break 'b45;
												}
											}
											cpyb((cx.fp as u64 + 34816), (cx.fp as u64 + 35840), &v210, 16);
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
							cpy(at((cx.fp as u64 + 36864), iota(0), 104), [(v38 as u64); 16], &v357, 104);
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

/// `wv_outputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56e31922e5c0ef3b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u32;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v118: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v146: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v147: R<1>;
	let mut v199: bool;
	let mut v164: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v201: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v249: R<1>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v38 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, a9), 1);
		v39 = ceq_r(v38, splat(6u32 as u32));
		v42 = orr_r(v39, ceq_r(v38, splat(8u32 as u32)));
		v43 = and_r(v5, v42);
		v44 = any(&v43);
		if v44 {
			if ((a11 != 0u64)) {
				if5a00f295791f145(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v43, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
				(v49, v50) = (v43, 1u32);
				break 'b5;
			} else {
				(v49, v50) = (v43, 1u32);
				break 'b5;
			}
		} else {
			(v49, v50) = (v19, v20);
			break 'b5;
		}
	}
	'b10: {
		v51 = bic_r(v5, v49);
		v52 = any(&v51);
		if v52 {
			'b11: {
				v57 = a7.wrapping_add(324u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v58 as u32), a8), splat(0u32 as u32))));
				v65 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v51, v62), 1);
				v66 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v51, a1, v65);
				v68 = cne_r(v66, splat(0u32 as u32));
				v69 = and_r(v51, v68);
				v70 = any(&v69);
				if v70 {
					v75 = fla(cx.fp as u64 + 39936, 256);
					cpy(at((cx.fp as u64 + 39936), iota(0), 256), [(a0 as u64); 16], &v69, 176);
					v77 = fla(cx.fp as u64 + 40112, 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a1 as u64), |j| (((cx.fp as u64 + 40112)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v79 = fla(cx.fp as u64 + 40120, 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a4 as u64), |j| (((cx.fp as u64 + 40120)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v81 = fla(cx.fp as u64 + 40128, 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a7 as u64), |j| (((cx.fp as u64 + 40128)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v83 = fla(cx.fp as u64 + 40136, 256);
					{ let i = words1(iota(0)); stj_u32(v69, a8, |j| (((cx.fp as u64 + 40136)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					cpy(at((cx.fp as u64 + 39936).wrapping_add(208u64), iota(0), 256), [(a6 as u64); 16], &v69, 48);
					v87 = fla(cx.fp as u64 + 48128, 256);
					cpyb((cx.fp as u64 + 48128), (cx.fp as u64 + 39936), &v69, 256);
					v89 = fla(cx.fp as u64 + 9984, 256);
					cpyb((cx.fp as u64 + 9984), (cx.fp as u64 + 48128), &v69, 256);
					v91 = if03984ccd53f4245(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v69, v89, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v92 = bsl_r(v69, v91, splat(v50 as u32));
					v93 = orr_r(v49, v69);
					(v96, v97) = (v93, v92);
					break 'b11;
				} else {
					(v96, v97) = (v49, splat(v50 as u32));
					break 'b11;
				}
			}
			v98 = bic_r(v51, v96);
			v99 = any(&v98);
			if v99 {
				'b16: {
					v101 = (((v57 as u64)) as *const u32).read_unaligned();
					v105 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v101 as u32), a8), splat(1u32 as u32))));
					v108 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v98, v105), 1);
					v109 = fla(cx.fp as u64 + 18432, 168);
					v110 = fla(cx.fp as u64 + 23808, 168);
					ic5d465ff6e67ec9c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a0, a2, v108, a3);
					v112 = fla(cx.fp as u64 + 43520, 168);
					cpyb((cx.fp as u64 + 23808), (cx.fp as u64 + 43520), &v98, 168);
					cpyb((cx.fp as u64 + 18432), (cx.fp as u64 + 23808), &v98, 168);
					v118 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v108), splat(0u32 as u32))));
					v121 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v98, v118), 1);
					v122 = v121;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v99 {
								'b30: {
									if ((a10 == 3u32)) {
										v182 = icd8561d20b132a64(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9);
										v183 = lo::<1, 2>(v182);
										v185 = lo::<1, 2>(shr64(v182, (32u64 as u32) % 64));
										v186 = i402ff36c175bce4b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v185, v183);
										(v195, v196, v197, v198) = (v98, v186, splat(if false { u32::MAX } else { 0 }), v19);
										'l29: loop {
											'b42: {
												v199 = any(&v195);
												if v199 {
													v204 = cne_r(v196, splat(4294967295u32 as u32));
													v205 = and_r(v195, v204);
													v206 = any(&v205);
													if v206 {
														v209 = i7a8b15c2fd5478b7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v205, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9, v196);
														v210 = v209;
														v211 = and_r(v205, v210);
														v212 = bsl_r(v211, splat(if true { u32::MAX } else { 0 }), v197);
														v213 = orr_r(v198, v211);
														v214 = bic_r(v205, v213);
														v215 = bic_r(v214, v96);
														v216 = any(&v215);
														if v216 {
															v219 = i0a298b4769151b94(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v215, v109, v185, v183, v196);
															v220 = bsl_r(v215, v219, v196);
															(v195, v196, v197, v198) = (v215, v220, v212, v213);
															continue 'l29;
														} else {
															v201 = v212;
															break 'b42;
														}
													} else {
														v201 = v197;
														break 'b42;
													}
												} else {
													v201 = v197;
													break 'b42;
												}
											}
											if v99 {
												v223 = and_r(v201, splat(1));
												v224 = add_r(a9, splat(12u32 as u32));
												v227 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v224), 1);
												v233 = cne_r(v223, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v227.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v234 = bic_r(v98, v233);
												v235 = bsl_r(v234, splat(0u32 as u32), splat(1u32 as u32));
												v193 = v235;
												break 'b30;
											} else {
												v193 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v188 = id1dfe7e98f7fecf9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9);
										v189 = v188;
										v190 = bic_r(v98, v189);
										v191 = bsl_r(v190, splat(0u32 as u32), splat(1u32 as u32));
										v193 = v191;
										break 'b30;
									}
								}
								if v99 {
									'b52: {
										v238 = ceq_r(v193, splat(1u32 as u32));
										v241 = and_r(v238, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v242 = and_r(v98, v241);
										v243 = any(&v242);
										if v243 {
											if5a00f295791f145(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v242, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v249 = bsl_r(v98, v193, v97);
									v73 = v249;
									break 'b10;
								} else {
									v73 = v97;
									break 'b10;
								}
							} else {
								v73 = v97;
								break 'b10;
							}
						}
					}
				}
				v126 = add_r(a9, splat(24u32 as u32));
				v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v126), 1);
				v130 = icd8561d20b132a64(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9);
				v131 = lo::<1, 2>(v130);
				v133 = lo::<1, 2>(shr64(v130, (32u64 as u32) % 64));
				v134 = i402ff36c175bce4b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v133, v131);
				(v141, v142, v143) = (v98, v134, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v144 = any(&v141);
						if v144 {
							v150 = cne_r(v142, splat(4294967295u32 as u32));
							v151 = and_r(v141, v150);
							v152 = any(&v151);
							if v152 {
								'b39: {
									v155 = i7a8b15c2fd5478b7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v151, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9, v142);
									v156 = v155;
									v157 = and_r(v151, v156);
									v158 = any(&v157);
									if v158 {
										'b45: {
											if ((a11 != 0u64)) {
												ieaf3097a8430c6e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, splat64(a7 as u64), a8, splat64(a11 as u64), add_r(a12, v143), splat((1i64 as i32) as u32), v129, v142);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v173 = bsl_r(v157, add_r(v143, splat(1u32 as u32)), v143);
										v164 = v173;
										break 'b39;
									} else {
										v164 = v143;
										break 'b39;
									}
								}
								v165 = bic_r(v151, v96);
								v166 = any(&v165);
								if v166 {
									v175 = i0a298b4769151b94(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v165, v109, v133, v131, v142);
									v176 = bsl_r(v165, v175, v142);
									(v141, v142, v143) = (v165, v176, v164);
									continue 'l19;
								} else {
									v146 = v164;
									break 'b28;
								}
							} else {
								v146 = v143;
								break 'b28;
							}
						} else {
							v146 = v143;
							break 'b28;
						}
					}
					v147 = bsl_r(v98, v146, v97);
					v73 = v147;
					break 'b10;
				}
			} else {
				v73 = v97;
				break 'b10;
			}
		} else {
			v73 = splat(v50 as u32);
			break 'b10;
		}
	}
	return v73;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i573cb291c7d32ead(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v13: R<1>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v37: i64;
	let mut v39: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 1])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<1, 2>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
		v46 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v47 = and_r(a1, splat(4095u32 as u32));
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v52, add64(v45, cat_w(mul_r(v46, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = mul_r(splat(2u32 as u32), v46);
			v70 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(v66, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			v75 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(add_r(v66, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
			v76 = v70;
			v78 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v80 = shlv64(v76, and_r(lo::<1, 2>(cat_w(v78, R([vdupq_n_u32(0); 1]))), splat(63)));
			v84 = bsl_w(v63, orr_r(v80, v75), v62);
			v87 = v84;
			break 'b6;
		} else {
			v87 = v62;
			break 'b6;
		}
	}
	return v87;
}

/// `enc_sample`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5744719fcf033c6e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<1>;
	let mut v27: i64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v38: i64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v113: u32;
	let mut v245: u32;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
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
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: u64;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v191: u64;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v207: u64;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: R<1>;
	let mut v219: u64;
	let mut v220: u64;
	let mut v223: u64;
	let mut v227: u64;
	let mut v228: R<2>;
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
		i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v29, a4);
		v33 = (cx.fp as u64 + 29696);
		{ let f = [(v33 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v31 as u64) as *mut u8, 88); }
		cpy(at((cx.fp as u64 + 12544), iota(0), 88), [(v31 as u64); 16], &v2, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v37 = fla(cx.fp as u64 + 12552, 88);
		v38 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v2, splat64(v38 as u64), |j| (((cx.fp as u64 + 12552)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v40 = fla(cx.fp as u64 + 12560, 88);
		v41 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v2, v41, |j| (((cx.fp as u64 + 12560)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v43 = add64(v30, splat64(40u64 as u64));
		v44 = (cx.fp as u64 + 26112);
		(((v44 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v47 = (cx.fp as u64 + 26120);
		(((v47 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v49 = (cx.fp as u64 + 26624);
		{ let f = [(v44 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v51 = (cx.fp as u64 + 18176);
		{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v51 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12544).wrapping_add(40u64), iota(0), 88), [(v51 as u64); 16], &v2, 16);
		v54 = add64(v30, splat64(56u64 as u64));
		(((v44 as u64)) as *mut u64).write_unaligned(0u64);
		(((v47 as u64)) as *mut i64).write_unaligned(v38);
		{ let f = [(v44 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v58 = (cx.fp as u64 + 18688);
		{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v58 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12544).wrapping_add(56u64), iota(0), 88), [(v58 as u64); 16], &v2, 16);
		v61 = fla(cx.fp as u64 + 12616, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12616)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v63 = fla(cx.fp as u64 + 12624, 88);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 12624)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v65 = fla(cx.fp as u64 + 12628, 88);
		v66 = i2cc292765c83d8a3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		{ let i = words1(iota(0)); stj_u32(v2, v66, |j| (((cx.fp as u64 + 12628)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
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
									{ let f = [(v28 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v86 as u64) as *mut u8, 104); }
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
									{ let i = words1(iota(0)); stj_u64(v2, v159, |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v161 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
									v163 = lt64s(v161, splat64(v127 as u64));
									v164 = and_r(v2, v163);
									v165 = bic_r(v2, v163);
									v166 = bsl_w(v164, splat64(v127 as u64), v84);
									v167 = ld_u64(((cx.fp as u64 + 12552)) as *const u8, iota(0), 88);
									v168 = bsl_w(v165, v167, v166);
									{ let i = words1(iota(0)); stj_u64(v2, v168, |j| (((cx.fp as u64 + 12552)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v170 = ld_u64(((cx.fp as u64 + 12560)) as *const u8, iota(0), 88);
									v172 = lt64s(v170, splat64(v123 as u64));
									v173 = and_r(v2, v172);
									v174 = bic_r(v2, v172);
									v175 = bsl_w(v173, splat64(v123 as u64), v85);
									v176 = ld_u64(((cx.fp as u64 + 12560)) as *const u8, iota(0), 88);
									v177 = bsl_w(v174, v176, v175);
									{ let i = words1(iota(0)); stj_u64(v2, v177, |j| (((cx.fp as u64 + 12560)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v179 = fla(cx.fp as u64 + 21760, 16);
									v180 = (l64(v43)[first(&v2)] as u64);
									v182 = eq64(v43, splat64(v180 as u64));
									v183 = bic_r(v2, v182);
									v184 = any(&v183);
									if v184 {
										iaa0c83e6a1b9bb3d(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v43, splat64(v128 as u64));
										v187 = fla(cx.fp as u64 + 27648, 16);
										cpyb((cx.fp as u64 + 21760), (cx.fp as u64 + 27648), &v2, 16);
										break 'b25;
									} else {
										i47ec761f83fdb7d4(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v180, v128);
										v191 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 21760), iota(0), 16), [(v191 as u64); 16], &v2, 16);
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
										i98d4623904159fd1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v54, splat64(v140 as u64));
										v203 = fla(cx.fp as u64 + 27648, 16);
										cpyb((cx.fp as u64 + 22272), (cx.fp as u64 + 27648), &v2, 16);
										break 'b28;
									} else {
										iad5ca5f26ffb3204(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v196, v140);
										v207 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22272), iota(0), 16), [(v207 as u64); 16], &v2, 16);
										break 'b28;
									}
								}
								cpy(at((cx.fp as u64 + 12544).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 22272), iota(0), 16), &v2, 16);
								v214 = (((v29.wrapping_add(((v97.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
								v215 = (v214 & 65535u32);
								v216 = ld_u32(((cx.fp as u64 + 12624)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u32(v2, add_r(v216, splat(v215 as u32)), |j| (((cx.fp as u64 + 12624)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								v219 = (v120 as u64);
								v220 = (v127 as u64);
								v223 = (v220.wrapping_sub(((v123 as u64))).leading_zeros() as u64);
								v227 = v219.wrapping_mul(((64u32.wrapping_sub(((v223 as u32))) as u64)));
								v228 = ld_u64(((cx.fp as u64 + 12616)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u64(v2, add64(v228, splat64(v227 as u64)), |j| (((cx.fp as u64 + 12616)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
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
	cpyb((cx.fp as u64 + 23040), (cx.fp as u64 + 12544), &v2, 88);
	return ;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i575a6341427d8038(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = i2ca807deafb03f91(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `merge_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57768333b9a0598b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
	v35 = (((v15 as u64)) as *const u32).read_unaligned();
	v36 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v35);
	v37 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
	v38 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
	v40 = lda_u32(add64(v37, splat64(12u64 as u64)), v2);
	v42 = clt_r(v40, v38);
	v43 = bic_r(v2, v42);
	return bsl_r(v43, splat(0u32 as u32), v38);
}

/// `rr_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57d368e9ee64534f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla(cx.fp as u64 + 512, 24);
	zrob((cx.fp as u64 + 512), &v1, 24);
	v8 = lda_u64(a0, v1);
	{ let i = words1(iota(0)); stj_u64(v1, v8, |j| (((cx.fp as u64 + 512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla(cx.fp as u64 + 520, 24);
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = add64(a0, splat64(32u64 as u64));
	v14 = lda_u64(v11, v1);
	v15 = icbad7bfc3f5d8eaf(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64 + 520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 524, 24);
	v18 = lda_u64(v11, v1);
	v19 = lda_u64(v11, v1);
	v20 = i650b66d447d0b43b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64 + 524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 528, 24);
	{ let i = words1(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla(cx.fp as u64 + 1536, 24);
	cpyb((cx.fp as u64 + 1536), (cx.fp as u64 + 512), &v1, 24);
	return ;
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57f55c5ac1235cb6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = i66153341addc7f0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		i5609b9f54fee548a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_source_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5812ce3938cbd4a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v88: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v184: u64;
	let mut v185: u32;
	let mut v186: u32;
	let mut v188: u64;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v210: R<2>;
	v10 = k;
	v53 = (l64(a3)[first(&v10)] as u64);
	v55 = eq64(a3, splat64(v53 as u64));
	v56 = bic_r(v10, v55);
	v57 = any(&v56);
	if v57 {
		v59 = (cx.fp as u64 + 7936);
		v60 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v62 = (cx.fp as u64 + 41472);
		{ let f = [(v62 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v60 as u64) as *mut u8, 176); }
		{ let f = [(v60 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v59 as u64) as *mut u8, 176); }
		v65 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v10, v67);
		v69 = bic_r(v10, v68);
		v70 = any(&v69);
		if v70 {
			'b7: {
				v74 = (words1(v65)[first(&v69)] as u32);
				v75 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v69, a5, a3, v74);
				v77 = lda_u32(add64(a3, splat64(12u64 as u64)), v69);
				v82 = bsl_w(v69, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v65, v77), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v84 = lda_u32(add64(a3, splat64(16u64 as u64)), v69);
				v88 = bsl_w(v69, add64(splat64(a2 as u64), cat_w(mul_r(v65, v84), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v94 = mul64(cat_w(mul_r(v65, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v96 = bsl_w(v69, add64(splat64(a4 as u64), v94), splat64(a4 as u64));
				v98 = bsl_w(v69, add64(splat64(a5 as u64), v94), splat64(a5 as u64));
				v101 = add_r(mul_r(sub_r(splat(a27 as u32), v75), splat(16u32 as u32)), a28);
				v102 = lda_u32(a3, v69);
				v107 = lda_u32(add64(v96, mul64(cat_w(add_r(splat(0u32 as u32), v102), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v69);
				v108 = cge_r(v101, v107);
				v109 = v108;
				v110 = bic_r(v69, v109);
				v111 = any(&v110);
				if v111 {
					v115 = lda_u32(add64(v98, splat64(360u64 as u64)), v110);
					v116 = cne_r(v115, splat(0u32 as u32));
					v117 = v116;
					v118 = bic_r(v110, v117);
					v120 = lda_u32(add64(v98, splat64(364u64 as u64)), v118);
					v123 = bsl_r(v110, orr_r(v116, cne_r(v120, splat(0u32 as u32))), v108);
					v126 = v123;
					break 'b7;
				} else {
					v126 = v108;
					break 'b7;
				}
			}
			v127 = v126;
			v128 = and_r(v69, v127);
			v129 = orr_r(v68, v128);
			v130 = bic_r(v69, v129);
			v131 = any(&v130);
			if v131 {
				v134 = lda_u32(add64(v82, splat64(0u64 as u64)), v130);
				v135 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v59, v134);
				v137 = lda_u32(add64(v82, splat64(4u64 as u64)), v130);
				v138 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v59, v137);
				v139 = add64(v82, splat64(20u64 as u64));
				v140 = lda_u32(v139, v130);
				v141 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v59, v140);
				v142 = lda_u32(v88, v130);
				v143 = (words1(v142)[first(&v130)] as u32);
				v144 = i8d37d02e8d83fdbe(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v135, v141, v138, v101, v143, 1u32);
				v146 = ceq_r(v144, splat(4294967295u32 as u32));
				v147 = and_r(v130, v146);
				v148 = orr_r(v129, v147);
				v149 = bic_r(v130, v148);
				v150 = any(&v149);
				if v150 {
					'b14: {
						v153 = fla(cx.fp as u64 + 20736, 48);
						v154 = add64(v82, splat64(24u64 as u64));
						v155 = lda_u32(v154, v149);
						v156 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v149, v59, v155);
						v158 = lda_u32(add64(v82, splat64(64u64 as u64)), v149);
						v159 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v149, v59, v158);
						v161 = lda_u32(add64(v88, splat64(12u64 as u64)), v149);
						v163 = lda_u32(add64(v88, splat64(8u64 as u64)), v149);
						v164 = fla(cx.fp as u64 + 22272, 48);
						v165 = (l64(v156)[first(&v149)] as u64);
						v167 = eq64(v156, splat64(v165 as u64));
						v168 = bic_r(v149, v167);
						v169 = (l64(v159)[first(&v149)] as u64);
						v171 = eq64(v159, splat64(v169 as u64));
						v172 = bic_r(v149, v171);
						v173 = orr_r(v168, v172);
						v174 = any(&v173);
						if v174 {
							v177 = (l64(v82)[first(&v149)] as u64);
							v178 = (words1(v161)[first(&v149)] as u32);
							v179 = (words1(v163)[first(&v149)] as u32);
							ieaa6e73336e506e3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v149, v177, v156, v159, 8u32, v178, v179);
							v181 = fla(cx.fp as u64 + 27648, 48);
							cpyb((cx.fp as u64 + 22272), (cx.fp as u64 + 27648), &v149, 48);
							break 'b14;
						} else {
							v184 = (l64(v82)[first(&v149)] as u64);
							v185 = (words1(v161)[first(&v149)] as u32);
							v186 = (words1(v163)[first(&v149)] as u32);
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v149, v184, v165, v169, 8u32, v185, v186);
							v188 = (cx.fp as u64 + 27648);
							cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v188 as u64); 16], &v149, 48);
							break 'b14;
						}
					}
					cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22272), &v149, 48);
					v193 = lda_u32(add64(v82, splat64(8u64 as u64)), v149);
					v194 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v149, v59, v193);
					v196 = lda_u32(add64(v82, splat64(12u64 as u64)), v149);
					v197 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v149, v59, v196);
					v198 = lda_u32(v139, v149);
					v199 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v149, v59, v198);
					v200 = lda_u32(v154, v149);
					v201 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v149, v59, v200);
					v202 = i141e3da1aa851161(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v149, splat64(v59 as u64), v135, v194, v197, v199, v201, v153, v138, v101, v144, 1u32, splat64(0u64 as u64), splat(0u32 as u32));
					v204 = lda_u32(add64(v138, splat64(324u64 as u64)), v149);
					v210 = add64(v138, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v204, v101), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
					sta_u32(v210, v149, orr_r(splat(268435456u32 as u32), v202));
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
		i9d80e319fc6451f3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, a0, a1, a2, v53, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i581bc1eaafaa7363(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = ie080049b13d5c797(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `consolidate_xpasses_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i582d790bf250a520(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<2>;
	let mut v101: u64;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v112: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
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
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, a1, a2, true);
					v34 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v4, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v14, a1, a2, true);
					v38 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v4, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v4, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v4)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v4, v51);
				v53 = any(&v52);
				if v53 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v45, v47);
					v56 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v4, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v49, v47);
					v60 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v4, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v4, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 39424, 64);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v4, 64);
			v68 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v4);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v4, v72);
			v74 = any(&v73);
			if v74 {
				'b14: {
					v76 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v73, 64);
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
						i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v25);
						v97 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v73, 216);
						break 'b14;
					} else {
						ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v89);
						v101 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v101 as u64); 16], &v73, 216);
						break 'b14;
					}
				}
				'b17: {
					v104 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v105 = fla(cx.fp as u64 + 32000, 216);
					if v93 {
						i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v25);
						v108 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v73, 216);
						break 'b17;
					} else {
						ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v89);
						v112 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v112 as u64); 16], &v73, 216);
						break 'b17;
					}
				}
				v116 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v117 = add_r(v104, v116);
				cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v73, 64);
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
			v29 = i1625f917f4a4d69c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i587d812feee64ea5(cx: Cx, k: R<1>, a0: R<1>, a1: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v12: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words1(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v44, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
						v71 = orr_r(v66, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v71, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
					v92 = orr_r(v87, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v97 = orr_r(v92, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v97, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `room_of_room_of`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58b1f230da90e5f8(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v40: u64;
	let mut v47: i64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v73: u32;
	let mut v78: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: u64;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v134: R<1>;
	let mut v131: u32;
	let mut v132: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v135: bool;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v151: u32;
	let mut v145: i32;
	let mut v147: R<1>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v174: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v198: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v188: u64;
	let mut v189: u32;
	let mut v211: u32;
	let mut v208: R<1>;
	let mut v213: u64;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: u32;
	let mut v221: u32;
	let mut v228: u32;
	let mut v223: u32;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v268: u64;
	let mut v269: u64;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v275: u32;
	let mut v241: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v243: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v244: u32;
	let mut v262: R<1>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v47 = 0i64;
		v51 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v55 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v59 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v55 >= v59)) {
				return;
			} else {
				v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v69 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v64 >= v69)) {
					return;
				} else {
					v73 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v78 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v73 >= v78)) {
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
	v83 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v84 = iota(cx.lid0);
	v85 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v86 = (cx.fp as u64 + 16896);
	v87 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v9, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v89 = (cx.fp as u64 + 49664);
	{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v87 as u64) as *mut u8, 176); }
	{ let f = [(v87 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v86 as u64) as *mut u8, 176); }
	v92 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v13, v11, v83);
	if ((v92 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v96 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v13, v11, v92);
			v100 = v10.wrapping_add((((v92.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v106 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v107 = v12.wrapping_add(v106);
			v108 = v13.wrapping_add(v106);
			v109 = v83.wrapping_sub(v96);
			v111 = ceq_r(v84, splat(0u32 as u32));
			v112 = any(&v111);
			if v112 {
				'b17: {
					v114 = v40.wrapping_add(0u64);
					v119 = (((v107.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v120 = (v109 >= v119);
					if v120 {
						v134 = splat(if v120 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v131 = (((v108.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v132 = (v131 != 0u32);
							if v132 {
								v143 = splat(if v132 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v139 = (((v108.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v141 = bsl_r(v111, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
								v143 = v141;
								break 'b24;
							}
						}
						v145 = (words1(and_r(v143, splat(1)))[first(&v111)] as i32);
						v147 = bsl_r(v111, splat(if ((v145 != 0)) { u32::MAX } else { 0 }), splat(if v120 { u32::MAX } else { 0 }));
						v134 = v147;
						break 'b17;
					}
				}
				'b26: {
					v135 = (words1(v134)[first(&v111)] != 0);
					if v135 {
						v151 = 1u32;
						break 'b26;
					} else {
						v151 = 0u32;
						break 'b26;
					}
				}
				(((v114 as u64)) as *mut u32).write_unaligned(v151);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v125 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v126 = (v125 != 0u32);
		if v126 {
			return;
		} else {
			v156 = (((v100.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v157 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v86, v156);
			v159 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v86, v159);
			v162 = (((v100.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v86, v162);
			v165 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v86, v165);
			v168 = 0u32;
			'l25: loop {
				v169 = fla(cx.fp as u64 + 30208, 32);
				v171 = ((v168 as u64)).wrapping_mul(4u64);
				{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 30208).wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v174 = v168.wrapping_add(1u32);
				if ((v174 < 8u32)) {
					v168 = v174;
					continue 'l25;
				} else {
					v179 = (((v160.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v180 = (v179 as u32);
					(v182, v183, v184) = (v8, v84, splat64(v47 as u64));
					'l29: loop {
						'b34: {
							v185 = any(&v182);
							if v185 {
								v192 = clt_r(v183, splat(v180 as u32));
								v193 = and_r(v182, v192);
								v194 = any(&v193);
								if v194 {
									v198 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v183));
									v201 = ld_u64((0u64.wrapping_add((v160 as u64))) as *const u8, ix_on(v193, v198), 1);
									v202 = bsl_w(v193, v201, v184);
									i131691e626367d74(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v193, v157, (lo::<1, 2>(v202)), v169);
									if v194 {
										v208 = bsl_r(v193, add_r(v183, splat(v85 as u32)), v183);
										(v182, v183, v184) = (v193, v208, v202);
										continue 'l29;
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							} else {
								break 'b34;
							}
						}
						v188 = (((v163.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
						v189 = (v188 as u32);
						v211 = 0u32;
						'l37: loop {
							'b40: {
								v213 = ((v211 as u64)).wrapping_mul(4u64);
								v215 = ld_u32(((cx.fp as u64 + 30208).wrapping_add((v213 as u64))) as *const u8, iota(0), 32);
								v216 = and_r(v84, splat(15));
								v217 = R(core::array::from_fn(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-4))));
								v218 = v85.checked_div(16u32).unwrap_or(0);
								if ((v218 <= 1u32)) {
									v221 = { let v = words1(v215); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v228 = v221;
									break 'b40;
								} else {
									'b45: {
										v223 = { let v = words1(v215); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v225 = ceq_r(v216, splat(0u32 as u32));
										v226 = any(&v225);
										if v226 {
											{ let i = words1(v217); stj_u32(v225, splat(v223 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b45;
										} else {
											break 'b45;
										}
									}
									(v238, v239, v240) = (v8, v216, splat(0u32 as u32));
									'l47: loop {
										'b54: {
											v241 = any(&v238);
											if v241 {
												v248 = clt_r(v239, splat(v218 as u32));
												v249 = and_r(v238, v248);
												v250 = any(&v249);
												if v250 {
													v256 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v249, v239), 4);
													v258 = bsl_r(v249, add_r(v240, v256), v240);
													if v250 {
														v262 = bsl_r(v249, add_r(v239, splat(16u32 as u32)), v239);
														(v238, v239, v240) = (v249, v262, v258);
														continue 'l47;
													} else {
														v243 = v258;
														break 'b54;
													}
												} else {
													v243 = v240;
													break 'b54;
												}
											} else {
												v243 = v240;
												break 'b54;
											}
										}
										v244 = { let v = words1(v243); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v228 = v244;
										break 'b40;
									}
								}
							}
							'b46: {
								if v112 {
									v268 = v166.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v211)) as u64)));
									v269 = (v228 as u64);
									(((v268 as u64)) as *mut u64).write_unaligned(v269.wrapping_add(((v189 as u64))));
									break 'b46;
								} else {
									break 'b46;
								}
							}
							v275 = v211.wrapping_add(1u32);
							if ((v275 < 8u32)) {
								v211 = v275;
								continue 'l37;
							} else {
								return;
							}
						}
					}
				}
			}
		}
	}
}

/// `stats_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58e2c3bfe44824bb(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v60: u32;
	let mut v70: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v75: bool;
	let mut v77: u32;
	let mut v57: u64;
	v4 = k;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v22 = (cx.fp as u64 + 6912);
	v23 = v22.wrapping_add(40u64);
	v24 = (cx.fp as u64 + 16128);
	idcf40b6cf3cf8ee9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, a0, a1);
	v26 = (cx.fp as u64 + 50176);
	{ let f = [(v26 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v24 as u64) as *mut u8, 240); }
	{ let f = [(v24 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v23 as u64) as *mut u8, 240); }
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v22 as u64)) as *mut u32).write_unaligned(((v30 as u32)));
	v33 = (cx.fp as u64 + 6916);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	(((v33 as u64)) as *mut u32).write_unaligned(((v35 as u32)));
	v38 = (cx.fp as u64 + 6920);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(((v40 as u32)));
	v43 = (cx.fp as u64 + 6924);
	(((v43 as u64)) as *mut u32).write_unaligned(v21);
	v45 = (cx.fp as u64 + 6928);
	(((v45 as u64)) as *mut u32).write_unaligned(6u32);
	v47 = (cx.fp as u64 + 6932);
	(((v47 as u64)) as *mut u32).write_unaligned(2u32);
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = v22.wrapping_add(24u64);
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = v51.wrapping_add(v53);
			if ((v50 == 0u32)) {
				v60 = ib09c392eb358cae3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = (((v22.wrapping_add(v53) as u64)) as *const u32).read_unaligned();
				v68 = (((a1.wrapping_add(((v63.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			(((v54 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
			v75 = any(&v4);
			if v75 {
				v77 = v50.wrapping_add(1u32);
				if v75 {
					if ((v77 < 3u32)) {
						v50 = v77;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v57 = (cx.fp as u64 + 24064);
		{ let f = [(v22 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v57 as u64) as *mut u8, 280); }
		return ;
	}
}

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i593998e60b73115b(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<2>;
	let mut v101: u64;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v112: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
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
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, a1, a2, false);
					v34 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v4, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v14, a1, a2, false);
					v38 = fla(cx.fp as u64 + 58880, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v4, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v4, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v4)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v4, v51);
				v53 = any(&v52);
				if v53 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v45, v47);
					v56 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v4, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v49, v47);
					v60 = fla(cx.fp as u64 + 42496, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v4, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v4, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 39424, 64);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v4, 64);
			v68 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v4);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v4, v72);
			v74 = any(&v73);
			if v74 {
				'b14: {
					v76 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v73, 64);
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
						i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v25);
						v97 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v73, 216);
						break 'b14;
					} else {
						ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v89);
						v101 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v101 as u64); 16], &v73, 216);
						break 'b14;
					}
				}
				'b17: {
					v104 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v105 = fla(cx.fp as u64 + 32000, 216);
					if v93 {
						i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v25);
						v108 = fla(cx.fp as u64 + 54784, 216);
						cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v73, 216);
						break 'b17;
					} else {
						ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v73, v89);
						v112 = (cx.fp as u64 + 54784);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v112 as u64); 16], &v73, 216);
						break 'b17;
					}
				}
				v116 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v117 = add_r(v104, v116);
				cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v73, 64);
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
			v29 = i485c7e1a4c89ef4e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `house_probe_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i593b386be72698e3(cx: Cx) {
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
	i8b1cc80831ae645c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

