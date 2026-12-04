//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cc567cd429b4857(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v193: u32;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: u64;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: u64;
	let mut v245: u32;
	let mut v247: R<2>;
	let mut v250: u64;
	let mut v251: u32;
	let mut v253: u64;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v275: u32;
	let mut v276: u32;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v286: R<1>;
	let mut v290: R<1>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v303: R<1>;
	let mut v306: R<2>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v340: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v488: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v353: u32;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v400: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v361: R<1>;
	let mut v364: R<2>;
	let mut v408: bool;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v557: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v374: R<2>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v561: R<1>;
	let mut v567: R<1>;
	let mut v573: R<1>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v579: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v432: u32;
	let mut v433: R<2>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v410: R<1>;
	let mut v412: u32;
	let mut v414: R<2>;
	let mut v419: R<2>;
	let mut v420: i32;
	let mut v424: R<1>;
	let mut v449: bool;
	let mut v445: R<1>;
	let mut v586: R<2>;
	let mut v618: R<1>;
	let mut v619: R<2>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v440: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v602: R<1>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v606: R<1>;
	let mut v624: bool;
	let mut v469: u32;
	let mut v470: R<2>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v451: R<1>;
	let mut v454: R<2>;
	let mut v612: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v477: R<1>;
	let mut v636: u32;
	let mut v637: R<2>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v644: R<1>;
	let mut v647: u32;
	let mut v648: u32;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v662: R<1>;
	let mut v668: R<1>;
	let mut v670: R<2>;
	let mut v675: R<2>;
	let mut v676: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v682: R<1>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v699: R<1>;
	let mut v700: R<2>;
	let mut v701: R<1>;
	let mut v702: R<2>;
	let mut v704: R<1>;
	v13 = k;
	v43 = 0u32;
	v72 = (l64(a3)[first(&v13)] as u64);
	v74 = eq64(a3, splat64(v72 as u64));
	v75 = bic_r(v13, v74);
	v76 = any(&v75);
	if v76 {
		v78 = (cx.fp as u64 + 7936);
		v79 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v81 = (cx.fp as u64 + 49664);
		{ let f = [(v81 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v79 as u64) as *mut u8, 176); }
		{ let f = [(v79 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v78 as u64) as *mut u8, 176); }
		v84 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
		v86 = ceq_r(v84, splat(4294967295u32 as u32));
		v87 = and_r(v13, v86);
		v88 = bic_r(v13, v87);
		v89 = any(&v88);
		if v89 {
			'b7: {
				v93 = (words1(v84)[first(&v88)] as u32);
				v94 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v88, a5, a3, v93);
				v96 = lda_u32(add64(a3, splat64(12u64 as u64)), v88);
				v101 = bsl_w(v88, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v84, v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v103 = lda_u32(add64(a3, splat64(16u64 as u64)), v88);
				v107 = bsl_w(v88, add64(splat64(a2 as u64), cat_w(mul_r(v84, v103), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v113 = mul64(cat_w(mul_r(v84, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v115 = bsl_w(v88, add64(splat64(a4 as u64), v113), splat64(a4 as u64));
				v117 = bsl_w(v88, add64(splat64(a5 as u64), v113), splat64(a5 as u64));
				v120 = add_r(mul_r(sub_r(splat(a27 as u32), v94), splat(16u32 as u32)), a28);
				v121 = lda_u32(a3, v88);
				v126 = lda_u32(add64(v115, mul64(cat_w(add_r(splat(0u32 as u32), v121), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v88);
				v127 = cge_r(v120, v126);
				v128 = v127;
				v129 = bic_r(v88, v128);
				v130 = any(&v129);
				if v130 {
					v134 = lda_u32(add64(v117, splat64(360u64 as u64)), v129);
					v135 = cne_r(v134, splat(0u32 as u32));
					v136 = v135;
					v137 = bic_r(v129, v136);
					v139 = lda_u32(add64(v117, splat64(364u64 as u64)), v137);
					v142 = bsl_r(v129, orr_r(v135, cne_r(v139, splat(0u32 as u32))), v127);
					v145 = v142;
					break 'b7;
				} else {
					v145 = v127;
					break 'b7;
				}
			}
			v146 = v145;
			v147 = and_r(v88, v146);
			v148 = orr_r(v87, v147);
			v149 = bic_r(v88, v148);
			v150 = any(&v149);
			if v150 {
				v153 = lda_u32(add64(v101, splat64(0u64 as u64)), v149);
				v154 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v153);
				v156 = lda_u32(add64(v101, splat64(8u64 as u64)), v149);
				v157 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v156);
				v159 = lda_u32(add64(v101, splat64(12u64 as u64)), v149);
				v160 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v159);
				v162 = lda_u32(add64(v101, splat64(52u64 as u64)), v149);
				v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v162);
				v165 = lda_u32(add64(v101, splat64(4u64 as u64)), v149);
				v166 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v165);
				v168 = lda_u32(add64(v101, splat64(16u64 as u64)), v149);
				v169 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v168);
				v170 = add64(v166, splat64(324u64 as u64));
				v171 = lda_u32(v170, v149);
				v178 = lda_u32(add64(v166, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v171, v120), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v149);
				v181 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v178.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v182 = and_r(v149, v181);
				v183 = orr_r(v148, v182);
				v184 = bic_r(v149, v183);
				v185 = any(&v184);
				if v185 {
					v188 = lda_u32(v107, v184);
					v190 = lda_u32(add64(v107, splat64(12u64 as u64)), v184);
					v191 = (words1(v188)[first(&v184)] as u32);
					v192 = i2ddfa4a96a44dd98(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v184, v154, v163, v166, v120, v191);
					v193 = (words1(v190)[first(&v184)] as u32);
					v194 = ie094f5493c6b5387(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v184, v154, v163, v166, v120, v191, v193);
					v195 = cne_r(v194, splat(4294967295u32 as u32));
					v197 = and_r(v195, cne_r(v194, splat(4294967294u32 as u32)));
					v199 = and_r(v197, cne_r(v194, splat(4294967293u32 as u32)));
					v203 = ceq_r(and_r(v199, cne_r(v194, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v204 = and_r(v184, v203);
					v205 = orr_r(v183, v204);
					v206 = bic_r(v184, v205);
					v207 = any(&v206);
					if v207 {
						'b16: {
							v210 = lda_u32(v170, v206);
							v217 = lda_u32(add64(v166, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v210, v120), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v206);
							v218 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v154, v217, v188);
							v219 = and_r(v178, splat(268435455u32 as u32));
							v223 = lda_u32(add64(v154, cat_w(add_r(v218, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v206);
							v224 = fla(cx.fp as u64 + 23552, 48);
							v225 = add64(v101, splat64(56u64 as u64));
							v226 = lda_u32(v225, v206);
							v227 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v78, v226);
							v228 = add64(v101, splat64(60u64 as u64));
							v229 = lda_u32(v228, v206);
							v230 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v78, v229);
							v231 = fla(cx.fp as u64 + 25088, 48);
							v232 = (l64(v227)[first(&v206)] as u64);
							v234 = eq64(v227, splat64(v232 as u64));
							v235 = bic_r(v206, v234);
							v236 = (l64(v230)[first(&v206)] as u64);
							v238 = eq64(v230, splat64(v236 as u64));
							v239 = bic_r(v206, v238);
							v240 = orr_r(v235, v239);
							v241 = any(&v240);
							if v241 {
								v244 = (l64(v101)[first(&v206)] as u64);
								v245 = (words1(v190)[first(&v206)] as u32);
								ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v244, v227, v230, 5u32, v245, 2u32);
								v247 = fla(cx.fp as u64 + 35840, 48);
								cpy(at((cx.fp as u64 + 25088), iota(0), 48), at((cx.fp as u64 + 35840), iota(0), 48), &v206, 48);
								break 'b16;
							} else {
								v250 = (l64(v101)[first(&v206)] as u64);
								v251 = (words1(v190)[first(&v206)] as u32);
								i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v250, v232, v236, 5u32, v251, 2u32);
								v253 = (cx.fp as u64 + 35840);
								cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v253 as u64); 16], &v206, 48);
								break 'b16;
							}
						}
						'b21: {
							cpy(at((cx.fp as u64 + 23552), iota(0), 48), at((cx.fp as u64 + 25088), iota(0), 48), &v206, 48);
							v258 = add_r(mul_r(v190, splat(8u32 as u32)), v194);
							v260 = lda_u32(add64(v163, splat64(324u64 as u64)), v206);
							v266 = lda_u32(add64(v163, cat_w(add_r(add_r(v260, mul_r(splat(128u32 as u32), v258)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v206);
							v267 = cne_r(v266, splat(0u32 as u32));
							v268 = (words1(v188)[first(&v206)] as u32);
							v269 = i1fcf6e40e7fdb46c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v154, v163, v166, v120, v268);
							v271 = cne_r(v269, splat(4294967295u32 as u32));
							v272 = and_r(v206, v271);
							v273 = any(&v272);
							if v273 {
								v275 = (words1(v188)[first(&v272)] as u32);
								v276 = (words1(v190)[first(&v272)] as u32);
								v277 = i6199b835674888e8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v272, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v169, v120, v275, v276);
								v279 = ceq_r(v277, splat(4294967295u32 as u32));
								v280 = and_r(v272, v279);
								v281 = orr_r(v205, v280);
								v282 = bic_r(v272, v281);
								v283 = any(&v282);
								if v283 {
									'b27: {
										v290 = mul_r(splat(4u32 as u32), v277);
										v296 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v290, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v282);
										v297 = cat_w(v296, R([vdupq_n_u32(0); 1]));
										v303 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v290, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v282);
										v306 = add64(v297, sx64(v303));
										v307 = cne_r(v219, splat(268435455u32 as u32));
										v310 = and_r(v307, cne_r(v219, splat(268435454u32 as u32)));
										v311 = and_r(v282, v310);
										v312 = any(&v311);
										if v312 {
											v319 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(5u32 as u32), v194), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v311);
											v320 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v311, v78, v319);
											(v338, v339) = (v311, splat(0u32 as u32));
											'l26: loop {
												'b38: {
													v340 = any(&v338);
													if v340 {
														v348 = clt_r(v339, v223);
														v349 = and_r(v338, v348);
														v350 = any(&v349);
														if v350 {
															v353 = (words1(v339)[first(&v349)] as u32);
															v354 = if572f8094be82abe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v349, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v353);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v349, v320, v219, v339, v354);
															v356 = bic_r(v349, v281);
															v357 = any(&v356);
															if v357 {
																v361 = bsl_r(v356, add_r(v339, splat(1u32 as u32)), v339);
																(v338, v339) = (v356, v361);
																continue 'l26;
															} else {
																break 'b38;
															}
														} else {
															break 'b38;
														}
													} else {
														break 'b38;
													}
												}
												'b50: {
													v342 = bic_r(v311, v281);
													v343 = v267;
													v344 = and_r(v342, v343);
													v345 = any(&v344);
													if v345 {
														v364 = ie5424634020831ec(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v344, splat64(v78 as u64), v154, v163, v224, v166, v120);
														i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v344, v320, v219, v223, v364);
														break 'b50;
													} else {
														break 'b50;
													}
												}
												v369 = eq64(v297, splat64((0i64 as i64) as u64));
												v370 = bic_r(v342, v369);
												v372 = bsl_r(v370, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v374 = lda_u64(add64(v320, splat64(600u64 as u64)), v342);
												v379 = add64(v320, add64(v374, cat_w(mul_r(splat(4u32 as u32), v219), R([vdupq_n_u32(0); 1]))));
												v380 = v372;
												sta_u32(v379, v342, v380);
												ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v342, v320, v219, v380);
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
									v328 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v290, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v282);
									v329 = eq64(v297, v306);
									v332 = orr_r(v329, ceq_r(v328, splat(268435455u32 as u32)));
									v333 = and_r(v282, v332);
									v334 = orr_r(v281, v333);
									v335 = bic_r(v282, v334);
									v336 = any(&v335);
									if v336 {
										'b47: {
											v384 = (words1(v188)[first(&v335)] as u32);
											v385 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v335, v154, v163, v166, v120, v384);
											v390 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(5u32 as u32), v385), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v335);
											v391 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v335, v78, v390);
											v393 = lt64s(splat64((0i64 as i64) as u64), v297);
											v394 = and_r(v335, v393);
											v395 = any(&v394);
											if v395 {
												(v406, v407) = (v394, splat(0u32 as u32));
												'l46: loop {
													'b60: {
														v408 = any(&v406);
														if v408 {
															v427 = clt_r(v407, v223);
															v428 = and_r(v406, v427);
															v429 = any(&v428);
															if v429 {
																v432 = (words1(v407)[first(&v428)] as u32);
																v433 = if572f8094be82abe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v428, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v432);
																i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v428, v391, v328, v407, v433);
																v435 = bic_r(v428, v334);
																v436 = any(&v435);
																if v436 {
																	v440 = bsl_r(v435, add_r(v407, splat(1u32 as u32)), v407);
																	(v406, v407) = (v435, v440);
																	continue 'l46;
																} else {
																	break 'b60;
																}
															} else {
																break 'b60;
															}
														} else {
															break 'b60;
														}
													}
													v410 = bic_r(v394, v334);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v410, v391, v328, v223, v297);
													v412 = ((-1i64 as i32) as u32);
													v414 = lda_u64(add64(v391, splat64(600u64 as u64)), v410);
													v419 = add64(v391, add64(v414, cat_w(mul_r(splat(4u32 as u32), v328), R([vdupq_n_u32(0); 1]))));
													v420 = (v412 as i32);
													sta_u32(v419, v410, splat(v420 as u32));
													ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v410, v391, v328, splat(v420 as u32));
													v424 = bsl_r(v410, add_r(v328, splat(1u32 as u32)), v328);
													v400 = v424;
													break 'b47;
												}
											} else {
												v400 = v328;
												break 'b47;
											}
										}
										'b62: {
											v402 = lt64s(splat64((0i64 as i64) as u64), v306);
											v403 = and_r(v335, v402);
											v404 = any(&v403);
											if v404 {
												(v447, v448) = (v403, splat(0u32 as u32));
												'l61: loop {
													'b75: {
														v449 = any(&v447);
														if v449 {
															v464 = clt_r(v448, v223);
															v465 = and_r(v447, v464);
															v466 = any(&v465);
															if v466 {
																v469 = (words1(v448)[first(&v465)] as u32);
																v470 = if572f8094be82abe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v465, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v469);
																i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v465, v391, v400, v448, v470);
																v472 = bic_r(v465, v334);
																v473 = any(&v472);
																if v473 {
																	v477 = bsl_r(v472, add_r(v448, splat(1u32 as u32)), v448);
																	(v447, v448) = (v472, v477);
																	continue 'l61;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v451 = bic_r(v403, v334);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v451, v391, v400, v223, v306);
													v454 = lda_u64(add64(v391, splat64(600u64 as u64)), v451);
													sta_u32(add64(v391, add64(v454, cat_w(mul_r(splat(4u32 as u32), v400), R([vdupq_n_u32(0); 1])))), v451, splat((1i64 as i32) as u32));
													ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v451, v391, v400, splat((1i64 as i32) as u32));
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										v445 = orr_r(v334, v335);
										v286 = v445;
										break 'b21;
									} else {
										v286 = v334;
										break 'b21;
									}
								} else {
									v286 = v281;
									break 'b21;
								}
							} else {
								v286 = v205;
								break 'b21;
							}
						}
						v287 = bic_r(v206, v286);
						v288 = any(&v287);
						if v288 {
							v481 = ceq_r(v219, splat(268435455u32 as u32));
							v482 = and_r(v287, v481);
							v483 = orr_r(v286, v482);
							v484 = bic_r(v287, v483);
							v485 = any(&v484);
							if v485 {
								'b41: {
									v488 = lda_u32(v170, v484);
									v495 = lda_u32(add64(v166, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v488, v120), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v484);
									v497 = v495;
									v498 = v267;
									v499 = and_r(v484, v498);
									v500 = fla(cx.fp as u64 + 23584, 48);
									v501 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
									v503 = and_r(v267, cne_r(v501, splat(0u32 as u32)));
									v504 = v503;
									v505 = and_r(v484, v504);
									v506 = any(&v505);
									if v506 {
										v509 = fla(cx.fp as u64 + 27392, 128);
										v510 = ibd94dc08f047ef42(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v505, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v509);
										break 'b41;
									} else {
										break 'b41;
									}
								}
								'b57: {
									v513 = v497;
									v515 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v513.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v516 = and_r(v484, v515);
									v517 = any(&v516);
									if v517 {
										'b63: {
											v519 = lda_u32(v225, v516);
											v520 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v516, v78, v519);
											v521 = i6445761c6da8446d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v516, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v192);
											v522 = mul_r(splat(8u32 as u32), v219);
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, v192);
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, v521);
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(0u32 as u32));
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(268435455u32 as u32));
											v551 = add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
											v552 = and_r(v516, v504);
											v553 = bic_r(v516, v504);
											v554 = any(&v552);
											if v554 {
												v561 = mul_r(splat(8u32 as u32), v192);
												v567 = lda_u32(add64(v163, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v561, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v552);
												v573 = lda_u32(add64(v163, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v561, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v552);
												v575 = i1f380180fbffb6b4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v552, v78, v567, v521, sub_r(v573, splat(1u32 as u32)));
												v576 = lo::<1, 2>(v575);
												v579 = v576;
												break 'b63;
											} else {
												v579 = splat(v43 as u32);
												break 'b63;
											}
										}
										'b76: {
											sta_u32(v551, v516, bsl_r(v553, splat(0u32 as u32), v579));
											v586 = add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
											sta_u32(v586, v516, bsl_r(v553, splat(0u32 as u32), splat(1u32 as u32)));
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(0u32 as u32));
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(0u32 as u32));
											if v554 {
												v602 = lda_u32(v228, v552);
												v603 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v552, v78, v602);
												v604 = fla(cx.fp as u64 + 27392, 128);
												v606 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												i01829e4475cdcba1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v552, splat64(v78 as u64), v163, v224, v603, v194, v604, v223, splat(if false { u32::MAX } else { 0 }), orr_r(v606, add_r(v219, splat(1u32 as u32))));
												break 'b76;
											} else {
												break 'b76;
											}
										}
										v612 = orr_r(v483, v516);
										v557 = v612;
										break 'b57;
									} else {
										v557 = v483;
										break 'b57;
									}
								}
								v558 = bic_r(v484, v557);
								v559 = any(&v558);
								if v559 {
									v618 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(5u32 as u32), v194), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v558);
									v619 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v558, v78, v618);
									(v622, v623) = (v558, splat(0u32 as u32));
									'l72: loop {
										'b83: {
											v624 = any(&v622);
											if v624 {
												v631 = clt_r(v623, v223);
												v632 = and_r(v622, v631);
												v633 = any(&v632);
												if v633 {
													v636 = (words1(v623)[first(&v632)] as u32);
													v637 = if572f8094be82abe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v632, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v636);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v632, v619, v219, v623, v637);
													v639 = bic_r(v632, v557);
													v640 = any(&v639);
													if v640 {
														v644 = bsl_r(v639, add_r(v623, splat(1u32 as u32)), v623);
														(v622, v623) = (v639, v644);
														continue 'l72;
													} else {
														break 'b83;
													}
												} else {
													break 'b83;
												}
											} else {
												break 'b83;
											}
										}
										'b88: {
											v626 = and_r(v558, v498);
											v627 = bic_r(v558, v498);
											v628 = any(&v626);
											if v628 {
												v647 = (words1(v188)[first(&v626)] as u32);
												v648 = (words1(v190)[first(&v626)] as u32);
												v649 = i86f2dd5ef38c4d1e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v154, v163, v166, v120, v647, v648);
												v650 = i12f4d3a5b132f243(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v169, v120, v218, v649, v647, v648);
												v653 = v650;
												break 'b88;
											} else {
												v653 = splat(v43 as u32);
												break 'b88;
											}
										}
										'b91: {
											v654 = bsl_r(v627, splat(4294967295u32 as u32), v653);
											if v628 {
												v662 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v654), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v626);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v619, v219, v223, cat_w(sub_r(splat(4294967295u32 as u32), v662), R([vdupq_n_u32(0); 1])));
												break 'b91;
											} else {
												break 'b91;
											}
										}
										'b94: {
											v668 = v513;
											v670 = lda_u64(add64(v619, splat64(600u64 as u64)), v558);
											v675 = add64(v619, add64(v670, cat_w(mul_r(splat(4u32 as u32), v219), R([vdupq_n_u32(0); 1]))));
											v676 = v668;
											sta_u32(v675, v558, v676);
											ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v558, v619, v219, v676);
											v679 = and_r(v558, v504);
											v680 = any(&v679);
											if v680 {
												v682 = lda_u32(v228, v679);
												v683 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, v78, v682);
												v684 = fla(cx.fp as u64 + 27392, 128);
												v685 = i6445761c6da8446d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v192);
												v686 = cne_r(v685, splat(4294967295u32 as u32));
												v687 = R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												i01829e4475cdcba1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, splat64(v78 as u64), v163, v224, v683, v194, v684, v223, v686, orr_r(v687, add_r(v219, splat(1u32 as u32))));
												break 'b94;
											} else {
												break 'b94;
											}
										}
										v695 = and_r(v503, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v513.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v696 = and_r(v558, v695);
										v697 = any(&v696);
										if v697 {
											v699 = lda_u32(v228, v696);
											v700 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v696, v78, v699);
											v701 = lda_u32(v225, v696);
											v702 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v696, v78, v701);
											v704 = lda_u32(add64(v702, splat64(360u64 as u64)), v696);
											ib5bd39bcad519a13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v696, v700, v704, v194, v619, v219);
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
			return ;
		}
	} else {
		i392bb80d9fadb077(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v72, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `ix_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cd379087c5c0550(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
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
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0)] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, a4, a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, a4);
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = i390f15a40f846142(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		i98f89e769b8bd498(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d2186338e1bce36(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v14 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v17 = ceq_r(cne_r(and_r(v14, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v18 = v17;
			v19 = and_r(v0, v18);
			v20 = any(&v19);
			if v20 {
				v26 = add64(a0, splat64(8u64 as u64));
				v27 = lda_u64(v26, v19);
				v28 = add64(a0, splat64(32u64 as u64));
				v29 = lda_u64(v26, v19);
				v30 = i31dec7980899cff0(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v19, v27, v28, v29, a1);
				v32 = bsl_r(v19, ceq_r(v30, splat(4294967295u32 as u32)), v17);
				v24 = v32;
				break 'b5;
			} else {
				v24 = v17;
				break 'b5;
			}
		} else {
			v22 = i0adc6766d9ac3308(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `wave_filter_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d25e28ef162e7fb(cx: Cx) {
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
	ifcd83138a55a60e9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d672b0ec0c60407(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v167 = ib72fd280115b3614(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
		iad0264dad752c299(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `same_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d97610481e03b40(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<2>, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v58: R<1>;
	'b4: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, splat(a5 as u32));
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v46 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v42, a0, splat(a1 as u32), a2, v30);
							v47 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v42, a3, a4, v30);
							v49 = ne64(v46, v47);
							v50 = and_r(v42, v49);
							v51 = bsl_r(v50, splat(if false { u32::MAX } else { 0 }), v31);
							v52 = orr_r(v32, v50);
							v53 = bic_r(v42, v52);
							v54 = any(&v53);
							if v54 {
								v58 = bsl_r(v53, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v53, v58, v51, v52);
								continue 'l3;
							} else {
								(v35, v36) = (v52, v51);
								break 'b9;
							}
						} else {
							(v35, v36) = (v32, v31);
							break 'b9;
						}
					} else {
						(v35, v36) = (v32, v31);
						break 'b9;
					}
				}
				v37 = bic_r(v2, v35);
				v38 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = i1c25f204eba4d1d7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4, a5);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `cands_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7da518f62a53f11b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v99: R<2>;
	v0 = k;
	v4 = 0u32;
	v7 = fla(cx.fp as u64 + 5888, 24);
	v8 = lda_u32(a1, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v8, |j| (((cx.fp as u64 + 5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla(cx.fp as u64 + 5892, 24);
	v11 = add64(a1, splat64(4u64 as u64));
	v12 = lda_u32(v11, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v12, |j| (((cx.fp as u64 + 5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 5896, 24);
	v15 = lda_u32(a1, v0);
	v16 = i806f05a96d054f16(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v15);
	{ let i = words1(iota(0)); stj_u32(v0, v16, |j| (((cx.fp as u64 + 5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 5900, 24);
	v19 = lda_u32(v11, v0);
	v20 = i806f05a96d054f16(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v19);
	{ let i = words1(iota(0)); stj_u32(v0, v20, |j| (((cx.fp as u64 + 5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = lda_u32(v11, v0);
	(v24, v25, v26) = (v0, v22, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v45 = cne_r(v25, splat(4294967295u32 as u32));
				v46 = v45;
				v47 = and_r(v24, v46);
				v48 = lda_u32(a1, v47);
				v51 = and_r(v45, cne_r(v25, v48));
				v52 = and_r(v24, v51);
				v53 = any(&v52);
				if v53 {
					'b11: {
						v56 = fla(cx.fp as u64 + 7168, 80);
						v57 = fla(cx.fp as u64 + 9728, 80);
						v58 = (l64(a0)[first(&v52)] as u64);
						v60 = eq64(a0, splat64(v58 as u64));
						v61 = bic_r(v52, v60);
						v62 = any(&v61);
						if v62 {
							i410364107f662e32(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, a0, v25);
							v66 = fla(cx.fp as u64 + 22016, 80);
							cpy(at((cx.fp as u64 + 9728), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v52, 80);
							break 'b11;
						} else {
							i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v58, v25);
							v70 = fla(cx.fp as u64 + 22016, 80);
							cpy(at((cx.fp as u64 + 9728), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v52, 80);
							break 'b11;
						}
					}
					cpy(at((cx.fp as u64 + 7168), iota(0), 80), at((cx.fp as u64 + 9728), iota(0), 80), &v52, 80);
					v74 = if7c1dd5b07e0a47f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v56);
					v76 = bsl_r(v52, add_r(v26, v74), v26);
					v77 = fla(cx.fp as u64 + 7220, 80);
					v78 = ld_u32(((cx.fp as u64 + 7220)) as *const u8, iota(0), 80);
					v79 = bsl_r(v52, v78, v25);
					(v24, v25, v26) = (v52, v79, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v29 = fla(cx.fp as u64 + 5908, 24);
			v30 = lda_u32(a1, v0);
			v31 = ceq_r(v30, splat(4294967295u32 as u32));
			v32 = v31;
			v33 = bic_r(v0, v32);
			v34 = lda_u32(a1, v33);
			{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v31, cne_r(v25, v34)), splat(1)), |j| (((cx.fp as u64 + 5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v38 = fla(cx.fp as u64 + 5904, 24);
			v39 = cne_r(ld_u8(((cx.fp as u64 + 5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v40 = v39;
			v41 = and_r(v0, v40);
			v42 = bic_r(v0, v40);
			v43 = any(&v41);
			if v43 {
				v81 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v82 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v84 = cgt_r(v81, v82);
				v85 = and_r(v41, v84);
				v86 = bic_r(v41, v84);
				v87 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v88 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v89 = bsl_r(v86, v88, v87);
				v92 = v89;
				break 'b12;
			} else {
				v92 = splat(v4 as u32);
				break 'b12;
			}
		}
		v93 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
		v94 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v42, add_r(sub_r(v93, v94), v26), v92), |j| (((cx.fp as u64 + 5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 12288, 24);
		cpy(at((cx.fp as u64 + 12288), iota(0), 24), at((cx.fp as u64 + 5888), iota(0), 24), &v0, 24);
		return ;
	}
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ddb66b3a2c6dcbd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e11ade57398bf13(cx: Cx) {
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
	id80ce032b2eefbda(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ord_a0`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e6da63c492acce0(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e9a1fe775a52a1f(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ec909a554eba8e1(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v18: u32;
	let mut v30: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 1]);
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla(cx.fp as u64 + 7936, 352);
			v23 = fla(cx.fp as u64 + 19200, 352);
			icdc67787e3ed456a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = fla(cx.fp as u64 + 60928, 352);
			cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v0, 352);
			cpy(at((cx.fp as u64 + 7936), iota(0), 352), at((cx.fp as u64 + 19200), iota(0), 352), &v0, 352);
			v28 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v45, a0, v18, v33, 2u32);
								v50 = eq64(v49, splat64(a3 as u64));
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v52, a0, v18, v33, 3u32);
									v58 = bsl_r(v52, eq64(v56, splat64(a4 as u64)), v50);
									v61 = v58;
									break 'b12;
								} else {
									v61 = v50;
									break 'b12;
								}
							}
							'b15: {
								v62 = v61;
								v63 = and_r(v45, v62);
								v64 = any(&v63);
								if v64 {
									v66 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v63, a0, v18, v33, 4u32);
									v69 = bsl_r(v63, eq64(v66, cat_w(a5, R([vdupq_n_u32(0); 1]))), v61);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v61;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v45, v73);
								v75 = any(&v74);
								if v75 {
									v77 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v74, a0, v18, v33, 5u32);
									v79 = bsl_r(v74, (lo::<1, 2>(v77)), v34);
									v80 = orr_r(v35, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v35, v34);
									break 'b18;
								}
							}
							v85 = bic_r(v45, v83);
							v86 = any(&v85);
							if v86 {
								v88 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v85, v22);
								v89 = bsl_r(v85, v88, v33);
								(v32, v33, v34, v35) = (v85, v89, v84, v83);
								continue 'l4;
							} else {
								(v38, v39) = (v83, v84);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v0, v38);
				v41 = bsl_r(v40, splat(4294967295u32 as u32), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `semi_change_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ee7e9065d96ec95(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v110: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v187: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v220: R<1>;
	let mut v221: R<2>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v288: R<1>;
	let mut v289: R<2>;
	let mut v292: R<1>;
	let mut v293: R<2>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v304: R<1>;
	let mut v305: R<2>;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v316: R<1>;
	let mut v317: R<2>;
	let mut v320: R<1>;
	let mut v321: R<2>;
	let mut v324: R<1>;
	let mut v325: R<2>;
	let mut v326: u64;
	let mut v327: R<1>;
	let mut v328: R<2>;
	let mut v330: R<2>;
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v84 = (cx.fp as u64 + 37376);
		{ let f = [(v84 as u64); 16]; core::ptr::copy(f[first(&v36)] as *const u8, (v82 as u64) as *mut u8, 176); }
		{ let f = [(v82 as u64); 16]; core::ptr::copy(f[first(&v36)] as *const u8, (v81 as u64) as *mut u8, 176); }
		v87 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
		v89 = ceq_r(v87, splat(4294967295u32 as u32));
		v90 = and_r(v36, v89);
		v91 = bic_r(v36, v90);
		v92 = any(&v91);
		if v92 {
			'b7: {
				v96 = (words1(v87)[first(&v91)] as u32);
				v97 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v91, a5, a3, v96);
				v99 = lda_u32(add64(a3, splat64(12u64 as u64)), v91);
				v104 = bsl_w(v91, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v87, v99), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v106 = lda_u32(add64(a3, splat64(16u64 as u64)), v91);
				v110 = bsl_w(v91, add64(splat64(a2 as u64), cat_w(mul_r(v87, v106), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v116 = mul64(cat_w(mul_r(v87, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v118 = bsl_w(v91, add64(splat64(a4 as u64), v116), splat64(a4 as u64));
				v120 = bsl_w(v91, add64(splat64(a5 as u64), v116), splat64(a5 as u64));
				v123 = add_r(mul_r(sub_r(splat(a27 as u32), v97), splat(16u32 as u32)), a28);
				v124 = lda_u32(a3, v91);
				v129 = lda_u32(add64(v118, mul64(cat_w(add_r(splat(0u32 as u32), v124), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v91);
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
					v160 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v161 = and_r(v152, v160);
					v162 = any(&v161);
					if v162 {
						v165 = add64(v104, splat64(8u64 as u64));
						v166 = lda_u32(v165, v161);
						v167 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, v166);
						v169 = lda_u64(add64(v110, splat64(8u64 as u64)), v161);
						v171 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, (lo::<1, 2>(v169)));
						v172 = (l64(v167)[first(&v161)] as u64);
						v173 = (l64(v171)[first(&v161)] as u64);
						ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v172, v173);
						v175 = lda_u32(v165, v161);
						v176 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, v175);
						v177 = (((v81 as u64)) as *const u64).read_unaligned();
						v178 = lda_u32(v165, v161);
						v179 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v177, v178);
						v181 = lda_u64(add64(v179, splat64(24u64 as u64)), v161);
						v182 = (l64(v176)[first(&v161)] as u64);
						v183 = (l64(v181)[first(&v161)] as u64);
						i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v182, v183);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v187 = lda_u32(v155, v152);
				v191 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v187.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v192 = and_r(v152, v191);
				v193 = any(&v192);
				if v193 {
					v195 = add64(v104, splat64(16u64 as u64));
					v196 = lda_u32(v195, v192);
					v197 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v196);
					sta_u32(add64(v197, splat64(344u64 as u64)), v192, splat(1u32 as u32));
					v200 = lda_u32(v195, v192);
					v201 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v200);
					sta_u32(add64(v201, splat64(348u64 as u64)), v192, splat(0u32 as u32));
					v204 = lda_u32(v195, v192);
					v205 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v204);
					sta_u32(add64(v205, splat64(352u64 as u64)), v192, splat(0u32 as u32));
					v208 = lda_u32(v195, v192);
					v209 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v208);
					sta_u32(add64(v209, splat64(356u64 as u64)), v192, splat(0u32 as u32));
					v212 = lda_u32(v195, v192);
					v213 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v212);
					sta_u32(add64(v213, splat64(360u64 as u64)), v192, splat(0u32 as u32));
					v216 = lda_u32(v195, v192);
					v217 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v216);
					sta_u32(add64(v217, splat64(364u64 as u64)), v192, splat(0u32 as u32));
					v220 = lda_u32(v195, v192);
					v221 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v220);
					sta_u32(add64(v221, splat64(368u64 as u64)), v192, splat(0u32 as u32));
					v224 = lda_u32(v195, v192);
					v225 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v224);
					sta_u32(add64(v225, splat64(372u64 as u64)), v192, splat(0u32 as u32));
					v228 = lda_u32(v195, v192);
					v229 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v228);
					sta_u32(add64(v229, splat64(376u64 as u64)), v192, splat(0u32 as u32));
					v232 = lda_u32(v195, v192);
					v233 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v232);
					sta_u32(add64(v233, splat64(380u64 as u64)), v192, splat(0u32 as u32));
					v236 = lda_u32(v195, v192);
					v237 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v236);
					sta_u32(add64(v237, splat64(384u64 as u64)), v192, splat(0u32 as u32));
					v240 = lda_u32(v195, v192);
					v241 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v240);
					sta_u32(add64(v241, splat64(388u64 as u64)), v192, splat(0u32 as u32));
					v244 = lda_u32(v195, v192);
					v245 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v244);
					sta_u32(add64(v245, splat64(392u64 as u64)), v192, splat(0u32 as u32));
					v248 = lda_u32(v195, v192);
					v249 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v248);
					sta_u32(add64(v249, splat64(396u64 as u64)), v192, splat(0u32 as u32));
					v252 = lda_u32(v195, v192);
					v253 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v252);
					sta_u32(add64(v253, splat64(400u64 as u64)), v192, splat(0u32 as u32));
					v256 = lda_u32(v195, v192);
					v257 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v256);
					sta_u32(add64(v257, splat64(404u64 as u64)), v192, splat(0u32 as u32));
					v260 = lda_u32(v195, v192);
					v261 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v260);
					sta_u32(add64(v261, splat64(408u64 as u64)), v192, splat(0u32 as u32));
					v264 = lda_u32(v195, v192);
					v265 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v264);
					sta_u32(add64(v265, splat64(412u64 as u64)), v192, splat(0u32 as u32));
					v268 = lda_u32(v195, v192);
					v269 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v268);
					sta_u32(add64(v269, splat64(416u64 as u64)), v192, splat(0u32 as u32));
					v272 = lda_u32(v195, v192);
					v273 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v272);
					sta_u32(add64(v273, splat64(420u64 as u64)), v192, splat(0u32 as u32));
					v276 = lda_u32(v195, v192);
					v277 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v276);
					sta_u32(add64(v277, splat64(424u64 as u64)), v192, splat(0u32 as u32));
					v280 = lda_u32(v195, v192);
					v281 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v280);
					sta_u32(add64(v281, splat64(428u64 as u64)), v192, splat(0u32 as u32));
					v284 = lda_u32(v195, v192);
					v285 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v284);
					sta_u32(add64(v285, splat64(432u64 as u64)), v192, splat(0u32 as u32));
					v288 = lda_u32(v195, v192);
					v289 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v288);
					sta_u32(add64(v289, splat64(436u64 as u64)), v192, splat(0u32 as u32));
					v292 = lda_u32(v195, v192);
					v293 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v292);
					sta_u32(add64(v293, splat64(440u64 as u64)), v192, splat(0u32 as u32));
					v296 = lda_u32(v195, v192);
					v297 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v296);
					sta_u32(add64(v297, splat64(444u64 as u64)), v192, splat(0u32 as u32));
					v300 = lda_u32(v195, v192);
					v301 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v300);
					sta_u32(add64(v301, splat64(448u64 as u64)), v192, splat(0u32 as u32));
					v304 = lda_u32(v195, v192);
					v305 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v304);
					sta_u32(add64(v305, splat64(452u64 as u64)), v192, splat(0u32 as u32));
					v308 = lda_u32(v195, v192);
					v309 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v308);
					sta_u32(add64(v309, splat64(456u64 as u64)), v192, splat(0u32 as u32));
					v312 = lda_u32(v195, v192);
					v313 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v312);
					sta_u32(add64(v313, splat64(460u64 as u64)), v192, splat(0u32 as u32));
					v316 = lda_u32(v195, v192);
					v317 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v316);
					sta_u32(add64(v317, splat64(464u64 as u64)), v192, splat(0u32 as u32));
					v320 = lda_u32(v195, v192);
					v321 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v320);
					sta_u32(add64(v321, splat64(468u64 as u64)), v192, splat(0u32 as u32));
					v324 = lda_u32(v195, v192);
					v325 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v324);
					v326 = (((v81 as u64)) as *const u64).read_unaligned();
					v327 = lda_u32(v195, v192);
					v328 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v326, v327);
					v330 = lda_u64(add64(v328, splat64(24u64 as u64)), v192);
					v331 = (l64(v325)[first(&v192)] as u64);
					v332 = (l64(v330)[first(&v192)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v331, v332);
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
		i5c6f1bb8c01832e2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v36, a0, a1, a2, v75, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_sort_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f50e9fdd132987a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v7 = fla(cx.fp as u64 + 7424, 208);
		v8 = fla(cx.fp as u64 + 14080, 208);
		i5021e769131be813(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
		v10 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
		v13 = fla(cx.fp as u64 + 20736, 64);
		v14 = a1.wrapping_add(4u64);
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		v16 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v15);
		v17 = fla(cx.fp as u64 + 7628, 208);
		v18 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v19 = fla(cx.fp as u64 + 22784, 64);
		v21 = splat(if ((v16 == v16)) { u32::MAX } else { 0 });
		v22 = bic_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, splat64(v16 as u64), v18);
			v26 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v16, v18);
			v30 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
	v34 = (((v14 as u64)) as *const u32).read_unaligned();
	v35 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v34);
	v36 = i2fa6dcc9a8281d10(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7, v13, a5);
	return v36;
}

