//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_settle_inner`, called.
pub(super) unsafe extern "C" fn i50012dfd0d4c635a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v18: R<2>;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v82: u32;
	let mut v86: u64;
	let mut v89: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v112: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v214: bool;
	let mut v227: R<2>;
	let mut v229: u32;
	let mut v231: u32;
	let mut v233: u32;
	let mut v234: u32;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v240: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v250: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<4>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v314: bool;
	let mut v275: u32;
	let mut v279: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v356: u32;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v331: R<2>;
	let mut v333: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v346: u32;
	let mut v350: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v386: R<2>;
	let mut v388: u32;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v408: u64;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v415: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v421: R<2>;
	let mut v424: R<2>;
	let mut v426: R<4>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v433: R<2>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v447: R<4>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v453: R<2>;
	let mut v455: u32;
	let mut v459: R<2>;
	v18 = k;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3 as u64)) as *const u32).read_unaligned();
	v72 = (fp as u64).wrapping_add(7936);
	v73 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(28672), v18[0], v18[1]);
	v75 = (fp as u64).wrapping_add(45568);
	core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	core::ptr::copy((v73 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	v78 = i21caf6f2fed31640(cx, fp.wrapping_add(28672), v18[0], v18[1], a27);
	if ((v78 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v82 = i7ae4700ab417ae6a(cx, fp.wrapping_add(28672), v18[0], v18[1], v78);
			v86 = a1.wrapping_add((((v78.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v89 = a2.wrapping_add(((v78.wrapping_mul(v70) as u64)));
			v95 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v96 = a4.wrapping_add(v95);
			v97 = a5.wrapping_add(v95);
			v98 = v97.wrapping_add(360u64);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v100 = (v99 != 0u32);
			if v100 {
				v107 = v100;
				break 'b5;
			} else {
				v104 = (((v97.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v105 = (v104 != 0u32);
				v107 = v105;
				break 'b5;
			}
		}
		if v107 {
			return ;
		} else {
			v112 = add_r(splat(a27.wrapping_sub(v82).wrapping_mul(8u32) as u32), a28);
			v117 = (((v96.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v119 = cge_r(v112, splat(v117 as u32));
			v120 = and_r(v18, v119);
			v121 = bic_r(v18, v120);
			v122 = any(&v121);
			if v122 {
				v125 = (((v86.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v126 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v121[0], v121[1], v72, v125);
				v128 = (((v86.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v121[0], v121[1], v72, v128);
				v131 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v132 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v121[0], v121[1], v72, v131);
				v134 = (((v86.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v135 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v121[0], v121[1], v72, v134);
				v137 = (((v86.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v138 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v121[0], v121[1], v72, v137);
				v140 = (((v86.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v141 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v121[0], v121[1], v72, v140);
				v142 = v138.wrapping_add(324u64);
				v143 = (((v142 as u64)) as *const u32).read_unaligned();
				v147 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v143 as u32), v112), splat(3u32 as u32))));
				v150 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v121, v147), 1);
				v152 = cne_r(v150, splat(1610612737u32 as u32));
				v153 = and_r(v121, v152);
				v154 = orr_r(v120, v153);
				v155 = bic_r(v121, v154);
				v156 = any(&v155);
				if v156 {
					'b16: {
						v159 = (((v89 as u64)) as *const u32).read_unaligned();
						v161 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v162 = (((v142 as u64)) as *const u32).read_unaligned();
						v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v112), splat(0u32 as u32))));
						v169 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v155, v166), 1);
						v170 = if74594e327578f6f(cx, fp.wrapping_add(28672), v155[0], v155[1], v126, v169[0], v169[1], v159);
						v171 = i7281e4fb563cb140(cx, fp.wrapping_add(28672), v155[0], v155[1], v126, v135, v138, v112[0], v112[1], v159);
						v172 = { let c0: R<4> = splat64(v126 as u64); i86312596eabef1ce(cx, fp.wrapping_add(28672), v155[0], v155[1], c0[0], c0[1], c0[2], c0[3], v135, v138, v112[0], v112[1], v159, v161) };
						v173 = (fp as u64).wrapping_add(22784);
						v174 = v86.wrapping_add(56u64);
						v175 = (((v174 as u64)) as *const u32).read_unaligned();
						v176 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v155[0], v155[1], v72, v175);
						v178 = (((v86.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v179 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v155[0], v155[1], v72, v178);
						v181 = (((v86.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v182 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v155[0], v155[1], v72, v181);
						v183 = (fp as u64).wrapping_add(24576);
						i18dec6e21a19207b(cx, fp.wrapping_add(28672), v155[0], v155[1], v86, v176, v179, 5u32, v161, 2u32, v182);
						v185 = (fp as u64).wrapping_add(32256);
						core::ptr::copy((v185 as u64) as *const u8, (v183 as u64) as *mut u8, 56);
						core::ptr::copy((v183 as u64) as *const u8, (v173 as u64) as *mut u8, 56);
						v189 = (((v183.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v190 = if106d533df51d3ab(cx, fp.wrapping_add(28672), v155[0], v155[1], v126, v170[0], v170[1]);
						v191 = v190;
						v192 = and_r(v155, v191);
						v193 = bic_r(v155, v191);
						v194 = any(&v192);
						if v194 {
							'b17: {
								v197 = { let c0: R<4> = splat64(v72 as u64); icce9cd1142157b59(cx, fp.wrapping_add(28672), v192[0], v192[1], c0[0], c0[1], c0[2], c0[3], v126, v129, v132, v135, v173, v138, v141, v112[0], v112[1], v170[0], v170[1], v172[0], v172[1], v159, v161) };
								v198 = add_r(v170, splat(8u32 as u32));
								v201 = ldg_u32_o((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v192, v198), 1);
								v202 = if106d533df51d3ab(cx, fp.wrapping_add(29696), v192[0], v192[1], v126, v170[0], v170[1]);
								v203 = v202;
								v204 = bic_r(v192, v203);
								v206 = sub_r(v201, bsl_r(v204, splat(0u32 as u32), splat(1u32 as u32)));
								v207 = ia1142b67eae2be0c(cx, fp.wrapping_add(28672), v192[0], v192[1], v126, v135, v138, v112[0], v112[1], v159);
								v209 = ceq_r(v207, splat(4294967295u32 as u32));
								v210 = bic_r(v192, v209);
								v211 = any(&v210);
								if v211 {
									v219 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v207), splat(2u32 as u32))));
									v222 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v210, v219), 1);
									v223 = bsl_r(v210, v222, splat(4294967295u32 as u32));
									v226 = v223;
									break 'b17;
								} else {
									v226 = splat(4294967295u32 as u32);
									break 'b17;
								}
							}
							'b24: {
								v227 = i6cb334fff2be9212(cx, fp.wrapping_add(28672), v192[0], v192[1], v72, v141, v197[0], v197[1], v206[0], v206[1], v226[0], v226[1]);
								v229 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v231 = 384u32.wrapping_add(16u32.wrapping_mul(v229));
								v233 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v234 = 8u32.wrapping_mul(v233);
								v236 = add_r(splat(v231 as u32), mul_r(splat(v234 as u32), v197));
								v238 = add_r(v236, mul_r(splat(8u32 as u32), v206));
								v240 = add64(splat64(v141 as u64), cat_w(v238, R([vdupq_n_u32(0); 2])));
								v242 = ceq_r(v227, splat(4294967295u32 as u32));
								v243 = bic_r(v192, v242);
								v244 = any(&v243);
								if v244 {
									v246 = icbbcf51a01f2d7f4(cx, fp.wrapping_add(28672), v243[0], v243[1], v72, v226[0], v226[1], v227[0], v227[1], v206[0], v206[1]);
									v247 = bsl_w(v243, v246, splat64((0i64 as i64) as u64));
									v250 = v247;
									break 'b24;
								} else {
									v250 = splat64((0i64 as i64) as u64);
									break 'b24;
								}
							}
							stg_u64_o((0u64.wrapping_add((v141 as u64))) as *mut u8, v238, 1, v192, v250);
							v252 = mul_r(splat(4u32 as u32), v197);
							v255 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(1u32 as u32))));
							v258 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v192, v255), 1);
							v259 = cat_w(v258, R([vdupq_n_u32(0); 2]));
							v262 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(2u32 as u32))));
							v265 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v192, v262), 1);
							v271 = eq64(orr_r(v259, shl64(cat_w(v265, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), splat64((0i64 as i64) as u64));
							v272 = and_r(v192, v271);
							v273 = any(&v272);
							if v273 {
								v275 = (((v142 as u64)) as *const u32).read_unaligned();
								v279 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v275 as u32), v112), splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v279, 1, v272, splat(1879048190u32 as u32));
								break 'b16;
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v214 = any(&v193);
					if v214 {
						'b27: {
							v286 = cne_r(v171, splat(4294967295u32 as u32));
							v287 = and_r(v193, v286);
							v288 = bic_r(v193, v286);
							v289 = any(&v287);
							if v289 {
								'b30: {
									v292 = { let c0: R<4> = splat64(v72 as u64); icce9cd1142157b59(cx, fp.wrapping_add(28672), v287[0], v287[1], c0[0], c0[1], c0[2], c0[3], v126, v129, v132, v135, v173, v138, v141, v112[0], v112[1], v170[0], v170[1], v172[0], v172[1], v159, v161) };
									v293 = add_r(v170, splat(8u32 as u32));
									v296 = ldg_u32_o((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v287, v293), 1);
									v297 = i3dc2790ec70f7ac2(cx, fp.wrapping_add(28672), v287[0], v287[1], v72, v135, v141, v292[0], v292[1], v296[0], v296[1], v171[0], v171[1]);
									v298 = mul_r(splat(4u32 as u32), v292);
									v301 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v298, splat(1u32 as u32))));
									v304 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v287, v301), 1);
									v307 = add64(v297, sx64(v304));
									v309 = lt64s(v307, splat64((0i64 as i64) as u64));
									v310 = and_r(v287, v309);
									v311 = any(&v310);
									if v311 {
										v316 = (((v174 as u64)) as *const u32).read_unaligned();
										v317 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v310[0], v310[1], v72, v316);
										{ let mut b = bits(&v310); if b != 0 { let a = [(v317.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
										(((v98 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
										v322 = orr_r(v154, v310);
										v325 = v322;
										break 'b30;
									} else {
										v325 = v154;
										break 'b30;
									}
								}
								v326 = bic_r(v287, v325);
								v327 = any(&v326);
								if v327 {
									v331 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v298, splat(2u32 as u32))));
									v333 = add64(splat64(v141 as u64), cat_w(v331, R([vdupq_n_u32(0); 2])));
									stg_u32_o((0u64.wrapping_add((v141 as u64))) as *mut u8, v331, 1, v326, (lo::<2, 4>(v297)));
									v336 = eq64(v297, splat64((0i64 as i64) as u64));
									v337 = eq64(v307, splat64((0i64 as i64) as u64));
									v338 = and_r(v336, splat(1));
									v341 = ceq_r(v338, and_r(v337, splat(1)));
									v342 = and_r(v326, v341);
									v343 = any(&v342);
									if v343 {
										v346 = (((v142 as u64)) as *const u32).read_unaligned();
										v350 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v346 as u32), v112), splat(3u32 as u32))));
										stg_u32_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v350, 1, v342, splat(1879048190u32 as u32));
										break 'b27;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v314 = any(&v288);
						if v314 {
							'b39: {
								v356 = (((v142 as u64)) as *const u32).read_unaligned();
								v360 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v356 as u32), v112), splat(2u32 as u32))));
								v363 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v288, v360), 1);
								v365 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v363.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
								v366 = v365;
								v367 = and_r(v288, v366);
								v368 = any(&v367);
								if v368 {
									v371 = ia1142b67eae2be0c(cx, fp.wrapping_add(28672), v367[0], v367[1], v126, v135, v138, v112[0], v112[1], v159);
									v373 = bsl_r(v367, cne_r(v371, splat(4294967295u32 as u32)), v365);
									v376 = v373;
									break 'b39;
								} else {
									v376 = v365;
									break 'b39;
								}
							}
							v377 = v376;
							v378 = and_r(v288, v377);
							v379 = any(&v378);
							if v379 {
								'b46: {
									v381 = ia1142b67eae2be0c(cx, fp.wrapping_add(28672), v378[0], v378[1], v126, v135, v138, v112[0], v112[1], v159);
									v382 = and_r(v172, splat(2147483647u32 as u32));
									v383 = { let c0: R<4> = splat64(v72 as u64); icce9cd1142157b59(cx, fp.wrapping_add(28672), v378[0], v378[1], c0[0], c0[1], c0[2], c0[3], v126, v129, v132, v135, v173, v138, v141, v112[0], v112[1], v170[0], v170[1], v382[0], v382[1], v159, v161) };
									v384 = cne_r(v383, splat(4294967295u32 as u32));
									v386 = add_r(splat(v161.wrapping_mul(8u32) as u32), v382);
									v388 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v391 = add_r(add_r(splat(v388 as u32), mul_r(splat(128u32 as u32), v386)), splat(8u32 as u32));
									v394 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v378, v391), 1);
									v395 = cne_r(v394, splat(0u32 as u32));
									v398 = and_r(v395, splat(if ((v189 != 0u32)) { u32::MAX } else { 0 }));
									v399 = and_r(v378, v398);
									v400 = any(&v399);
									if v400 {
										'b47: {
											v403 = { let c0: R<4> = splat64(v72 as u64); icce9cd1142157b59(cx, fp.wrapping_add(28672), v399[0], v399[1], c0[0], c0[1], c0[2], c0[3], v126, v129, v132, v135, v173, v138, v141, v112[0], v112[1], v170[0], v170[1], v172[0], v172[1], v159, v161) };
											v404 = add_r(v170, splat(8u32 as u32));
											v407 = ldg_u32_o((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v399, v404), 1);
											v408 = (fp as u64).wrapping_add(28672);
											core::ptr::copy((v72 as u64) as *const u8, (v408 as u64) as *mut u8, 176);
											v410 = mul_r(splat(8u32 as u32), v381);
											v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(2u32 as u32))));
											v415 = add64(splat64(v135 as u64), cat_w(v413, R([vdupq_n_u32(0); 2])));
											v416 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v399, v413), 1);
											v417 = i6cb334fff2be9212(cx, fp.wrapping_add(36352), v399[0], v399[1], v408, v141, v403[0], v403[1], v407[0], v407[1], v416[0], v416[1]);
											v421 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v403), splat(2u32 as u32))));
											v424 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v399, v421), 1);
											v426 = cat_w(sub_r(splat(4294967295u32 as u32), v424), R([vdupq_n_u32(0); 2]));
											v427 = ceq_r(v417, splat(4294967295u32 as u32));
											v428 = v427;
											v429 = bic_r(v399, v428);
											v430 = any(&v429);
											if v430 {
												v439 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v429, v413), 1);
												v442 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(1u32 as u32))));
												v445 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v429, v442), 1);
												v447 = { let c0: R<2> = sub_r(v445, splat(1u32 as u32)); icbbcf51a01f2d7f4(cx, fp.wrapping_add(28672), v429[0], v429[1], v72, v439[0], v439[1], v417[0], v417[1], c0[0], c0[1]) };
												v449 = bsl_r(v429, lt64s(v447, v426), v427);
												v452 = v449;
												break 'b47;
											} else {
												v452 = v427;
												break 'b47;
											}
										}
										v453 = bsl_r(v399, v452, splat(if false { u32::MAX } else { 0 }));
										v433 = v453;
										break 'b46;
									} else {
										v433 = splat(if false { u32::MAX } else { 0 });
										break 'b46;
									}
								}
								v435 = orr_r(v384, v433);
								v436 = and_r(v378, v435);
								v437 = any(&v436);
								if v437 {
									v455 = (((v142 as u64)) as *const u32).read_unaligned();
									v459 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v455 as u32), v112), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v459, 1, v436, splat(1879048191u32 as u32));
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

/// `merge_enc_items_inner`, called.
pub(super) unsafe extern "C" fn i5046ab48e1137010(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i8de33ad058794304(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = iddbcf15672f7e5f5(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_write_inner`, called.
pub(super) unsafe extern "C" fn i50be84d74736c27f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v16: R<2>;
	let mut v59: u32;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v95: u64;
	let mut v98: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u32;
	let mut v109: bool;
	let mut v116: bool;
	let mut v113: u32;
	let mut v114: bool;
	let mut v121: R<2>;
	let mut v126: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: u32;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u64;
	let mut v215: u64;
	let mut v219: u32;
	let mut v221: R<2>;
	let mut v223: u32;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v257: u32;
	let mut v259: u32;
	let mut v261: u32;
	let mut v262: u32;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v288: R<4>;
	let mut v289: R<2>;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v297: u32;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v299: bool;
	let mut v302: R<2>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v384: R<2>;
	let mut v308: R<4>;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v398: R<2>;
	let mut v401: R<2>;
	let mut v404: R<4>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v413: R<2>;
	let mut v417: R<2>;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v437: R<2>;
	let mut v438: u32;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v320: R<2>;
	let mut v321: u32;
	let mut v318: R<2>;
	let mut v439: bool;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v592: u32;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: bool;
	let mut v322: bool;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v482: R<2>;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v495: R<2>;
	let mut v496: R<4>;
	let mut v497: R<4>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: bool;
	let mut v611: R<4>;
	let mut v612: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v360: u32;
	let mut v452: R<4>;
	let mut v453: R<4>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v512: R<2>;
	let mut v513: u32;
	let mut v506: R<2>;
	let mut v615: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v332: u32;
	let mut v333: R<2>;
	let mut v336: R<4>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v459: u32;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v514: bool;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v621: u32;
	let mut v622: u64;
	let mut v623: u64;
	let mut v625: R<2>;
	let mut v628: R<2>;
	let mut v630: R<4>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v636: R<2>;
	let mut v642: R<2>;
	let mut v648: R<2>;
	let mut v654: R<2>;
	let mut v660: R<2>;
	let mut v662: R<4>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: bool;
	let mut v668: R<2>;
	let mut v342: u32;
	let mut v347: i32;
	let mut v467: R<4>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v473: R<4>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v551: R<2>;
	let mut v552: u32;
	let mut v672: R<2>;
	let mut v675: R<2>;
	let mut v678: R<2>;
	let mut v680: R<4>;
	let mut v681: R<2>;
	let mut v684: R<2>;
	let mut v669: R<2>;
	let mut v670: bool;
	let mut v349: R<4>;
	let mut v358: R<2>;
	let mut v537: R<4>;
	let mut v538: R<4>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v516: R<2>;
	let mut v517: R<4>;
	let mut v520: R<4>;
	let mut v529: R<2>;
	let mut v553: bool;
	let mut v549: R<2>;
	let mut v689: R<2>;
	let mut v691: R<4>;
	let mut v696: R<2>;
	let mut v702: R<2>;
	let mut v719: R<2>;
	let mut v723: R<2>;
	let mut v724: R<4>;
	let mut v727: R<2>;
	let mut v728: u32;
	let mut v544: u32;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: bool;
	let mut v707: u32;
	let mut v708: u64;
	let mut v709: R<4>;
	let mut v711: R<2>;
	let mut v729: bool;
	let mut v574: R<4>;
	let mut v575: R<4>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v555: R<2>;
	let mut v556: R<4>;
	let mut v559: R<4>;
	let mut v717: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v581: u32;
	let mut v741: R<4>;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v747: u32;
	let mut v753: R<2>;
	let mut v756: R<2>;
	let mut v763: R<4>;
	let mut v771: R<2>;
	let mut v772: bool;
	let mut v774: u32;
	let mut v775: u64;
	let mut v776: R<4>;
	let mut v777: u64;
	let mut v782: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v800: u32;
	let mut v801: u64;
	let mut v802: u32;
	let mut v803: u64;
	let mut v805: u32;
	v16 = k;
	v59 = 0u32;
	v77 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3 as u64)) as *const u32).read_unaligned();
	v81 = (fp as u64).wrapping_add(7936);
	v82 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(33280), v16[0], v16[1]);
	v84 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v82 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v87 = i21caf6f2fed31640(cx, fp.wrapping_add(33280), v16[0], v16[1], a27);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v91 = i7ae4700ab417ae6a(cx, fp.wrapping_add(33280), v16[0], v16[1], v87);
			v95 = a1.wrapping_add((((v87.wrapping_mul(v77) as u64)).wrapping_mul(4u64)));
			v98 = a2.wrapping_add(((v87.wrapping_mul(v79) as u64)));
			v104 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v105 = a4.wrapping_add(v104);
			v106 = a5.wrapping_add(v104);
			v108 = (((v106.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v109 = (v108 != 0u32);
			if v109 {
				v116 = v109;
				break 'b5;
			} else {
				v113 = (((v106.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v114 = (v113 != 0u32);
				v116 = v114;
				break 'b5;
			}
		}
		if v116 {
			return ;
		} else {
			v121 = add_r(splat(a27.wrapping_sub(v91).wrapping_mul(8u32) as u32), a28);
			v126 = (((v105.wrapping_add((((0u32.wrapping_add(v80) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v121, splat(v126 as u32));
			v129 = and_r(v16, v128);
			v130 = bic_r(v16, v129);
			v131 = any(&v130);
			if v131 {
				v134 = (((v95.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v135 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v130[0], v130[1], v81, v134);
				v137 = (((v95.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v138 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v130[0], v130[1], v81, v137);
				v140 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v141 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v130[0], v130[1], v81, v140);
				v143 = (((v95.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v144 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v130[0], v130[1], v81, v143);
				v146 = (((v95.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v147 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v130[0], v130[1], v81, v146);
				v149 = (((v95.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v150 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v130[0], v130[1], v81, v149);
				v151 = v147.wrapping_add(324u64);
				v152 = (((v151 as u64)) as *const u32).read_unaligned();
				v156 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v152 as u32), v121), splat(3u32 as u32))));
				v159 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v130, v156), 1);
				v162 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v159.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
				v163 = and_r(v130, v162);
				v164 = orr_r(v129, v163);
				v165 = bic_r(v130, v164);
				v166 = any(&v165);
				if v166 {
					v169 = (((v98 as u64)) as *const u32).read_unaligned();
					v171 = (((v98.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v172 = ia1142b67eae2be0c(cx, fp.wrapping_add(33280), v165[0], v165[1], v135, v144, v147, v121[0], v121[1], v169);
					v173 = iad3e74c528eba1b1(cx, fp.wrapping_add(33280), v165[0], v165[1], v135, v144, v147, v121[0], v121[1], v169, v171);
					v174 = cne_r(v173, splat(4294967295u32 as u32));
					v176 = and_r(v174, cne_r(v173, splat(4294967294u32 as u32)));
					v178 = and_r(v176, cne_r(v173, splat(4294967293u32 as u32)));
					v182 = ceq_r(and_r(v178, cne_r(v173, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
					v183 = and_r(v165, v182);
					v184 = orr_r(v164, v183);
					v185 = bic_r(v165, v184);
					v186 = any(&v185);
					if v186 {
						'b18: {
							v189 = (((v151 as u64)) as *const u32).read_unaligned();
							v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v189 as u32), v121), splat(0u32 as u32))));
							v196 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v185, v193), 1);
							v197 = if74594e327578f6f(cx, fp.wrapping_add(33280), v185[0], v185[1], v135, v196[0], v196[1], v169);
							v198 = and_r(v159, splat(268435455u32 as u32));
							v199 = add_r(v197, splat(8u32 as u32));
							v202 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v185, v199), 1);
							v203 = (fp as u64).wrapping_add(23552);
							v204 = v95.wrapping_add(56u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v185[0], v185[1], v81, v205);
							v207 = v95.wrapping_add(60u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v185[0], v185[1], v81, v208);
							v211 = (((v95.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v212 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v185[0], v185[1], v81, v211);
							v213 = (fp as u64).wrapping_add(25344);
							i18dec6e21a19207b(cx, fp.wrapping_add(33280), v185[0], v185[1], v95, v206, v209, 5u32, v171, 2u32, v212);
							v215 = (fp as u64).wrapping_add(36864);
							core::ptr::copy((v215 as u64) as *const u8, (v213 as u64) as *mut u8, 56);
							core::ptr::copy((v213 as u64) as *const u8, (v203 as u64) as *mut u8, 56);
							v219 = (((v213.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v221 = add_r(splat(v171.wrapping_mul(8u32) as u32), v173);
							v223 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v226 = add_r(add_r(splat(v223 as u32), mul_r(splat(128u32 as u32), v221)), splat(8u32 as u32));
							v229 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v185, v226), 1);
							v230 = cne_r(v229, splat(0u32 as u32));
							v231 = if106d533df51d3ab(cx, fp.wrapping_add(33280), v185[0], v185[1], v135, v197[0], v197[1]);
							v232 = v231;
							v233 = and_r(v185, v232);
							v234 = any(&v233);
							if v234 {
								v237 = i36ab440e1ef8431c(cx, fp.wrapping_add(33280), v233[0], v233[1], v81, v135, v138, v141, v144, v203, v147, v150, v121[0], v121[1], v169, v171);
								v238 = sub_r(v202, splat(1u32 as u32));
								v239 = ceq_r(v237, splat(4294967295u32 as u32));
								v241 = orr_r(v239, ceq_r(v198, splat(268435455u32 as u32)));
								v244 = orr_r(v241, ceq_r(v198, splat(268435454u32 as u32)));
								v245 = and_r(v233, v244);
								v246 = orr_r(v184, v245);
								v247 = bic_r(v233, v246);
								v248 = any(&v247);
								if v248 {
									'b24: {
										v257 = (((v150.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
										v259 = 384u32.wrapping_add(16u32.wrapping_mul(v257));
										v261 = (((v150.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v262 = 8u32.wrapping_mul(v261);
										v264 = add_r(splat(v259 as u32), mul_r(splat(v262 as u32), v237));
										v266 = add_r(v264, mul_r(splat(8u32 as u32), v238));
										v269 = ldg_u64_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v247, v266), 1);
										v270 = mul_r(splat(4u32 as u32), v237);
										v273 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v270, splat(1u32 as u32))));
										v276 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v247, v273), 1);
										v277 = cat_w(v276, R([vdupq_n_u32(0); 2]));
										v280 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v270, splat(2u32 as u32))));
										v283 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v247, v280), 1);
										v288 = add64(v269, orr_r(v277, shl64(cat_w(v283, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)));
										v289 = add_r(splat(5u32 as u32), v173);
										v293 = ldg_u32_o((0u64.wrapping_add((v95 as u64))) as *const u8, ix_on(v247, v289), 4);
										v294 = if29bf7ac1a461212(cx, fp.wrapping_add(33280), v247[0], v247[1], v81, v293[0], v293[1]);
										if v248 {
											(v297, v298) = (0u32, v198);
											'l23: loop {
												'b32: {
													v299 = (v297 == 0u32);
													if v299 {
														v308 = v269;
														break 'b32;
													} else {
														v308 = v288;
														break 'b32;
													}
												}
												'b44: {
													v310 = eq64(v308, splat64((0i64 as i64) as u64));
													v311 = and_r(v247, v310);
													v312 = bic_r(v247, v311);
													v313 = bic_r(v312, v246);
													v314 = any(&v313);
													if v314 {
														(v320, v321) = (v313, 0u32);
														'l43: loop {
															'b63: {
																v322 = any(&v320);
																if v322 {
																	v327 = clt_r(splat(v321 as u32), v238);
																	v328 = and_r(v320, v327);
																	v329 = any(&v328);
																	if v329 {
																		v332 = 8u32.wrapping_mul(v321);
																		v333 = add_r(v264, splat(v332 as u32));
																		v336 = ld_u64((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v328, v333), 1);
																		{ let c0: R<2> = splat(v321 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(33280), v328[0], v328[1], v294[0], v294[1], v294[2], v294[3], v298[0], v298[1], c0[0], c0[1], v336[0], v336[1], v336[2], v336[3]) };
																		v338 = bic_r(v328, v246);
																		v339 = any(&v338);
																		if v339 {
																			v342 = v321.wrapping_add(1u32);
																			(v320, v321) = (v338, v342);
																			continue 'l43;
																		} else {
																			break 'b63;
																		}
																	} else {
																		break 'b63;
																	}
																} else {
																	break 'b63;
																}
															}
															'b88: {
																i728e0eb191f338b1(cx, fp.wrapping_add(33280), v313[0], v313[1], v294[0], v294[1], v294[2], v294[3], v298[0], v298[1], v238[0], v238[1], v308[0], v308[1], v308[2], v308[3]);
																if v299 {
																	v347 = (-1i64 as i32);
																	break 'b88;
																} else {
																	v347 = (1i64 as i32);
																	break 'b88;
																}
															}
															v349 = lda_u64(add64(v294, splat64(600u64 as u64)), v313);
															sta_u32(add64(v294, add64(v349, cat_w(mul_r(splat(4u32 as u32), v298), R([vdupq_n_u32(0); 2])))), v313, splat(v347 as u32));
															{ let c0: R<2> = splat(v347 as u32); i547a68874960ae16(cx, fp.wrapping_add(34816), v313[0], v313[1], v294[0], v294[1], v294[2], v294[3], v298[0], v298[1], c0[0], c0[1]) };
															v358 = bsl_r(v313, add_r(v298, splat(1u32 as u32)), v298);
															v318 = v358;
															break 'b44;
														}
													} else {
														v318 = v298;
														break 'b44;
													}
												}
												if v248 {
													v360 = v297.wrapping_add(1u32);
													if v248 {
														if ((v360 < 2u32)) {
															(v297, v298) = (v360, v318);
															continue 'l23;
														} else {
															v301 = v318;
															break 'b24;
														}
													} else {
														v301 = v318;
														break 'b24;
													}
												} else {
													v301 = v318;
													break 'b24;
												}
											}
										} else {
											v301 = v198;
											break 'b24;
										}
									}
									v302 = orr_r(v246, v247);
									(v251, v252) = (v302, v301);
									break 'b18;
								} else {
									(v251, v252) = (v246, v198);
									break 'b18;
								}
							} else {
								(v251, v252) = (v184, v198);
								break 'b18;
							}
						}
						v253 = bic_r(v185, v251);
						v254 = any(&v253);
						if v254 {
							'b31: {
								v368 = i7281e4fb563cb140(cx, fp.wrapping_add(33280), v253[0], v253[1], v135, v144, v147, v121[0], v121[1], v169);
								v370 = cne_r(v368, splat(4294967295u32 as u32));
								v371 = and_r(v253, v370);
								v372 = any(&v371);
								if v372 {
									v375 = { let c0: R<4> = splat64(v81 as u64); let c1: R<4> = splat64(v138 as u64); i1af6146ad63a936d(cx, fp.wrapping_add(33280), v371[0], v371[1], c0[0], c0[1], c0[2], c0[3], v135, c1[0], c1[1], c1[2], c1[3], v141, v144, v203, v147, v150, v121[0], v121[1], v169, v171) };
									v377 = ceq_r(v375, splat(4294967295u32 as u32));
									v378 = and_r(v371, v377);
									v379 = orr_r(v251, v378);
									v380 = bic_r(v371, v379);
									v381 = any(&v380);
									if v381 {
										'b40: {
											v388 = mul_r(splat(4u32 as u32), v375);
											v391 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v388, splat(2u32 as u32))));
											v394 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v380, v391), 1);
											v395 = cat_w(v394, R([vdupq_n_u32(0); 2]));
											v398 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v388, splat(1u32 as u32))));
											v401 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v380, v398), 1);
											v404 = add64(v395, sx64(v401));
											v405 = cne_r(v252, splat(268435455u32 as u32));
											v408 = and_r(v405, cne_r(v252, splat(268435454u32 as u32)));
											v409 = and_r(v380, v408);
											v410 = any(&v409);
											if v410 {
												v413 = add_r(splat(5u32 as u32), v173);
												v417 = ldg_u32_o((0u64.wrapping_add((v95 as u64))) as *const u8, ix_on(v409, v413), 4);
												v418 = if29bf7ac1a461212(cx, fp.wrapping_add(33280), v409[0], v409[1], v81, v417[0], v417[1]);
												v419 = v418;
												(v437, v438) = (v409, 0u32);
												'l39: loop {
													'b57: {
														v439 = any(&v437);
														if v439 {
															v447 = clt_r(splat(v438 as u32), v202);
															v448 = and_r(v437, v447);
															v449 = any(&v448);
															if v449 {
																v452 = v419;
																v453 = i3f43c25f4eb32b2b(cx, fp.wrapping_add(33280), v448[0], v448[1], v81, v135, v138, v141, v144, v203, v147, v121[0], v121[1], v197[0], v197[1], v438);
																{ let c0: R<2> = splat(v438 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(33280), v448[0], v448[1], v452[0], v452[1], v452[2], v452[3], v252[0], v252[1], c0[0], c0[1], v453[0], v453[1], v453[2], v453[3]) };
																v455 = bic_r(v448, v379);
																v456 = any(&v455);
																if v456 {
																	v459 = v438.wrapping_add(1u32);
																	(v437, v438) = (v455, v459);
																	continue 'l39;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													'b80: {
														v441 = bic_r(v409, v379);
														v442 = v230;
														v443 = and_r(v441, v442);
														v444 = any(&v443);
														if v444 {
															v462 = v419;
															v463 = i6c140e532141b450(cx, fp.wrapping_add(33280), v443[0], v443[1], v81, v135, v144, v203, v147, v121[0], v121[1]);
															i728e0eb191f338b1(cx, fp.wrapping_add(33280), v443[0], v443[1], v462[0], v462[1], v462[2], v462[3], v252[0], v252[1], v202[0], v202[1], v463[0], v463[1], v463[2], v463[3]);
															break 'b80;
														} else {
															break 'b80;
														}
													}
													v467 = v419;
													v469 = eq64(v395, splat64((0i64 as i64) as u64));
													v470 = bic_r(v441, v469);
													v471 = bsl_r(v470, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
													v473 = lda_u64_o(add64(v467, splat64(600u64 as u64)), v441);
													sta_u32_o(add64(v467, add64(v473, cat_w(mul_r(splat(4u32 as u32), v252), R([vdupq_n_u32(0); 2])))), v441, v471);
													i547a68874960ae16(cx, fp.wrapping_add(34816), v441[0], v441[1], v467[0], v467[1], v467[2], v467[3], v252[0], v252[1], v471[0], v471[1]);
													break 'b40;
												}
											} else {
												break 'b40;
											}
										}
										v424 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v388, splat(3u32 as u32))));
										v427 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v380, v424), 1);
										v428 = eq64(v395, v404);
										v431 = orr_r(v428, ceq_r(v427, splat(268435455u32 as u32)));
										v432 = and_r(v380, v431);
										v433 = orr_r(v379, v432);
										v434 = bic_r(v380, v433);
										v435 = any(&v434);
										if v435 {
											'b71: {
												v482 = i7281e4fb563cb140(cx, fp.wrapping_add(35328), v434[0], v434[1], v135, v144, v147, v121[0], v121[1], v169);
												v486 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v482), splat(4u32 as u32))));
												v489 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v434, v486), 1);
												v491 = add_r(splat(5u32 as u32), and_r(v489, splat(7)));
												v495 = ldg_u32_o((0u64.wrapping_add((v95 as u64))) as *const u8, ix_on(v434, v491), 4);
												v496 = if29bf7ac1a461212(cx, fp.wrapping_add(33280), v434[0], v434[1], v81, v495[0], v495[1]);
												v497 = v496;
												v499 = lt64s(splat64((0i64 as i64) as u64), v395);
												v500 = and_r(v434, v499);
												v501 = any(&v500);
												if v501 {
													(v512, v513) = (v500, 0u32);
													'l70: loop {
														'b91: {
															v514 = any(&v512);
															if v514 {
																v532 = clt_r(splat(v513 as u32), v202);
																v533 = and_r(v512, v532);
																v534 = any(&v533);
																if v534 {
																	v537 = v497;
																	v538 = i3f43c25f4eb32b2b(cx, fp.wrapping_add(33280), v533[0], v533[1], v81, v135, v138, v141, v144, v203, v147, v121[0], v121[1], v197[0], v197[1], v513);
																	{ let c0: R<2> = splat(v513 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(33280), v533[0], v533[1], v537[0], v537[1], v537[2], v537[3], v427[0], v427[1], c0[0], c0[1], v538[0], v538[1], v538[2], v538[3]) };
																	v540 = bic_r(v533, v433);
																	v541 = any(&v540);
																	if v541 {
																		v544 = v513.wrapping_add(1u32);
																		(v512, v513) = (v540, v544);
																		continue 'l70;
																	} else {
																		break 'b91;
																	}
																} else {
																	break 'b91;
																}
															} else {
																break 'b91;
															}
														}
														v516 = bic_r(v500, v433);
														v517 = v497;
														i728e0eb191f338b1(cx, fp.wrapping_add(33280), v516[0], v516[1], v517[0], v517[1], v517[2], v517[3], v427[0], v427[1], v202[0], v202[1], v395[0], v395[1], v395[2], v395[3]);
														v520 = lda_u64_o(add64(v517, splat64(600u64 as u64)), v516);
														sta_u32_o(add64(v517, add64(v520, cat_w(mul_r(splat(4u32 as u32), v427), R([vdupq_n_u32(0); 2])))), v516, splat((-1i64 as i32) as u32));
														{ let c0: R<2> = splat((-1i64 as i32) as u32); i547a68874960ae16(cx, fp.wrapping_add(34816), v516[0], v516[1], v517[0], v517[1], v517[2], v517[3], v427[0], v427[1], c0[0], c0[1]) };
														v529 = bsl_r(v516, add_r(v427, splat(1u32 as u32)), v427);
														v506 = v529;
														break 'b71;
													}
												} else {
													v506 = v427;
													break 'b71;
												}
											}
											'b93: {
												v508 = lt64s(splat64((0i64 as i64) as u64), v404);
												v509 = and_r(v434, v508);
												v510 = any(&v509);
												if v510 {
													(v551, v552) = (v509, 0u32);
													'l92: loop {
														'b106: {
															v553 = any(&v551);
															if v553 {
																v569 = clt_r(splat(v552 as u32), v202);
																v570 = and_r(v551, v569);
																v571 = any(&v570);
																if v571 {
																	v574 = v497;
																	v575 = i3f43c25f4eb32b2b(cx, fp.wrapping_add(33280), v570[0], v570[1], v81, v135, v138, v141, v144, v203, v147, v121[0], v121[1], v197[0], v197[1], v552);
																	{ let c0: R<2> = splat(v552 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(33280), v570[0], v570[1], v574[0], v574[1], v574[2], v574[3], v506[0], v506[1], c0[0], c0[1], v575[0], v575[1], v575[2], v575[3]) };
																	v577 = bic_r(v570, v433);
																	v578 = any(&v577);
																	if v578 {
																		v581 = v552.wrapping_add(1u32);
																		(v551, v552) = (v577, v581);
																		continue 'l92;
																	} else {
																		break 'b106;
																	}
																} else {
																	break 'b106;
																}
															} else {
																break 'b106;
															}
														}
														v555 = bic_r(v509, v433);
														v556 = v497;
														i728e0eb191f338b1(cx, fp.wrapping_add(33280), v555[0], v555[1], v556[0], v556[1], v556[2], v556[3], v506[0], v506[1], v202[0], v202[1], v404[0], v404[1], v404[2], v404[3]);
														v559 = lda_u64_o(add64(v556, splat64(600u64 as u64)), v555);
														sta_u32_o(add64(v556, add64(v559, cat_w(mul_r(splat(4u32 as u32), v506), R([vdupq_n_u32(0); 2])))), v555, splat((1i64 as i32) as u32));
														{ let c0: R<2> = splat((1i64 as i32) as u32); i547a68874960ae16(cx, fp.wrapping_add(34816), v555[0], v555[1], v556[0], v556[1], v556[2], v556[3], v506[0], v506[1], c0[0], c0[1]) };
														break 'b93;
													}
												} else {
													break 'b93;
												}
											}
											v549 = orr_r(v433, v434);
											v384 = v549;
											break 'b31;
										} else {
											v384 = v433;
											break 'b31;
										}
									} else {
										v384 = v379;
										break 'b31;
									}
								} else {
									v384 = v251;
									break 'b31;
								}
							}
							v385 = bic_r(v253, v384);
							v386 = any(&v385);
							if v386 {
								v585 = ceq_r(v252, splat(268435455u32 as u32));
								v586 = and_r(v385, v585);
								v587 = orr_r(v384, v586);
								v588 = bic_r(v385, v587);
								v589 = any(&v588);
								if v589 {
									'b60: {
										v592 = (((v151 as u64)) as *const u32).read_unaligned();
										v596 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v592 as u32), v121), splat(2u32 as u32))));
										v599 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v588, v596), 1);
										v601 = v599;
										v602 = { let c0: R<4> = splat64(v135 as u64); i86312596eabef1ce(cx, fp.wrapping_add(33280), v588[0], v588[1], c0[0], c0[1], c0[2], c0[3], v144, v147, v121[0], v121[1], v169, v171) };
										v603 = { let c0: R<4> = splat64(v81 as u64); icce9cd1142157b59(cx, fp.wrapping_add(33280), v588[0], v588[1], c0[0], c0[1], c0[2], c0[3], v135, v138, v141, v144, v203, v147, v150, v121[0], v121[1], v197[0], v197[1], v602[0], v602[1], v169, v171) };
										v605 = and_r(v230, splat(if ((v219 != 0u32)) { u32::MAX } else { 0 }));
										v606 = v605;
										v607 = and_r(v588, v606);
										v608 = any(&v607);
										if v608 {
											v611 = fla((fp as u64).wrapping_add(28160), 128);
											v612 = { let c0: R<4> = splat64(v81 as u64); let c1: R<4> = splat64(v135 as u64); let c2: R<4> = splat64(v138 as u64); let c3: R<4> = splat64(v141 as u64); let c4: R<4> = splat64(v144 as u64); let c5: R<4> = splat64(v203 as u64); let c6: R<4> = splat64(v147 as u64); iafe9ad2fa0b90f41(cx, fp.wrapping_add(33280), v607[0], v607[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3], c6[0], c6[1], c6[2], c6[3], v121[0], v121[1], v197[0], v197[1], v611[0], v611[1], v611[2], v611[3]) };
											break 'b60;
										} else {
											break 'b60;
										}
									}
									'b87: {
										v615 = v601;
										v617 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v615.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
										v618 = and_r(v588, v617);
										v619 = any(&v618);
										if v619 {
											'b94: {
												v621 = (((v204 as u64)) as *const u32).read_unaligned();
												v622 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v618[0], v618[1], v81, v621);
												v623 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v81 as u64) as *const u8, (v623 as u64) as *mut u8, 176);
												v625 = mul_r(splat(8u32 as u32), v172);
												v628 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v625, splat(2u32 as u32))));
												v630 = add64(splat64(v144 as u64), cat_w(v628, R([vdupq_n_u32(0); 2])));
												v631 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v618, v628), 1);
												v632 = i6cb334fff2be9212(cx, fp.wrapping_add(40960), v618[0], v618[1], v623, v150, v603[0], v603[1], v202[0], v202[1], v631[0], v631[1]);
												v633 = mul_r(splat(8u32 as u32), v252);
												v636 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(0u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v636, 1, v618, v172);
												v642 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(1u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v642, 1, v618, v632);
												v648 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(2u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v648, 1, v618, splat(0u32 as u32));
												v654 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(3u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v654, 1, v618, splat(268435455u32 as u32));
												v660 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(4u32 as u32))));
												v662 = add64(splat64(v622 as u64), cat_w(v660, R([vdupq_n_u32(0); 2])));
												v663 = and_r(v618, v606);
												v664 = bic_r(v618, v606);
												v665 = any(&v663);
												if v665 {
													v672 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v663, v628), 1);
													v675 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v625, splat(1u32 as u32))));
													v678 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v663, v675), 1);
													v680 = { let c0: R<2> = sub_r(v678, splat(1u32 as u32)); icbbcf51a01f2d7f4(cx, fp.wrapping_add(33280), v663[0], v663[1], v81, v672[0], v672[1], v632[0], v632[1], c0[0], c0[1]) };
													v681 = lo::<2, 4>(v680);
													v684 = v681;
													break 'b94;
												} else {
													v684 = splat(v59 as u32);
													break 'b94;
												}
											}
											'b107: {
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v660, 1, v618, bsl_r(v664, splat(0u32 as u32), v684));
												v689 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(5u32 as u32))));
												v691 = add64(splat64(v622 as u64), cat_w(v689, R([vdupq_n_u32(0); 2])));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v689, 1, v618, bsl_r(v664, splat(0u32 as u32), splat(1u32 as u32)));
												v696 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(6u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v696, 1, v618, splat(0u32 as u32));
												v702 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v633, splat(7u32 as u32))));
												stg_u32_o((0u64.wrapping_add((v622 as u64))) as *mut u8, v702, 1, v618, splat(0u32 as u32));
												if v665 {
													v707 = (((v207 as u64)) as *const u32).read_unaligned();
													v708 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v663[0], v663[1], v81, v707);
													v709 = fla((fp as u64).wrapping_add(28160), 128);
													v711 = orr_r(splat(2147483648u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v173.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
													{ let c0: R<4> = splat64(v81 as u64); let c1: R<4> = splat64(v144 as u64); let c2: R<4> = splat64(v203 as u64); let c3: R<4> = splat64(v708 as u64); let c4: R<2> = splat(if false { u32::MAX } else { 0 }); let c5: R<2> = orr_r(v711, add_r(v252, splat(1u32 as u32))); ib67f17121e50b360(cx, fp.wrapping_add(33280), v663[0], v663[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], v173[0], v173[1], v709[0], v709[1], v709[2], v709[3], v202[0], v202[1], c4[0], c4[1], c5[0], c5[1]) };
													break 'b107;
												} else {
													break 'b107;
												}
											}
											v717 = orr_r(v587, v618);
											v668 = v717;
											break 'b87;
										} else {
											v668 = v587;
											break 'b87;
										}
									}
									v669 = bic_r(v588, v668);
									v670 = any(&v669);
									if v670 {
										v719 = add_r(splat(5u32 as u32), v173);
										v723 = ldg_u32_o((0u64.wrapping_add((v95 as u64))) as *const u8, ix_on(v669, v719), 4);
										v724 = if29bf7ac1a461212(cx, fp.wrapping_add(33280), v669[0], v669[1], v81, v723[0], v723[1]);
										(v727, v728) = (v669, 0u32);
										'l103: loop {
											'b114: {
												v729 = any(&v727);
												if v729 {
													v736 = clt_r(splat(v728 as u32), v202);
													v737 = and_r(v727, v736);
													v738 = any(&v737);
													if v738 {
														v741 = i3f43c25f4eb32b2b(cx, fp.wrapping_add(33280), v737[0], v737[1], v81, v135, v138, v141, v144, v203, v147, v121[0], v121[1], v197[0], v197[1], v728);
														{ let c0: R<2> = splat(v728 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(33280), v737[0], v737[1], v724[0], v724[1], v724[2], v724[3], v252[0], v252[1], c0[0], c0[1], v741[0], v741[1], v741[2], v741[3]) };
														v743 = bic_r(v737, v668);
														v744 = any(&v743);
														if v744 {
															v747 = v728.wrapping_add(1u32);
															(v727, v728) = (v743, v747);
															continue 'l103;
														} else {
															break 'b114;
														}
													} else {
														break 'b114;
													}
												} else {
													break 'b114;
												}
											}
											'b119: {
												v731 = v230;
												v732 = and_r(v669, v731);
												v733 = any(&v732);
												if v733 {
													v753 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v603), splat(2u32 as u32))));
													v756 = ldg_u32_o((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v732, v753), 1);
													{ let c0: R<4> = cat_w(sub_r(splat(4294967295u32 as u32), v756), R([vdupq_n_u32(0); 2])); i728e0eb191f338b1(cx, fp.wrapping_add(33280), v732[0], v732[1], v724[0], v724[1], v724[2], v724[3], v252[0], v252[1], v202[0], v202[1], c0[0], c0[1], c0[2], c0[3]) };
													break 'b119;
												} else {
													break 'b119;
												}
											}
											'b122: {
												v763 = lda_u64_o(add64(v724, splat64(600u64 as u64)), v669);
												sta_u32_o(add64(v724, add64(v763, cat_w(mul_r(splat(4u32 as u32), v252), R([vdupq_n_u32(0); 2])))), v669, v615);
												i547a68874960ae16(cx, fp.wrapping_add(34816), v669[0], v669[1], v724[0], v724[1], v724[2], v724[3], v252[0], v252[1], v615[0], v615[1]);
												v771 = and_r(v669, v606);
												v772 = any(&v771);
												if v772 {
													v774 = (((v207 as u64)) as *const u32).read_unaligned();
													v775 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v771[0], v771[1], v81, v774);
													v776 = fla((fp as u64).wrapping_add(28160), 128);
													v777 = (fp as u64).wrapping_add(33280);
													core::ptr::copy((v81 as u64) as *const u8, (v777 as u64) as *mut u8, 176);
													v782 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
													v785 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v771, v782), 1);
													v786 = i6cb334fff2be9212(cx, fp.wrapping_add(40960), v771[0], v771[1], v777, v150, v603[0], v603[1], v202[0], v202[1], v785[0], v785[1]);
													v787 = cne_r(v786, splat(4294967295u32 as u32));
													v788 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v173.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													{ let c0: R<4> = splat64(v81 as u64); let c1: R<4> = splat64(v144 as u64); let c2: R<4> = splat64(v203 as u64); let c3: R<4> = splat64(v775 as u64); let c4: R<2> = orr_r(v788, add_r(v252, splat(1u32 as u32))); ib67f17121e50b360(cx, fp.wrapping_add(33280), v771[0], v771[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], v173[0], v173[1], v776[0], v776[1], v776[2], v776[3], v202[0], v202[1], v787[0], v787[1], c4[0], c4[1]) };
													break 'b122;
												} else {
													break 'b122;
												}
											}
											v796 = and_r(v605, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v615.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
											v797 = and_r(v669, v796);
											v798 = any(&v797);
											if v798 {
												v800 = (((v207 as u64)) as *const u32).read_unaligned();
												v801 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v797[0], v797[1], v81, v800);
												v802 = (((v204 as u64)) as *const u32).read_unaligned();
												v803 = ifb64803d849ff25c(cx, fp.wrapping_add(33280), v797[0], v797[1], v81, v802);
												v805 = (((v803.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
												{ let c0: R<4> = splat64(v801 as u64); let c1: R<2> = splat(v805 as u32); i7d94e14a43a7d4a2(cx, fp.wrapping_add(33280), v797[0], v797[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v173[0], v173[1], v724[0], v724[1], v724[2], v724[3], v252[0], v252[1]) };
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
		}
	}
}

/// `ord_place`, called.
pub(super) unsafe extern "C" fn i50c14a4c54d94078(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u32, a3: u32, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a5 = R([a5_0, a5_1]);
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v35: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v91: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v67: R<2>;
	v0 = k;
	v11 = a4.wrapping_mul(16u32);
	v13 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(v11 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), splat(v11 as u32));
	v15 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(a4 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), splat(a4 as u32));
	v17 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
	v20 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(splat(a3 as u32), v13), splat(v11 as u32));
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, splat(v11 as u32)), splat(a3 as u32));
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), splat(a4 as u32));
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, splat(a4 as u32)), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
											v78 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = i543ca021a532d053(cx, fp.wrapping_add(7680), v71[0], v71[1], a0[0], a0[1], a0[2], a0[3], v81[0], v81[1], v20[0], v20[1]);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v91 = add_r(v31, splat(a4 as u32));
						(v30, v31, v32) = (v39, v91, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `po_arity`, called.
#[inline]
pub(super) unsafe extern "C" fn i50c69d2f6ff886bb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	v0 = k;
	v5 = (((a1 as u64)) as *const u64).read_unaligned();
	v6 = a1.wrapping_add(72u64);
	v7 = i00dca012c3621557(cx, fp.wrapping_add(11776), v0[0], v0[1], a0, v5, v6, a2);
	v8 = { let c0: R<4> = splat64(a0 as u64); iac876dae84f7ade7(cx, fp.wrapping_add(11776), v0[0], v0[1], c0[0], c0[1], c0[2], c0[3], v5, v6, v7[0], v7[1]) };
	return v8;
}

/// `member_serves`, called.
pub(super) unsafe extern "C" fn i50f054267057617d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	'b5: {
		v3 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v3, v12);
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v14), R([vdupq_n_u32(0); 2]));
				v19 = v18;
				v20 = and_r(v14, v19);
				v21 = bic_r(v14, v19);
				v22 = lda_u64(a0, v20);
				v29 = lda_u64_o(add64(v22, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v20);
				v31 = and_r(ne64(v29, splat64(0u64 as u64)), splat(1));
				v32 = any(&v21);
				if v32 {
					v37 = i3e1ca849acc2cbab(cx, fp.wrapping_add(3584), v21[0], v21[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
					v39 = bsl_r(v21, and_r(v37, splat(1)), v31);
					v42 = v39;
					break 'b6;
				} else {
					v42 = v31;
					break 'b6;
				}
			}
			v44 = bsl_r(v14, cne_r(v42, R([vdupq_n_u32(0); 2])), splat(if false { u32::MAX } else { 0 }));
			v35 = v44;
			break 'b5;
		} else {
			v35 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v35;
}

/// `consolidate_passes_items`'s chunk of every lane.
pub(super) unsafe fn i50f3179d23de8d86(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	idf08859cde55bcd8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_rfits`, called.
pub(super) unsafe extern "C" fn i50f514da56e0240c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v28: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	(v20, v21, v22, v23) = (v2, 0u32, splat(if v17 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v31 = add64(a0, splat64(176u64 as u64));
				v32 = lda_u64(v31, v20);
				v36 = lda_u32(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v20);
				v38 = clt_r(splat(v21 as u32), v36);
				v39 = and_r(v20, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						v46 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v21))) as u32));
						v47 = lda_u64(v31, v39);
						v48 = cat_w(v46, R([vdupq_n_u32(0); 2]));
						v50 = lda_u32(add64(v47, v48), v39);
						v52 = ceq_r(v50, splat(3u32 as u32));
						v53 = and_r(v39, v52);
						v54 = bic_r(v39, v52);
						v55 = any(&v53);
						if v55 {
							v58 = { let c0: R<2> = splat(v21 as u32); i6df3337434839141(cx, fp.wrapping_add(11264), v53[0], v53[1], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], c0[0], c0[1]) };
							v59 = lda_u64(v31, v53);
							v63 = lda_u32(add64(v59, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
							v66 = { let c0: R<2> = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)); i6df3337434839141(cx, fp.wrapping_add(11264), v53[0], v53[1], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], c0[0], c0[1]) };
							v68 = ne64(v58, v66);
							v69 = and_r(v53, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v22);
							v71 = orr_r(v23, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v22, v23);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v54);
						if v76 {
							'b15: {
								v78 = lda_u64(v31, v54);
								v80 = lda_u32(add64(v78, v48), v54);
								v81 = ceq_r(v80, splat(2u32 as u32));
								v83 = orr_r(v81, ceq_r(v80, splat(4u32 as u32)));
								v85 = orr_r(v83, ceq_r(v80, splat(5u32 as u32)));
								v86 = v85;
								v87 = and_r(v54, v86);
								v88 = any(&v87);
								if v88 {
									v96 = { let c0: R<2> = splat(v21 as u32); i6df3337434839141(cx, fp.wrapping_add(11264), v87[0], v87[1], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], c0[0], c0[1]) };
									v97 = i13be7da356062619(cx, fp.wrapping_add(11264), v87[0], v87[1], a0[0], a0[1], a0[2], a0[3], v46[0], v46[1]);
									v99 = bsl_r(v87, ne64(v96, v97), v85);
									v102 = v99;
									break 'b15;
								} else {
									v102 = v85;
									break 'b15;
								}
							}
							v103 = v102;
							v104 = and_r(v54, v103);
							v105 = bsl_r(v104, splat(if false { u32::MAX } else { 0 }), v74);
							v106 = orr_r(v75, v104);
							(v91, v92) = (v106, v105);
							break 'b14;
						} else {
							(v91, v92) = (v75, v74);
							break 'b14;
						}
					}
					v93 = bic_r(v39, v91);
					v94 = any(&v93);
					if v94 {
						v108 = v21.wrapping_add(1u32);
						(v20, v21, v22, v23) = (v93, v108, v92, v91);
						continue 'l1;
					} else {
						(v26, v27) = (v91, v92);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v2, v26);
		return bsl_r(v28, splat(if true { u32::MAX } else { 0 }), v27);
	}
}