/// `part_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f5347f1bd8e4a28(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v27: R<2>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v16 == 4294967295u32)) {
			v27 = splat64((0i64 as i64) as u64);
			break 'b3;
		} else {
			v21 = add_r(splat(v14 as u32), mul_r(splat(4u32 as u32), a2));
			v24 = ld_u32((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = i8978b0e0027d7d30(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v2, a0, v24, v16);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f7cab56413352e6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc341d67b8a30ce(cx: Cx) {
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
	ib943d432b8f4bdf5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc5f6973939a062(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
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
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_ixplace`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc7de55b7bd6bcd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v7: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v113: R<2>;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v139: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v156: R<2>;
	let mut v159: R<1>;
	let mut v163: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v197: R<1>;
	let mut v198: u32;
	let mut v200: R<2>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v223: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v238: R<2>;
	let mut v240: R<1>;
	let mut v180: R<1>;
	v7 = k;
	v28 = (l64(a0)[first(&v7)] as u64);
	v30 = eq64(a0, splat64(v28 as u64));
	v31 = bic_r(v7, v30);
	v32 = (l64(a1)[first(&v7)] as u64);
	v34 = eq64(a1, splat64(v32 as u64));
	v35 = bic_r(v7, v34);
	v36 = orr_r(v31, v35);
	v37 = (l64(a2)[first(&v7)] as u64);
	v39 = eq64(a2, splat64(v37 as u64));
	v40 = bic_r(v7, v39);
	v41 = orr_r(v36, v40);
	v42 = any(&v41);
	if v42 {
		v44 = fla(cx.fp as u64 + 3584, 472);
		cpy(at((cx.fp as u64 + 3584), iota(0), 472), l64(a2), &v7, 472);
		v46 = fla(cx.fp as u64 + 3804, 472);
		v47 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
		v48 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v47); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v49 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
		v50 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v49); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v51 = ld_u32(((cx.fp as u64 + 3584)) as *const u8, iota(0), 472);
		v53 = cge_r(v48, v51);
		v54 = and_r(v7, v53);
		v55 = bic_r(v7, v54);
		v56 = any(&v55);
		if v56 {
			'b9: {
				v60 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v55, a0, v44, v48);
				v61 = lda_u64(a1, v55);
				v66 = lda_u32(add64(v61, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v55);
				v67 = fla(cx.fp as u64 + 3588, 472);
				v68 = ld_u32(((cx.fp as u64 + 3588)) as *const u8, iota(0), 472);
				v70 = cge_r(v48, v68);
				v71 = and_r(v55, v70);
				v72 = any(&v71);
				if v72 {
					'b10: {
						v75 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
						v76 = bsl_r(v71, { let w0 = words1(v66); let w1 = words1(v75); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						v77 = add_r(v60, splat(40u32 as u32));
						v80 = cat_w(and_r(v77, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v83 = lda_u32(add64(a0, cat_w(v77, R([vdupq_n_u32(0); 1]))), v71);
						v87 = lo::<1, 2>(add64(v80, mul64(sx64(v83), splat64((4i64 as i64) as u64))));
						v91 = add64(a0, cat_w(add_r(v87, mul_r(splat(4u32 as u32), v50)), R([vdupq_n_u32(0); 1])));
						v92 = fla(cx.fp as u64 + 3808, 472);
						v93 = ld_u32(((cx.fp as u64 + 3808)) as *const u8, iota(0), 472);
						sta_u32(v91, v71, add_r(v93, v76));
						v96 = add_r(v60, splat(72u32 as u32));
						v100 = lda_u32(add64(a0, cat_w(add_r(v96, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v71);
						v102 = cne_r(v100, splat(0u32 as u32));
						v103 = and_r(v71, v102);
						v104 = any(&v103);
						if v104 {
							v113 = cat_w(and_r(v96, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
							v116 = lda_u32(add64(a0, cat_w(v96, R([vdupq_n_u32(0); 1]))), v103);
							v122 = add64(a0, cat_w((lo::<1, 2>(add64(v113, mul64(sx64(v116), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
							v124 = add64(v122, cat_w(v50, R([vdupq_n_u32(0); 1])));
							v125 = add64(v44, splat64(232u64 as u64));
							v126 = add64(v44, splat64(56u64 as u64));
							v127 = cat_w(v48, R([vdupq_n_u32(0); 1]));
							v129 = add64(v126, mul64(v127, splat64(32u64 as u64)));
							v130 = add64(v44, splat64(16u64 as u64));
							v133 = lda_u32(add64(v130, mul64(v127, splat64(4u64 as u64))), v103);
							v134 = i6c2436609506d033(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v103, v125, v76, v129, v133);
							sta_u8(v124, v103, and_r(v134, splat(0xff)));
							break 'b10;
						} else {
							break 'b10;
						}
					}
					'b17: {
						v139 = add_r(v60, splat(56u32 as u32));
						v143 = lda_u32(add64(a0, cat_w(add_r(v139, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v71);
						v144 = cne_r(v143, splat(0u32 as u32));
						v145 = v144;
						v146 = and_r(v71, v145);
						v150 = and_r(v144, ceq_r(and_r(v50, splat(63)), splat(0u32 as u32)));
						v151 = and_r(v71, v150);
						v152 = any(&v151);
						if v152 {
							v156 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
							v159 = lda_u32(add64(a0, cat_w(v139, R([vdupq_n_u32(0); 1]))), v151);
							v163 = lo::<1, 2>(add64(v156, mul64(sx64(v159), splat64((8i64 as i64) as u64))));
							v168 = add64(a0, cat_w(add_r(v163, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1])));
							v169 = add64(v44, splat64(232u64 as u64));
							v170 = add64(v44, splat64(56u64 as u64));
							v175 = lda_u32(add64(add64(v170, mul64(cat_w(v48, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), splat64(0u64 as u64)), v151);
							v176 = i702277b71e6acdec(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v151, v169, v76, v175);
							sta_u64(v168, v151, v176);
							break 'b17;
						} else {
							break 'b17;
						}
					}
					v180 = orr_r(v54, v71);
					v107 = v180;
					break 'b9;
				} else {
					v107 = v54;
					break 'b9;
				}
			}
			v108 = bic_r(v55, v107);
			v109 = any(&v108);
			if v109 {
				v182 = fla(cx.fp as u64 + 21248, 472);
				cpy(at((cx.fp as u64 + 21248), iota(0), 472), at((cx.fp as u64 + 3584), iota(0), 472), &v108, 472);
				v184 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, a0, v182, v48);
				v188 = lda_u32(add64(a0, cat_w(add_r(v184, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
				v190 = cne_r(v188, splat(0u32 as u32));
				v191 = and_r(v108, v190);
				v192 = orr_r(v107, v191);
				v193 = bic_r(v108, v192);
				v194 = any(&v193);
				if v194 {
					v197 = add_r(v60, splat(40u32 as u32));
					v198 = (!3u32);
					v200 = cat_w(and_r(v197, splat(v198 as u32)), R([vdupq_n_u32(0); 1]));
					v203 = lda_u32(add64(a0, cat_w(v197, R([vdupq_n_u32(0); 1]))), v193);
					v207 = lo::<1, 2>(add64(v200, mul64(sx64(v203), splat64((4i64 as i64) as u64))));
					v208 = mul_r(splat(4u32 as u32), v50);
					v211 = add64(a0, cat_w(add_r(v207, v208), R([vdupq_n_u32(0); 1])));
					v212 = fla(cx.fp as u64 + 3808, 472);
					v213 = ld_u32(((cx.fp as u64 + 3808)) as *const u8, iota(0), 472);
					v214 = ld_u32(((cx.fp as u64 + 3804)) as *const u8, iota(0), 472);
					sta_u32(v211, v193, add_r(v213, bsl_r(v193, { let w0 = words1(v66); let w1 = words1(v214); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
					v218 = add_r(v60, splat(48u32 as u32));
					v220 = cat_w(and_r(v218, splat(v198 as u32)), R([vdupq_n_u32(0); 1]));
					v223 = lda_u32(add64(a0, cat_w(v218, R([vdupq_n_u32(0); 1]))), v193);
					v230 = add64(a0, cat_w(add_r((lo::<1, 2>(add64(v220, mul64(sx64(v223), splat64((4i64 as i64) as u64))))), v208), R([vdupq_n_u32(0); 1])));
					v231 = lda_u64(a1, v193);
					v233 = lda_u32(add64(a1, splat64(20u64 as u64)), v193);
					v238 = lda_u64(add64(v231, cat_w(add_r(v233, mul_r(splat(8u32 as u32), v66)), R([vdupq_n_u32(0); 1]))), v193);
					v240 = lo::<1, 2>(shr64(v238, (32u64 as u32) % 64));
					sta_u32(v230, v193, and_r(v240, splat(((!1u32)) as u32)));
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
		i835bfefc83e980e6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v28, v32, v37, a3, a4);
		return ;
	}
}

/// `ord_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fcdb18a2f8fe4bb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v56: u32;
	let mut v58: bool;
	let mut v120: u32;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v90: u64;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<2>;
	v2 = k;
	v8 = 0u32;
	v20 = (cx.fp as u64 + 6144);
	{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v20 as u64) as *mut u8, 16); }
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v23);
	v25 = fla(cx.fp as u64 + 6912, 144);
	v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v28 = fla(cx.fp as u64 + 11520, 80);
	idb05026c0fb1dd2d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v27);
	v30 = fla(cx.fp as u64 + 27648, 80);
	cpy(at((cx.fp as u64 + 11520), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
	cpy(at((cx.fp as u64 + 6912), iota(0), 144), at((cx.fp as u64 + 11520), iota(0), 80), &v2, 80);
	v33 = fla(cx.fp as u64 + 7008, 144);
	v34 = (cx.fp as u64 + 6152);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v2, splat(v35 as u32), |j| (((cx.fp as u64 + 7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	(v38, v39) = (0u32, v8);
	'l1: loop {
		'b6: {
			v40 = add64(v25, splat64(80u64 as u64));
			v42 = ((v38 as u64)).wrapping_mul(4u64);
			v43 = add64(v40, splat64(v42 as u64));
			v44 = (((v34 as u64)) as *const u32).read_unaligned();
			v46 = splat(if ((v38 < v44)) { u32::MAX } else { 0 });
			v47 = and_r(v2, v46);
			v48 = bic_r(v2, v46);
			v49 = (((base_on(&v47, (v20 as u64)) as u64)) as *const u64).read_unaligned();
			v56 = if any(&v48) { 0u32 } else { (if any(&v47) { ((((v49.wrapping_shr(((16u32.wrapping_mul(v38) as u64)) as u32) as u32)) & 65535u32)) } else { v39 }) };
			{ let i = words1(iota(0)); stj_u32(v2, splat(v56 as u32), |j| (((cx.fp as u64 + 6912).wrapping_add(80u64).wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v58 = any(&v2);
			if v58 {
				v120 = v38.wrapping_add(1u32);
				if v58 {
					if ((v120 < 4u32)) {
						(v38, v39) = (v120, v56);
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
		v60 = fla(cx.fp as u64 + 7016, 144);
		v61 = (cx.fp as u64 + 6156);
		v62 = (((v61 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(v62 as u32), |j| (((cx.fp as u64 + 7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 7048, 144);
		v65 = (((v61 as u64)) as *const u32).read_unaligned();
		v66 = fla(cx.fp as u64 + 19456, 104);
		cpy(at((cx.fp as u64 + 19456), iota(0), 104), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 104);
		v68 = fla(cx.fp as u64 + 19552, 104);
		v69 = ld_u32(((cx.fp as u64 + 19552)) as *const u8, iota(0), 104);
		v70 = add64(v66, splat64(80u64 as u64));
		v71 = (((cx.fp as u64 + 19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v72 = ib5371e5676834e6b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v24, splat(v65 as u32), v71, v70);
		{ let i = words1(iota(0)); stj_u8(v2, and_r(cne_r(v72, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64 + 7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 7020, 144);
		v76 = fla(cx.fp as u64 + 6960, 144);
		v77 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 144);
		v78 = fla(cx.fp as u64 + 6956, 144);
		v79 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, sub_r(v77, v79), |j| (((cx.fp as u64 + 7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v82 = fla(cx.fp as u64 + 7024, 144);
		v83 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v83, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v88 = fla(cx.fp as u64 + 7028, 144);
		v90 = (((v24.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(384u32.wrapping_add(((v90 as u32))) as u32), |j| (((cx.fp as u64 + 7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v94 = fla(cx.fp as u64 + 7032, 144);
		v95 = ld_u32(((cx.fp as u64 + 7028)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v95, splat(32u32 as u32)), |j| (((cx.fp as u64 + 7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v98 = fla(cx.fp as u64 + 7036, 144);
		v99 = ld_u32(((cx.fp as u64 + 7032)) as *const u8, iota(0), 144);
		v100 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		v102 = add_r(mul_r(splat(4u32 as u32), v100), splat(7u32 as u32));
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v99, and_r(v102, splat(((!7u32)) as u32))), |j| (((cx.fp as u64 + 7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v107 = fla(cx.fp as u64 + 7040, 144);
		v108 = ld_u32(((cx.fp as u64 + 7036)) as *const u8, iota(0), 144);
		v109 = ld_u32(((cx.fp as u64 + 7024)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v108, mul_r(splat(8u32 as u32), v109)), |j| (((cx.fp as u64 + 7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v113 = fla(cx.fp as u64 + 7044, 144);
		v114 = ld_u32(((cx.fp as u64 + 7040)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v114, splat(16u32 as u32)), |j| (((cx.fp as u64 + 7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v117 = fla(cx.fp as u64 + 14336, 144);
		cpy(at((cx.fp as u64 + 14336), iota(0), 144), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 144);
		return ;
	}
}