/// `k0_relation`, called.
pub(super) unsafe extern "C" fn i5116a3840a999e1b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<4>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v31 = fla((fp as u64).wrapping_add(0), 4);
		v32 = (fp as u64).wrapping_add(0);
		v33 = a2.wrapping_sub(v32);
		v34 = add64(v31, splat64(v33 as u64));
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = i96c1b5cc8f01713d(cx, fp.wrapping_add(2048), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			sta_u32_o(a3, v13, a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = ib901be0e6c84ae90(cx, fp.wrapping_add(2048), v21[0], v21[1], a0[0], a0[1], a0[2], a0[3], v10[0], v10[1]);
			{ let v: R<4> = v24; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v21, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v21, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `enc_of`, called.
pub(super) unsafe extern "C" fn i513c76a836f93f2b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v1: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<4>;
	let mut v30: u64;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	'b3: {
		v1 = k;
		v12 = fla((fp as u64).wrapping_add(12544), 360);
		v13 = fla((fp as u64).wrapping_add(24064), 248);
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a2)[first(&v1) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			i3165e9cc20002d7e(cx, fp.wrapping_add(44032), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3]);
			v26 = fla((fp as u64).wrapping_add(61440), 248);
			cpyb((fp as u64).wrapping_add(24064), (fp as u64).wrapping_add(61440), &v1, 248);
			break 'b3;
		} else {
			i572628a8dfce3e9e(cx, fp.wrapping_add(44032), v1[0], v1[1], v14, v18);
			v30 = (fp as u64).wrapping_add(61440);
			cpy(at((fp as u64).wrapping_add(24064), iota(0), 248), [(v30 as u64); 8], &v1, 248);
			break 'b3;
		}
	}
	cpy(at((fp as u64).wrapping_add(12544), iota(0), 360), at((fp as u64).wrapping_add(24064), iota(0), 248), &v1, 248);
	v34 = add64(v12, splat64(248u64 as u64));
	cpy(at((fp as u64).wrapping_add(12544).wrapping_add(248u64), iota(0), 360), l64(a3), &v1, 104);
	v36 = lda_u64_o(a1, v1);
	v38 = lda_u32(add64(a3, splat64(24u64 as u64)), v1);
	v40 = lda_u32(add64(a3, splat64(28u64 as u64)), v1);
	v42 = lda_u32_o(add64(v36, splat64(36u64 as u64)), v1);
	v44 = cne_r(v42, splat(0u32 as u32));
	v45 = bic_r(v1, v44);
	v46 = bsl_r(v45, v38, v40);
	v47 = fla((fp as u64).wrapping_add(32256), 360);
	v48 = add64(v47, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(32256).wrapping_add(0u64), iota(0), 360), at((fp as u64).wrapping_add(12544).wrapping_add(0u64), iota(0), 360), &v1, 248);
	cpy(at((fp as u64).wrapping_add(32256).wrapping_add(248u64), iota(0), 360), at((fp as u64).wrapping_add(12544).wrapping_add(248u64), iota(0), 360), &v1, 104);
	stj_u32(v1, v46, |j| (((fp as u64).wrapping_add(32256).wrapping_add(352u64)).wrapping_add(j as u64 * 360)) as *mut u8);
	return ;
}

/// `atoms_find`, called.
pub(super) unsafe extern "C" fn i515670dc2730e291(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v68: R<2>;
	let mut v69: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v87: u32;
	let mut v80: bool;
	let mut v83: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v17 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v43 = (v37.wrapping_add(v40.wrapping_mul((8i64 as i32))) as u32);
	v45 = (a2.wrapping_shr(32u64 as u32) as u32);
	v47 = (((a2 as u32)) & v33);
	(v49, v50, v51) = (v47, v8, v17);
	'l1: loop {
		'b4: {
			v53 = v43.wrapping_add(8u32.wrapping_mul(v49));
			v56 = (((v18.wrapping_add(((v53 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v56 == 0u32)) {
				v59 = orr_r(v50, v3);
				(v68, v69) = (v59, 4294967295u32);
				break 'b4;
			} else {
				v61 = v56.wrapping_sub(1u32);
				v65 = (((v18.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v65 == v45)) {
					if ((v61 >= v24)) {
						if ((v61 < v29)) {
							v80 = i39bfc4b8c284e414(cx, fp.wrapping_add(4096), v3[0], v3[1], a0, v61.wrapping_sub(v24), a1);
							if v80 {
								v83 = orr_r(v50, v3);
								(v68, v69) = (v83, v61);
								break 'b4;
							} else {
								(v68, v69) = (v50, v51);
								break 'b4;
							}
						} else {
							(v68, v69) = (v50, v51);
							break 'b4;
						}
					} else {
						(v68, v69) = (v50, v51);
						break 'b4;
					}
				} else {
					(v68, v69) = (v50, v51);
					break 'b4;
				}
			}
		}
		v70 = bic_r(v3, v68);
		v71 = any(&v70);
		if v71 {
			v87 = (v49.wrapping_add(1u32) & v33);
			if v71 {
				(v49, v50, v51) = (v87, v68, v69);
				continue 'l1;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

/// `ch_has_var`, called.
pub(super) unsafe extern "C" fn i515cd416d2dffbf5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v15: bool;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v71: u32;
	'b4: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v16 = (l64(a0)[first(&v2) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a1)[first(&v2) & 7] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = add64(a0, splat64(180u64 as u64));
			v28 = lda_u32(v27, v2);
			v29 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(17408), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], v28[0], v28[1], a4[0], a4[1], c0[0], c0[1]) };
			v30 = lda_u32(v27, v2);
			v31 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(17408), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], v30[0], v30[1], a4[0], a4[1], c0[0], c0[1]) };
			v32 = i1673e0063647a0de(cx, fp.wrapping_add(9728), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v29[0], v29[1], v29[2], v29[3], v31[0], v31[1], v31[2], v31[3]);
			(v38, v39, v40, v41) = (v2, 0u32, splat(if v15 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v55 = fla((fp as u64).wrapping_add(8704), 8);
							v56 = { let c0: R<2> = splat(v39 as u32); ibe157c4ce5aac495(cx, fp.wrapping_add(9728), v51[0], v51[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], c0[0], c0[1], v55[0], v55[1], v55[2], v55[3]) };
							v57 = ceq_r(v56, splat(1u32 as u32));
							v58 = v57;
							v59 = and_r(v51, v58);
							v60 = ld64n((fp as u64).wrapping_add(8704) as u64);
							v63 = and_r(v57, eq64(v60, a5));
							v64 = and_r(v51, v63);
							v65 = bsl_r(v64, splat(if true { u32::MAX } else { 0 }), v40);
							v66 = orr_r(v41, v64);
							v67 = bic_r(v51, v66);
							v68 = any(&v67);
							if v68 {
								v71 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v67, v71, v65, v66);
								continue 'l3;
							} else {
								(v44, v45) = (v66, v65);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v2, v44);
				v47 = bsl_r(v46, splat(if false { u32::MAX } else { 0 }), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = ia58b58013c06fa0a(cx, fp.wrapping_add(0), v2[0], v2[1], v16, v20, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a5[0], a5[1], a5[2], a5[3]);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `wv_match_bound`, called.
pub(super) unsafe extern "C" fn i520bde2f87c03b35(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v59: R<2>;
	let mut v65: bool;
	let mut v60: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	'b5: {
		v1 = k;
		v16 = i41d37247f8bc5d7d(cx, fp.wrapping_add(3584), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a5[0], a5[1]);
		v17 = lo::<2, 4>(v16);
		v19 = lo::<2, 4>(shr64(v16, (32u64 as u32) % 64));
		v21 = ceq_r(v19, splat(1u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = ceq_r(v19, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v36 = lda_u32(add64(add64(a1, splat64(40u64 as u64)), splat64(4u64 as u64)), v28);
					v37 = bsl_r(v28, v36, splat(1u32 as u32));
					v38 = orr_r(v22, v28);
					(v41, v42) = (v38, v37);
					break 'b6;
				} else {
					(v41, v42) = (v22, splat(1u32 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v23, v41);
			v44 = any(&v43);
			if v44 {
				'b12: {
					v47 = ceq_r(v19, splat(2u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v52 = add64(a1, splat64(8u64 as u64));
						v53 = lda_u64(v52, v48);
						v54 = add64(a1, splat64(40u64 as u64));
						v55 = lda_u64(v52, v48);
						v56 = i36e133f8e901fe8a(cx, fp.wrapping_add(4608), v48[0], v48[1], v53[0], v53[1], v53[2], v53[3], v54[0], v54[1], v54[2], v54[3], v55[0], v55[1], v55[2], v55[3], v17[0], v17[1]);
						(v62, v63, v64) = (v48, v56, splat(0u32 as u32));
						'l11: loop {
							v65 = any(&v62);
							if v65 {
								v68 = cne_r(v63, splat(4294967295u32 as u32));
								v69 = and_r(v62, v68);
								v70 = any(&v69);
								if v70 {
									v74 = bsl_r(v69, add_r(v64, splat(1u32 as u32)), v64);
									v75 = bic_r(v69, v41);
									v76 = any(&v75);
									if v76 {
										v79 = i0647fb5abfb72aa3(cx, fp.wrapping_add(3584), v75[0], v75[1], a1[0], a1[1], a1[2], a1[3], v17[0], v17[1], v63[0], v63[1]);
										(v62, v63, v64) = (v75, v79, v74);
										continue 'l11;
									} else {
										v59 = v74;
										break 'b12;
									}
								} else {
									v59 = v64;
									break 'b12;
								}
							} else {
								v59 = v64;
								break 'b12;
							}
						}
					} else {
						v59 = splat(0u32 as u32);
						break 'b12;
					}
				}
				v60 = bsl_r(v43, v59, v42);
				v32 = v60;
				break 'b5;
			} else {
				v32 = v42;
				break 'b5;
			}
		} else {
			v32 = splat(1u32 as u32);
			break 'b5;
		}
	}
	return v32;
}

