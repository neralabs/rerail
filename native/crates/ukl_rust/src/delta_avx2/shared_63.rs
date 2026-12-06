//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `uglycl_gate_run_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id24781b02cadfc4a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v36: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v111: u32;
	let mut v113: u32;
	let mut v115: u32;
	let mut v134: R<1>;
	let mut v121: u32;
	let mut v123: u32;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v211: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v226: R<1>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v310: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v278: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v352: R<1>;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<1>;
	let mut v360: R<2>;
	let mut v362: R<1>;
	let mut v363: u32;
	let mut v364: u32;
	let mut v365: u32;
	let mut v366: u32;
	let mut v348: R<1>;
	let mut v349: R<1>;
	v5 = k;
	v36 = R([vdupq_n_u32(0); 1]);
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(25088), v5);
	v60 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(25088), v5, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(25088), v5, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = v82.wrapping_add(360u64);
			v84 = (((v83 as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v5, v104);
			v106 = bic_r(v5, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = (((v74 as u64)) as *const u32).read_unaligned();
					v111 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v113 = 320u32.wrapping_add(4u32.wrapping_mul(v109));
					v115 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v113 > v115)) {
						v134 = splat(4u32 as u32);
						break 'b12;
					} else {
						v121 = 320u32.wrapping_add(4u32.wrapping_mul(v111));
						v123 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v121 > v123)) {
							v134 = splat(4u32 as u32);
							break 'b12;
						} else {
							v128 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v129 = i3da52405010071fc(cx, fp.wrapping_add(25088), v106, v57, v128);
							v131 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v132 = i3da52405010071fc(cx, fp.wrapping_add(25088), v106, v57, v131);
							(v136, v137, v138, v139, v140) = (v106, splat(0u32 as u32), splat(0u32 as u32), v36, splat(0u32 as u32));
							'l17: loop {
								v141 = any(&v136);
								if v141 {
									v144 = clt_r(v137, splat(v109 as u32));
									v145 = and_r(v136, v144);
									v146 = any(&v145);
									if v146 {
										'b28: {
											v150 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v137));
											v153 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v145, v150), 1);
											v154 = ceq_r(v153, splat(1u32 as u32));
											v155 = ceq_r(v153, splat(2u32 as u32));
											v156 = orr_r(v154, v155);
											v157 = ceq_r(v153, splat(3u32 as u32));
											v159 = orr_r(v156, v157);
											v160 = and_r(v145, v159);
											v161 = any(&v160);
											if v161 {
												v164 = add_r(v137, splat(1u32 as u32));
												v166 = cge_r(v164, splat(v109 as u32));
												v167 = and_r(v160, v166);
												v168 = bsl_r(v167, splat(2u32 as u32), v138);
												v169 = orr_r(v139, v167);
												v170 = bic_r(v160, v169);
												v171 = bic_r(v170, v105);
												v172 = any(&v171);
												if v172 {
													'b35: {
														v186 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v164));
														v189 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v171, v186), 1);
														v191 = bsl_r(v171, add_r(v137, splat(2u32 as u32)), v137);
														v192 = v157;
														v193 = and_r(v171, v192);
														v194 = bic_r(v171, v192);
														v195 = any(&v193);
														if v195 {
															v199 = ceq_r(v140, splat(0u32 as u32));
															v200 = and_r(v193, v199);
															v201 = bsl_r(v200, splat(3u32 as u32), v168);
															v202 = orr_r(v169, v200);
															v203 = bic_r(v193, v202);
															v204 = bic_r(v203, v105);
															v205 = any(&v204);
															if v205 {
																v214 = bsl_r(v204, sub_r(v140, splat(1u32 as u32)), v140);
																v216 = cge_r(v189, splat(v111 as u32));
																v217 = and_r(v204, v216);
																v218 = bsl_r(v217, splat(4u32 as u32), v201);
																v219 = orr_r(v202, v217);
																v220 = bic_r(v204, v219);
																v221 = bic_r(v220, v105);
																v222 = any(&v221);
																if v222 {
																	v226 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v189));
																	v228 = add64(splat64(v132 as u64), cat_w(v226, R([vdupq_n_u32(0); 1])));
																	v229 = fla((fp as u64).wrapping_add(21248), 4);
																	v231 = mul64(cat_w(v214, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v233 = lda_u32(add64(v229, shl64(v231, (5u64 as u32) % 64)), v221);
																	{ let i = words1(v226); stj_u32(v221, v233, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v208, v209, v210) = (v214, v218, v219);
																	break 'b35;
																} else {
																	(v208, v209, v210) = (v214, v218, v219);
																	break 'b35;
																}
															} else {
																(v208, v209, v210) = (v140, v201, v202);
																break 'b35;
															}
														} else {
															(v208, v209, v210) = (v140, v168, v169);
															break 'b35;
														}
													}
													'b48: {
														v211 = any(&v194);
														if v211 {
															v238 = ceq_r(v208, splat(16u32 as u32));
															v239 = and_r(v194, v238);
															v240 = bsl_r(v239, splat(3u32 as u32), v209);
															v241 = orr_r(v210, v239);
															v242 = bic_r(v194, v241);
															v243 = bic_r(v242, v105);
															v244 = any(&v243);
															if v244 {
																v255 = and_r(v155, cge_r(v189, splat(v111 as u32)));
																v256 = and_r(v243, v255);
																v257 = bsl_r(v256, splat(4u32 as u32), v240);
																v258 = orr_r(v241, v256);
																v259 = bic_r(v243, v258);
																v260 = bic_r(v259, v105);
																v261 = any(&v260);
																if v261 {
																	v264 = fla((fp as u64).wrapping_add(21248), 4);
																	v266 = mul64(cat_w(v208, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v267 = add64(v264, shl64(v266, (5u64 as u32) % 64));
																	v268 = v154;
																	v269 = bic_r(v260, v268);
																	v271 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v189));
																	v274 = ld_u32(base_on(&v269, 0u64.wrapping_add((v132 as u64))), ix_on(v269, v271), 1);
																	{ let v = bsl_r(v269, v274, v189); sta_u32(v267, v260, v); }
																	v278 = bsl_r(v260, add_r(v208, splat(1u32 as u32)), v208);
																	(v247, v248, v249) = (v258, v278, v257);
																	break 'b48;
																} else {
																	(v247, v248, v249) = (v258, v208, v257);
																	break 'b48;
																}
															} else {
																(v247, v248, v249) = (v241, v208, v240);
																break 'b48;
															}
														} else {
															(v247, v248, v249) = (v210, v208, v209);
															break 'b48;
														}
													}
													v250 = bic_r(v171, v247);
													v251 = bic_r(v250, v105);
													(v175, v176, v177, v178, v179) = (v247, v251, v191, v248, v249);
													break 'b28;
												} else {
													(v175, v176, v177, v178, v179) = (v169, v36, v137, v140, v168);
													break 'b28;
												}
											} else {
												(v175, v176, v177, v178, v179) = (v139, v36, v137, v140, v138);
												break 'b28;
											}
										}
										'b38: {
											v180 = bic_r(v145, v175);
											v181 = bic_r(v180, v176);
											v182 = bic_r(v181, v105);
											v183 = any(&v182);
											if v183 {
												'b45: {
													v282 = bsl_r(v182, add_r(v177, splat(1u32 as u32)), v177);
													v284 = ceq_r(v153, splat(19u32 as u32));
													v285 = and_r(v182, v284);
													v286 = bic_r(v182, v284);
													v287 = any(&v285);
													if v287 {
														v298 = ceq_r(v178, splat(0u32 as u32));
														v299 = and_r(v285, v298);
														v300 = bsl_r(v299, splat(3u32 as u32), v179);
														v301 = orr_r(v175, v299);
														v302 = bic_r(v285, v301);
														v303 = bic_r(v302, v176);
														v304 = bic_r(v303, v105);
														v305 = any(&v304);
														if v305 {
															v312 = fla((fp as u64).wrapping_add(21248), 4);
															v315 = mul64(cat_w(sub_r(v178, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
															v316 = add64(v312, shl64(v315, (5u64 as u32) % 64));
															v317 = lda_u32(v316, v304);
															v319 = ceq_r(v317, splat(0u32 as u32));
															v320 = bic_r(v304, v319);
															{ let v = bsl_r(v320, splat(0u32 as u32), splat(1u32 as u32)); sta_u32(v316, v304, v); }
															(v308, v309) = (v300, v301);
															break 'b45;
														} else {
															(v308, v309) = (v300, v301);
															break 'b45;
														}
													} else {
														(v308, v309) = (v179, v175);
														break 'b45;
													}
												}
												v310 = any(&v286);
												if v310 {
													'b57: {
														v325 = cge_r(v153, splat(4u32 as u32));
														v328 = and_r(v325, cle_r(v153, splat(18u32 as u32)));
														v329 = and_r(v286, v328);
														v330 = bic_r(v286, v328);
														v331 = any(&v329);
														if v331 {
															v335 = clt_r(v178, splat(2u32 as u32));
															v336 = and_r(v329, v335);
															v337 = bsl_r(v336, splat(3u32 as u32), v308);
															v338 = orr_r(v309, v336);
															v339 = bic_r(v329, v338);
															v340 = bic_r(v339, v176);
															v341 = bic_r(v340, v105);
															v342 = any(&v341);
															if v342 {
																v352 = bsl_r(v341, sub_r(v178, splat(1u32 as u32)), v178);
																v353 = fla((fp as u64).wrapping_add(21248), 4);
																v356 = mul64(cat_w(sub_r(v352, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																v357 = add64(v353, shl64(v356, (5u64 as u32) % 64));
																v358 = lda_u32(v357, v341);
																v360 = mul64(cat_w(v352, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																v362 = lda_u32(add64(v353, shl64(v360, (5u64 as u32) % 64)), v341);
																v363 = (words1(v153)[first(&v341) & 7] as u32);
																v364 = (words1(v358)[first(&v341) & 7] as u32);
																v365 = (words1(v362)[first(&v341) & 7] as u32);
																v366 = ib7be6f6affccec88(cx, fp.wrapping_add(25088), v341, v363, v364, v365);
																{ let v = splat(v366 as u32); sta_u32(v357, v341, v); }
																(v345, v346, v347) = (v337, v338, v352);
																break 'b57;
															} else {
																(v345, v346, v347) = (v337, v338, v178);
																break 'b57;
															}
														} else {
															(v345, v346, v347) = (v308, v309, v178);
															break 'b57;
														}
													}
													v348 = bsl_r(v330, splat(1u32 as u32), v345);
													v349 = orr_r(v346, v330);
													(v290, v291, v292, v293) = (v349, v282, v348, v347);
													break 'b38;
												} else {
													(v290, v291, v292, v293) = (v309, v282, v308, v178);
													break 'b38;
												}
											} else {
												(v290, v291, v292, v293) = (v175, v177, v179, v178);
												break 'b38;
											}
										}
										v294 = bic_r(v145, v290);
										v295 = bic_r(v294, v105);
										(v136, v137, v138, v139, v140) = (v295, v291, v292, v290, v293);
										continue 'l17;
									} else {
										v134 = v138;
										break 'b12;
									}
								} else {
									v134 = v138;
									break 'b12;
								}
							}
						}
					}
				}
				if v107 {
					v371 = cne_r(v134, splat(0u32 as u32));
					v372 = and_r(v106, v371);
					v373 = any(&v372);
					if v373 {
						(((v83 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v134))[last(&v372)] as u32));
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
		}
	}
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id25643ddb517232e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v337: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<1>;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v380: bool;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v459: R<2>;
	let mut v460: R<1>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v174: R<2>;
	let mut v178: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<1>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v395: R<2>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v480: R<2>;
	let mut v481: u64;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v488: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v403: R<1>;
	let mut v510: R<2>;
	let mut v514: R<2>;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v211: R<2>;
	let mut v215: R<2>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v415: R<2>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: u64;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v227: bool;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v547: R<2>;
	let mut v551: R<2>;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v436: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v624: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v562: bool;
	let mut v627: R<2>;
	let mut v628: u64;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v625: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v636: R<2>;
	let mut v640: R<2>;
	let mut v652: bool;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v589: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: bool;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: bool;
	let mut v673: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: bool;
	let mut v288: R<2>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v310: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v682: R<1>;
	let mut v684: R<1>;
	let mut v687: R<1>;
	let mut v735: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v610: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v742: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v692: R<1>;
	let mut v694: R<1>;
	let mut v697: R<1>;
	let mut v750: R<2>;
	let mut v751: u64;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: bool;
	let mut v759: R<2>;
	let mut v763: R<2>;
	let mut v771: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v786: bool;
	let mut v777: R<1>;
	let mut v778: bool;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v909: R<1>;
	let mut v910: u32;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v718: R<1>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: u64;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: bool;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v914: bool;
	let mut v808: R<2>;
	let mut v812: R<2>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v821: R<1>;
	let mut v822: u32;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: bool;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v826: bool;
	let mut v935: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: bool;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: bool;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: bool;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v948: R<1>;
	let mut v847: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: bool;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: bool;
	let mut v953: R<1>;
	let mut v955: R<1>;
	let mut v958: R<1>;
	let mut v858: R<1>;
	let mut v860: R<1>;
	let mut v863: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: bool;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: bool;
	let mut v963: R<1>;
	let mut v965: R<1>;
	let mut v968: R<1>;
	let mut v868: R<1>;
	let mut v870: R<1>;
	let mut v873: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v878: R<1>;
	let mut v880: R<1>;
	let mut v883: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v982: R<1>;
	let mut v983: bool;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: bool;
	let mut v989: u32;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v897: R<1>;
	let mut v898: bool;
	let mut v904: u32;
	'b5: {
		v3 = k;
		v15 = 0u32;
		v32 = add64(a0, splat64(184u64 as u64));
		v33 = lda_u64(v32, v3);
		v34 = add64(a0, splat64(176u64 as u64));
		v35 = lda_u64(v34, v3);
		v39 = lda_u32_o(add64(v35, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v40 = idebbd5fad8a1e61e(cx, fp.wrapping_add(37376), v3, v33, v39);
		v42 = ceq_r(v40, splat(4294967295u32 as u32));
		v43 = and_r(v3, v42);
		v44 = bic_r(v3, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v47 = lda_u64(v34, v44);
				v49 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v51 = lda_u32_o(add64(v47, v49), v44);
				v55 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v51.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v56 = and_r(v44, v55);
				v57 = any(&v56);
				if v57 {
					'b11: {
						v62 = lda_u64(v34, v56);
						v64 = lda_u32_o(add64(v62, v49), v56);
						v66 = and_r(R(core::array::from_fn(|r| vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v67 = add64(a0, splat64(192u64 as u64));
						v68 = lda_u64(v67, v56);
						v69 = lda_u64(v67, v56);
						v71 = lda_u32_o(add64(v69, splat64(324u64 as u64)), v56);
						v78 = lda_u32_o(add64(v68, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v71, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v56);
						v80 = i27cd8a26c8187e5d(cx, fp.wrapping_add(37376), v56, a0, a1, v40, v66, v78);
						v81 = lda_u64(v32, v56);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = if46f4198d99b8321(cx, fp.wrapping_add(37376), v56, v81, v82, v40);
						v85 = ceq_r(v80, splat(4294967295u32 as u32));
						v86 = and_r(v56, v85);
						v87 = any(&v86);
						if v87 {
							'b14: {
								v97 = cne_r(v83, splat(4294967295u32 as u32));
								v98 = and_r(v86, v97);
								v99 = bic_r(v86, v97);
								v100 = any(&v98);
								if v100 {
									v108 = id55077e26343e041(cx, fp.wrapping_add(37376), v98, a0, a1, a2, v83, a3, splat64(a4 as u64), splat(a5 as u32), splat(0u32 as u32));
									v111 = v108;
									break 'b14;
								} else {
									v111 = splat(v15 as u32);
									break 'b14;
								}
							}
							v113 = bsl_r(v86, bsl_r(v99, splat(0u32 as u32), v111), splat(0u32 as u32));
							v114 = orr_r(v43, v86);
							(v103, v104) = (v114, v113);
							break 'b11;
						} else {
							(v103, v104) = (v43, splat(0u32 as u32));
							break 'b11;
						}
					}
					v105 = bic_r(v56, v103);
					v106 = any(&v105);
					if v106 {
						v116 = lda_u64(v34, v105);
						v118 = lda_u32_o(add64(v116, v49), v105);
						v121 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v118.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v122 = lda_u64(v32, v105);
						v129 = lda_u32_o(add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v105);
						v130 = ceq_r(v129, splat(4294967295u32 as u32));
						v132 = and_r(v121, v130);
						v133 = and_r(v105, v132);
						v134 = bsl_r(v133, splat(0u32 as u32), v104);
						v135 = orr_r(v103, v133);
						v136 = bic_r(v105, v135);
						v137 = any(&v136);
						if v137 {
							'b31: {
								v140 = v121;
								v141 = and_r(v136, v140);
								v142 = bic_r(v136, v140);
								v143 = any(&v141);
								if v143 {
									v146 = v130;
									v147 = bic_r(v141, v146);
									v148 = any(&v147);
									if v148 {
										'b45: {
											v165 = fla((fp as u64).wrapping_add(43264), 80);
											v166 = (l64(a0)[first(&v147) & 7] as u64);
											v168 = eq64(a0, splat64(v166 as u64));
											v169 = bic_r(v147, v168);
											v170 = any(&v169);
											if v170 {
												ibf8242a6f9f59cd7(cx, fp.wrapping_add(46592), v147, a0, v129);
												v174 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v147, 80);
												break 'b45;
											} else {
												iab01d58d32b19110(cx, fp.wrapping_add(46592), v147, v166, v129);
												v178 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v147, 80);
												break 'b45;
											}
										}
										v182 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v183 = bsl_r(v147, v182, splat(0u32 as u32));
										v151 = v183;
										break 'b31;
									} else {
										v151 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v151 = splat(v15 as u32);
									break 'b31;
								}
							}
							'b46: {
								v152 = bsl_r(v142, splat(0u32 as u32), v151);
								v153 = lda_u64(v32, v136);
								v154 = if46f4198d99b8321(cx, fp.wrapping_add(37376), v136, v153, v82, v40);
								v155 = lda_u64(v34, v136);
								v157 = lda_u32_o(add64(v155, v49), v136);
								v160 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v157.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v161 = v160;
								v162 = and_r(v136, v161);
								v163 = any(&v162);
								if v163 {
									v185 = lda_u64(v67, v162);
									v186 = lda_u64(v67, v162);
									v188 = lda_u32_o(add64(v186, splat64(324u64 as u64)), v162);
									v195 = lda_u32_o(add64(v185, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v188, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v162);
									v198 = bsl_r(v162, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v195.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v160);
									v201 = v198;
									break 'b46;
								} else {
									v201 = v160;
									break 'b46;
								}
							}
							'b58: {
								v202 = fla((fp as u64).wrapping_add(12544), 368);
								v203 = fla((fp as u64).wrapping_add(24320), 368);
								v204 = (l64(a0)[first(&v136) & 7] as u64);
								v206 = eq64(a0, splat64(v204 as u64));
								v207 = bic_r(v136, v206);
								v208 = any(&v207);
								if v208 {
									i6bb886342847d0f0(cx, fp.wrapping_add(37376), v136, a0, a1, a2, v40, v80);
									v211 = fla((fp as u64).wrapping_add(72192), 368);
									cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v136, 368);
									break 'b58;
								} else {
									i6aa45b1ac82375c6(cx, fp.wrapping_add(37376), v136, v204, a1, a2, v40, v80);
									v215 = fla((fp as u64).wrapping_add(72192), 368);
									cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v136, 368);
									break 'b58;
								}
							}
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v136, 368);
							ifedd88c1629030f6(cx, fp.wrapping_add(37376), v136, a0, a1, v202, v40, v154);
							v220 = i16ba363be5b10c8e(cx, fp.wrapping_add(37376), v136, v202);
							(v222, v223, v224, v225, v226) = (v136, v220, v135, splat(0u32 as u32), v134);
							'l64: loop {
								'b81: {
									v227 = any(&v222);
									if v227 {
										v236 = cne_r(v223, splat(4294967295u32 as u32));
										v237 = and_r(v222, v236);
										v238 = any(&v237);
										if v238 {
											'b97: {
												v241 = and_r(v237, v140);
												v242 = any(&v241);
												if v242 {
													'b106: {
														v245 = cge_r(v223, v152);
														v246 = v245;
														v247 = bic_r(v241, v246);
														v248 = any(&v247);
														if v248 {
															v258 = i5866c96a60c2fac4(cx, fp.wrapping_add(37376), v247, a0, v129, v223);
															v260 = bsl_r(v247, ceq_r(v258, R([vdupq_n_u32(0); 1])), v245);
															v263 = v260;
															break 'b106;
														} else {
															v263 = v245;
															break 'b106;
														}
													}
													v264 = bsl_r(v241, v263, v121);
													v251 = v264;
													break 'b97;
												} else {
													v251 = v121;
													break 'b97;
												}
											}
											'b117: {
												v252 = v251;
												v253 = and_r(v237, v252);
												v254 = bic_r(v237, v253);
												v255 = bic_r(v254, v224);
												v256 = any(&v255);
												if v256 {
													v266 = i86c213e55177c55e(cx, fp.wrapping_add(37376), v255, a0, a1, a2, v40, v80, v223);
													v268 = ceq_r(v266, R([vdupq_n_u32(0); 1]));
													v269 = and_r(v255, v268);
													v270 = orr_r(v253, v269);
													v271 = bic_r(v255, v270);
													v272 = bic_r(v271, v224);
													v273 = any(&v272);
													if v273 {
														'b132: {
															v282 = cne_r(v154, splat(4294967295u32 as u32));
															v283 = v282;
															v284 = and_r(v272, v283);
															v285 = any(&v284);
															if v285 {
																v288 = lda_u64(v32, v284);
																v289 = i7480e295143cea52(cx, fp.wrapping_add(37376), v284, a0, v288, v82, v40, v154, v80, v223, v201);
																v291 = bsl_r(v284, ceq_r(v289, R([vdupq_n_u32(0); 1])), v282);
																v294 = v291;
																break 'b132;
															} else {
																v294 = v282;
																break 'b132;
															}
														}
														v295 = v294;
														v296 = and_r(v272, v295);
														v297 = orr_r(v270, v296);
														v298 = bic_r(v272, v297);
														v299 = bic_r(v298, v224);
														v300 = any(&v299);
														if v300 {
															v302 = id09d285dfbe573e3(cx, fp.wrapping_add(37376), v299, a0, a1, a2, v223, splat((1i64 as i32) as u32), splat64(a4 as u64), splat(a5 as u32), v225);
															v303 = bsl_r(v299, v302, v225);
															if a3 {
																v306 = bsl_r(v299, v302, v226);
																v307 = orr_r(v224, v299);
																(v276, v277, v278) = (v307, v303, v306);
																break 'b117;
															} else {
																(v276, v277, v278) = (v224, v303, v226);
																break 'b117;
															}
														} else {
															(v276, v277, v278) = (v224, v225, v226);
															break 'b117;
														}
													} else {
														(v276, v277, v278) = (v224, v225, v226);
														break 'b117;
													}
												} else {
													(v276, v277, v278) = (v224, v225, v226);
													break 'b117;
												}
											}
											v279 = bic_r(v237, v276);
											v280 = any(&v279);
											if v280 {
												v310 = i16ba363be5b10c8e(cx, fp.wrapping_add(37376), v279, v202);
												(v222, v223, v224, v225, v226) = (v279, v310, v276, v277, v278);
												continue 'l64;
											} else {
												(v229, v230, v231) = (v276, v277, v278);
												break 'b81;
											}
										} else {
											(v229, v230, v231) = (v224, v225, v226);
											break 'b81;
										}
									} else {
										(v229, v230, v231) = (v224, v225, v226);
										break 'b81;
									}
								}
								v232 = bic_r(v136, v229);
								v233 = any(&v232);
								if v233 {
									'b109: {
										v314 = cne_r(v154, splat(4294967295u32 as u32));
										v315 = and_r(v232, v314);
										v316 = bic_r(v232, v314);
										v317 = any(&v315);
										if v317 {
											v320 = id55077e26343e041(cx, fp.wrapping_add(37376), v315, a0, a1, a2, v154, a3, splat64(a4 as u64), splat(a5 as u32), v230);
											v323 = v320;
											break 'b109;
										} else {
											v323 = splat(v15 as u32);
											break 'b109;
										}
									}
									v325 = bsl_r(v232, bsl_r(v316, v230, v323), v231);
									v326 = orr_r(v229, v232);
									(v90, v91, v92) = (v326, v325, v230);
									break 'b8;
								} else {
									(v90, v91, v92) = (v229, v231, v230);
									break 'b8;
								}
							}
						} else {
							(v90, v91, v92) = (v135, v134, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v90, v91, v92) = (v103, v104, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v90, v91, v92) = (v43, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v93 = bic_r(v44, v90);
			v94 = any(&v93);
			if v94 {
				'b23: {
					v328 = lda_u64(v32, v93);
					v329 = add64(a0, splat64(200u64 as u64));
					v330 = i5d583e901cbdaf14(cx, fp.wrapping_add(37376), v93, v328, v329, v40);
					v332 = cne_r(v330, splat(4294967295u32 as u32));
					v333 = and_r(v93, v332);
					v334 = any(&v333);
					if v334 {
						v337 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v329), &v333, 56);
						v339 = fla((fp as u64).wrapping_add(37384), 56);
						v340 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v345 = lda_u32_o(add64(v340, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v330)), R([vdupq_n_u32(0); 1]))), v333);
						v346 = i912142b582c92c20(cx, fp.wrapping_add(37376), v333, v329, v330);
						v348 = cge_r(v345, v346);
						v349 = and_r(v333, v348);
						v350 = bsl_r(v349, splat(0u32 as u32), v91);
						v351 = orr_r(v90, v349);
						v352 = bic_r(v333, v351);
						v353 = any(&v352);
						if v353 {
							v362 = fla((fp as u64).wrapping_add(43008), 56);
							cpy(at((fp as u64).wrapping_add(43008), iota(0), 56), l64(v329), &v352, 56);
							v364 = ld_u64(((fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v365 = fla((fp as u64).wrapping_add(43040), 56);
							v366 = ld_u32(((fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v371 = lda_u32_o(add64(v364, mul64(cat_w(add_r(v366, v330), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v352);
							v372 = idc409084c52b5dc6(cx, fp.wrapping_add(45568), v352, a0, v371);
							(v375, v376, v377, v378, v379) = (v352, v345, v351, v92, v350);
							'l26: loop {
								'b42: {
									v380 = any(&v375);
									if v380 {
										v390 = clt_r(v376, v346);
										v391 = and_r(v375, v390);
										v392 = any(&v391);
										if v392 {
											'b54: {
												v395 = i7078b09201ec8cd3(cx, fp.wrapping_add(37376), v391, a0);
												v397 = ne64(v395, splat64(0u64 as u64));
												v398 = and_r(v391, v397);
												v399 = any(&v398);
												if v399 {
													{ let a = l64(add64(v395, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v398); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
													break 'b54;
												} else {
													break 'b54;
												}
											}
											'b67: {
												v406 = i5231f6502814951f(cx, fp.wrapping_add(37376), v391, a0, a1, a2, v372, v376);
												v408 = ceq_r(v406, R([vdupq_n_u32(0); 1]));
												v409 = and_r(v391, v408);
												v410 = bic_r(v391, v409);
												v411 = bic_r(v410, v377);
												v412 = any(&v411);
												if v412 {
													v415 = lda_u64(add64(v372, splat64(600u64 as u64)), v411);
													v421 = lda_u32(add64(v372, add64(v415, cat_w(mul_r(splat(4u32 as u32), v376), R([vdupq_n_u32(0); 1])))), v411);
													v422 = id09d285dfbe573e3(cx, fp.wrapping_add(37376), v411, a0, a1, a2, v376, v421, splat64(a4 as u64), splat(a5 as u32), v378);
													v423 = bsl_r(v411, v422, v378);
													if a3 {
														v432 = bsl_r(v411, v422, v379);
														v433 = orr_r(v377, v411);
														(v426, v427, v428) = (v433, v423, v432);
														break 'b67;
													} else {
														(v426, v427, v428) = (v377, v423, v379);
														break 'b67;
													}
												} else {
													(v426, v427, v428) = (v377, v378, v379);
													break 'b67;
												}
											}
											v429 = bic_r(v391, v426);
											v430 = any(&v429);
											if v430 {
												v436 = add_r(v376, splat(1u32 as u32));
												(v375, v376, v377, v378, v379) = (v429, v436, v426, v427, v428);
												continue 'l26;
											} else {
												(v382, v383, v384) = (v426, v427, v428);
												break 'b42;
											}
										} else {
											(v382, v383, v384) = (v377, v378, v379);
											break 'b42;
										}
									} else {
										(v382, v383, v384) = (v377, v378, v379);
										break 'b42;
									}
								}
								v385 = bic_r(v352, v382);
								v386 = bsl_r(v385, v383, v384);
								v387 = orr_r(v382, v385);
								(v356, v357, v358) = (v387, v386, v383);
								break 'b23;
							}
						} else {
							(v356, v357, v358) = (v351, v350, v92);
							break 'b23;
						}
					} else {
						(v356, v357, v358) = (v90, v91, v92);
						break 'b23;
					}
				}
				v359 = bic_r(v93, v356);
				v360 = any(&v359);
				if v360 {
					v439 = fla((fp as u64).wrapping_add(37376), 56);
					cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v329), &v359, 56);
					v441 = fla((fp as u64).wrapping_add(37416), 56);
					v442 = ld_u32(((fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v443 = cle_r(v442, splat(1u32 as u32));
					v444 = v443;
					v445 = bic_r(v359, v444);
					v446 = fla((fp as u64).wrapping_add(37420), 56);
					v447 = ld_u32(((fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v451 = ceq_r(orr_r(v443, ceq_r(v447, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v452 = and_r(v359, v451);
					v453 = bsl_r(v452, splat(0u32 as u32), v357);
					v454 = orr_r(v356, v452);
					v455 = bic_r(v359, v454);
					v456 = any(&v455);
					if v456 {
						'b51: {
							v459 = lda_u64(v32, v455);
							v460 = mul_r(splat(8u32 as u32), v40);
							v466 = lda_u32_o(add64(v459, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v460, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v455);
							v467 = lda_u64(v32, v455);
							v473 = lda_u32_o(add64(v467, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v460, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v455);
							v474 = ceq_r(v466, splat(4294967295u32 as u32));
							v475 = v474;
							v476 = bic_r(v455, v475);
							v477 = any(&v476);
							if v477 {
								'b55: {
									v480 = fla((fp as u64).wrapping_add(43264), 80);
									v481 = (l64(a0)[first(&v476) & 7] as u64);
									v483 = eq64(a0, splat64(v481 as u64));
									v484 = bic_r(v476, v483);
									v485 = any(&v484);
									if v485 {
										ibf8242a6f9f59cd7(cx, fp.wrapping_add(46592), v476, a0, v466);
										v510 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v476, 80);
										break 'b55;
									} else {
										iab01d58d32b19110(cx, fp.wrapping_add(46592), v476, v481, v466);
										v514 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v476, 80);
										break 'b55;
									}
								}
								v518 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v519 = bsl_r(v476, v518, splat(0u32 as u32));
								v488 = v519;
								break 'b51;
							} else {
								v488 = splat(0u32 as u32);
								break 'b51;
							}
						}
						'b63: {
							v489 = lda_u64(v34, v455);
							v491 = lda_u32_o(add64(v489, v49), v455);
							v495 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v491.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v496 = bic_r(v455, v495);
							v498 = bsl_r(v496, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v499 = i47ea6a4079302792(cx, fp.wrapping_add(37376), v455, a0, a1);
							v500 = v498;
							v501 = i12a4f5b57a0cb01b(cx, fp.wrapping_add(37376), v455, v329, v500, v499);
							v502 = sub_r(R([vdupq_n_u32(0); 1]), v500);
							v503 = i12a4f5b57a0cb01b(cx, fp.wrapping_add(37376), v455, v329, v502, v499);
							v505 = ceq_r(v473, splat(4294967295u32 as u32));
							v506 = and_r(v455, v505);
							v507 = any(&v506);
							if v507 {
								v523 = orr_r(v474, ceq_r(v503, R([vdupq_n_u32(0); 1])));
								v524 = and_r(v506, v523);
								v525 = bsl_r(v524, splat(0u32 as u32), v453);
								v526 = orr_r(v454, v524);
								v527 = bic_r(v506, v526);
								v528 = any(&v527);
								if v528 {
									'b76: {
										v537 = fla((fp as u64).wrapping_add(12800), 368);
										v538 = fla((fp as u64).wrapping_add(24576), 368);
										v539 = (l64(a0)[first(&v527) & 7] as u64);
										v541 = eq64(a0, splat64(v539 as u64));
										v542 = bic_r(v527, v541);
										v543 = any(&v542);
										if v543 {
											i12b1d164e3362e19(cx, fp.wrapping_add(37376), v527, a0, v466);
											v547 = fla((fp as u64).wrapping_add(55296), 368);
											cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v527, 368);
											break 'b76;
										} else {
											i2038aa69780055a3(cx, fp.wrapping_add(37376), v527, v539, v466);
											v551 = fla((fp as u64).wrapping_add(55296), 368);
											cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v527, 368);
											break 'b76;
										}
									}
									cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v527, 368);
									v555 = i16ba363be5b10c8e(cx, fp.wrapping_add(37376), v527, v537);
									(v557, v558, v559, v560, v561) = (v527, v555, v526, v358, v525);
									'l82: loop {
										'b102: {
											v562 = any(&v557);
											if v562 {
												v572 = cne_r(v558, splat(4294967295u32 as u32));
												v573 = and_r(v557, v572);
												v574 = any(&v573);
												if v574 {
													'b118: {
														v577 = i86c213e55177c55e(cx, fp.wrapping_add(37376), v573, a0, a1, a2, v40, v466, v558);
														v578 = ceq_r(v577, R([vdupq_n_u32(0); 1]));
														v579 = v578;
														v580 = bic_r(v573, v579);
														v581 = any(&v580);
														if v581 {
															v584 = i689bd75d42345c79(cx, fp.wrapping_add(37376), v580, a0, a1, a2, v40, v558, (-1i64 as i32));
															v586 = bsl_r(v580, ceq_r(v584, R([vdupq_n_u32(0); 1])), v578);
															v589 = v586;
															break 'b118;
														} else {
															v589 = v578;
															break 'b118;
														}
													}
													'b135: {
														v590 = v589;
														v591 = and_r(v573, v590);
														v592 = bic_r(v573, v591);
														v593 = bic_r(v592, v559);
														v594 = any(&v593);
														if v594 {
															v596 = id09d285dfbe573e3(cx, fp.wrapping_add(37376), v593, a0, a1, a2, v558, v502, splat64(a4 as u64), splat(a5 as u32), v560);
															v597 = bsl_r(v593, v596, v560);
															if a3 {
																v606 = bsl_r(v593, v596, v561);
																v607 = orr_r(v559, v593);
																(v600, v601, v602) = (v607, v597, v606);
																break 'b135;
															} else {
																(v600, v601, v602) = (v559, v597, v561);
																break 'b135;
															}
														} else {
															(v600, v601, v602) = (v559, v560, v561);
															break 'b135;
														}
													}
													v603 = bic_r(v573, v600);
													v604 = any(&v603);
													if v604 {
														v610 = i16ba363be5b10c8e(cx, fp.wrapping_add(37376), v603, v537);
														(v557, v558, v559, v560, v561) = (v603, v610, v600, v601, v602);
														continue 'l82;
													} else {
														(v564, v565, v566) = (v600, v601, v602);
														break 'b102;
													}
												} else {
													(v564, v565, v566) = (v559, v560, v561);
													break 'b102;
												}
											} else {
												(v564, v565, v566) = (v559, v560, v561);
												break 'b102;
											}
										}
										v567 = bic_r(v527, v564);
										v568 = bsl_r(v567, v565, v566);
										v569 = orr_r(v564, v567);
										(v531, v532, v533) = (v569, v565, v568);
										break 'b63;
									}
								} else {
									(v531, v532, v533) = (v526, v358, v525);
									break 'b63;
								}
							} else {
								(v531, v532, v533) = (v454, v358, v453);
								break 'b63;
							}
						}
						v534 = bic_r(v455, v531);
						v535 = any(&v534);
						if v535 {
							'b85: {
								v613 = i7078b09201ec8cd3(cx, fp.wrapping_add(37376), v534, a0);
								v614 = v501;
								v615 = and_r(v534, v614);
								v616 = bic_r(v534, v614);
								v617 = any(&v615);
								if v617 {
									v620 = bic_r(v615, v505);
									v621 = any(&v620);
									if v621 {
										'b103: {
											v627 = fla((fp as u64).wrapping_add(43264), 80);
											v628 = (l64(a0)[first(&v620) & 7] as u64);
											v630 = eq64(a0, splat64(v628 as u64));
											v631 = bic_r(v620, v630);
											v632 = any(&v631);
											if v632 {
												ibf8242a6f9f59cd7(cx, fp.wrapping_add(46592), v620, a0, v473);
												v636 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v620, 80);
												break 'b103;
											} else {
												iab01d58d32b19110(cx, fp.wrapping_add(46592), v620, v628, v473);
												v640 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v620, 80);
												break 'b103;
											}
										}
										v644 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v645 = bsl_r(v620, v644, splat(0u32 as u32));
										v624 = v645;
										break 'b85;
									} else {
										v624 = splat(0u32 as u32);
										break 'b85;
									}
								} else {
									v624 = splat(v15 as u32);
									break 'b85;
								}
							}
							v625 = bsl_r(v616, v488, v624);
							(v647, v648, v649, v650, v651) = (v534, v488, v531, v532, v533);
							'l94: loop {
								'b114: {
									v652 = any(&v647);
									if v652 {
										v661 = clt_r(v648, v625);
										v662 = and_r(v647, v661);
										v663 = any(&v662);
										if v663 {
											'b129: {
												v667 = ne64(v613, splat64(0u64 as u64));
												v668 = and_r(v662, v667);
												v669 = any(&v668);
												if v669 {
													{ let a = l64(add64(v613, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v668); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
													break 'b129;
												} else {
													break 'b129;
												}
											}
											'b143: {
												v676 = i5866c96a60c2fac4(cx, fp.wrapping_add(37376), v662, a0, v473, v648);
												v677 = ceq_r(v676, R([vdupq_n_u32(0); 1]));
												v678 = v677;
												v679 = bic_r(v662, v678);
												v680 = any(&v679);
												if v680 {
													v682 = i86c213e55177c55e(cx, fp.wrapping_add(37376), v679, a0, a1, a2, v40, v473, v648);
													v684 = bsl_r(v679, ceq_r(v682, R([vdupq_n_u32(0); 1])), v677);
													v687 = v684;
													break 'b143;
												} else {
													v687 = v677;
													break 'b143;
												}
											}
											'b153: {
												v688 = v687;
												v689 = bic_r(v662, v688);
												v690 = any(&v689);
												if v690 {
													v692 = i689bd75d42345c79(cx, fp.wrapping_add(37376), v689, a0, a1, a2, v40, v648, (1i64 as i32));
													v694 = bsl_r(v689, ceq_r(v692, R([vdupq_n_u32(0); 1])), v687);
													v697 = v694;
													break 'b153;
												} else {
													v697 = v687;
													break 'b153;
												}
											}
											'b165: {
												v698 = v697;
												v699 = and_r(v662, v698);
												v700 = bic_r(v662, v699);
												v701 = bic_r(v700, v649);
												v702 = any(&v701);
												if v702 {
													v704 = id09d285dfbe573e3(cx, fp.wrapping_add(37376), v701, a0, a1, a2, v648, v500, splat64(a4 as u64), splat(a5 as u32), v650);
													v705 = bsl_r(v701, v704, v650);
													if a3 {
														v714 = bsl_r(v701, v704, v651);
														v715 = orr_r(v649, v701);
														(v708, v709, v710) = (v715, v705, v714);
														break 'b165;
													} else {
														(v708, v709, v710) = (v649, v705, v651);
														break 'b165;
													}
												} else {
													(v708, v709, v710) = (v649, v650, v651);
													break 'b165;
												}
											}
											v711 = bic_r(v662, v708);
											v712 = any(&v711);
											if v712 {
												v718 = add_r(v648, splat(1u32 as u32));
												(v647, v648, v649, v650, v651) = (v711, v718, v708, v709, v710);
												continue 'l94;
											} else {
												(v654, v655, v656) = (v708, v709, v710);
												break 'b114;
											}
										} else {
											(v654, v655, v656) = (v649, v650, v651);
											break 'b114;
										}
									} else {
										(v654, v655, v656) = (v649, v650, v651);
										break 'b114;
									}
								}
								v657 = bic_r(v534, v654);
								v658 = any(&v657);
								if v658 {
									v723 = orr_r(v474, ceq_r(v503, R([vdupq_n_u32(0); 1])));
									v724 = and_r(v657, v723);
									v725 = bsl_r(v724, v655, v656);
									v726 = orr_r(v654, v724);
									v727 = bic_r(v657, v726);
									v728 = any(&v727);
									if v728 {
										(v733, v734) = (v727, v473);
										'l138: loop {
											'b152: {
												v735 = any(&v733);
												if v735 {
													v742 = cne_r(v734, splat(4294967295u32 as u32));
													v745 = and_r(v742, cne_r(v734, v466));
													v746 = and_r(v733, v745);
													v747 = any(&v746);
													if v747 {
														'b160: {
															v750 = fla((fp as u64).wrapping_add(13312), 80);
															v751 = (l64(a0)[first(&v746) & 7] as u64);
															v753 = eq64(a0, splat64(v751 as u64));
															v754 = bic_r(v746, v753);
															v755 = any(&v754);
															if v755 {
																ibf8242a6f9f59cd7(cx, fp.wrapping_add(37376), v746, a0, v734);
																v759 = fla((fp as u64).wrapping_add(46080), 80);
																cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v746, 80);
																break 'b160;
															} else {
																iab01d58d32b19110(cx, fp.wrapping_add(37376), v746, v751, v734);
																v763 = fla((fp as u64).wrapping_add(46080), 80);
																cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v746, 80);
																break 'b160;
															}
														}
														v767 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v768 = bsl_r(v746, v767, v734);
														v769 = bic_r(v746, v726);
														(v733, v734) = (v769, v768);
														continue 'l138;
													} else {
														break 'b152;
													}
												} else {
													break 'b152;
												}
											}
											'b162: {
												v738 = ceq_r(v734, v466);
												v739 = and_r(v727, v738);
												v740 = any(&v739);
												if v740 {
													v771 = bsl_r(v739, v473, v734);
													(v780, v781, v782, v783, v784, v785) = (v739, v771, splat(v15 as u32), v726, v655, v725);
													'l161: loop {
														'b174: {
															v786 = any(&v780);
															if v786 {
																v793 = cne_r(v781, v466);
																v794 = and_r(v780, v793);
																v795 = any(&v794);
																if v795 {
																	'b180: {
																		v798 = fla((fp as u64).wrapping_add(13312), 80);
																		v799 = fla((fp as u64).wrapping_add(15872), 80);
																		v800 = (l64(a0)[first(&v794) & 7] as u64);
																		v802 = eq64(a0, splat64(v800 as u64));
																		v803 = bic_r(v794, v802);
																		v804 = any(&v803);
																		if v804 {
																			ibf8242a6f9f59cd7(cx, fp.wrapping_add(37376), v794, a0, v781);
																			v808 = fla((fp as u64).wrapping_add(46080), 80);
																			cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v794, 80);
																			break 'b180;
																		} else {
																			iab01d58d32b19110(cx, fp.wrapping_add(37376), v794, v800, v781);
																			v812 = fla((fp as u64).wrapping_add(46080), 80);
																			cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v794, 80);
																			break 'b180;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v794, 80);
																	v817 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v818 = bsl_r(v794, v817, v782);
																	v819 = i13888049e247ea3d(cx, fp.wrapping_add(37376), v794, v798);
																	(v821, v822, v823, v824, v825) = (v794, 0u32, v783, v784, v785);
																	'l184: loop {
																		'b192: {
																			v826 = any(&v821);
																			if v826 {
																				v835 = clt_r(splat(v822 as u32), v819);
																				v836 = and_r(v821, v835);
																				v837 = any(&v836);
																				if v837 {
																					'b198: {
																						v841 = ne64(v613, splat64(0u64 as u64));
																						v842 = and_r(v836, v841);
																						v843 = any(&v842);
																						if v843 {
																							{ let a = l64(add64(v613, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v842); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																							break 'b198;
																						} else {
																							break 'b198;
																						}
																					}
																					'b204: {
																						v850 = ief010d28fc9dfa22(cx, fp.wrapping_add(37376), v836, a0, v798, splat(v822 as u32));
																						v851 = ceq_r(v850, splat(4294967295u32 as u32));
																						v853 = orr_r(v851, cge_r(v850, v488));
																						v854 = v853;
																						v855 = bic_r(v836, v854);
																						v856 = any(&v855);
																						if v856 {
																							v858 = i5866c96a60c2fac4(cx, fp.wrapping_add(37376), v855, a0, v818, v850);
																							v860 = bsl_r(v855, ceq_r(v858, R([vdupq_n_u32(0); 1])), v853);
																							v863 = v860;
																							break 'b204;
																						} else {
																							v863 = v853;
																							break 'b204;
																						}
																					}
																					'b210: {
																						v864 = v863;
																						v865 = bic_r(v836, v864);
																						v866 = any(&v865);
																						if v866 {
																							v868 = i86c213e55177c55e(cx, fp.wrapping_add(37376), v865, a0, a1, a2, v40, v466, v850);
																							v870 = bsl_r(v865, ceq_r(v868, R([vdupq_n_u32(0); 1])), v863);
																							v873 = v870;
																							break 'b210;
																						} else {
																							v873 = v863;
																							break 'b210;
																						}
																					}
																					'b218: {
																						v874 = v873;
																						v875 = bic_r(v836, v874);
																						v876 = any(&v875);
																						if v876 {
																							v878 = i689bd75d42345c79(cx, fp.wrapping_add(37376), v875, a0, a1, a2, v40, v850, (-1i64 as i32));
																							v880 = bsl_r(v875, ceq_r(v878, R([vdupq_n_u32(0); 1])), v873);
																							v883 = v880;
																							break 'b218;
																						} else {
																							v883 = v873;
																							break 'b218;
																						}
																					}
																					'b225: {
																						v884 = v883;
																						v885 = and_r(v836, v884);
																						v886 = bic_r(v836, v885);
																						v887 = bic_r(v886, v823);
																						v888 = any(&v887);
																						if v888 {
																							v890 = id09d285dfbe573e3(cx, fp.wrapping_add(37376), v887, a0, a1, a2, v850, v502, splat64(a4 as u64), splat(a5 as u32), v824);
																							v891 = bsl_r(v887, v890, v824);
																							if a3 {
																								v900 = bsl_r(v887, v890, v825);
																								v901 = orr_r(v823, v887);
																								(v894, v895, v896) = (v901, v891, v900);
																								break 'b225;
																							} else {
																								(v894, v895, v896) = (v823, v891, v825);
																								break 'b225;
																							}
																						} else {
																							(v894, v895, v896) = (v823, v824, v825);
																							break 'b225;
																						}
																					}
																					v897 = bic_r(v836, v894);
																					v898 = any(&v897);
																					if v898 {
																						v904 = v822.wrapping_add(1u32);
																						(v821, v822, v823, v824, v825) = (v897, v904, v894, v895, v896);
																						continue 'l184;
																					} else {
																						(v828, v829, v830) = (v894, v895, v896);
																						break 'b192;
																					}
																				} else {
																					(v828, v829, v830) = (v823, v824, v825);
																					break 'b192;
																				}
																			} else {
																				(v828, v829, v830) = (v823, v824, v825);
																				break 'b192;
																			}
																		}
																		v831 = bic_r(v794, v828);
																		v832 = bsl_r(v831, v818, v781);
																		(v780, v781, v782, v783, v784, v785) = (v831, v832, v818, v828, v829, v830);
																		continue 'l161;
																	}
																} else {
																	break 'b174;
																}
															} else {
																break 'b174;
															}
														}
														v788 = bic_r(v739, v783);
														v789 = bsl_r(v788, v784, v785);
														v790 = orr_r(v783, v788);
														(v774, v775, v776) = (v790, v784, v789);
														break 'b162;
													}
												} else {
													(v774, v775, v776) = (v726, v655, v725);
													break 'b162;
												}
											}
											v777 = bic_r(v727, v774);
											v778 = any(&v777);
											if v778 {
												(v909, v910, v911, v912, v913) = (v777, 0u32, v774, v775, v776);
												'l175: loop {
													'b183: {
														v914 = any(&v909);
														if v914 {
															v923 = clt_r(splat(v910 as u32), v488);
															v924 = and_r(v909, v923);
															v925 = any(&v924);
															if v925 {
																'b189: {
																	v929 = ne64(v613, splat64(0u64 as u64));
																	v930 = and_r(v924, v929);
																	v931 = any(&v930);
																	if v931 {
																		{ let a = l64(add64(v613, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v930); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																		break 'b189;
																	} else {
																		break 'b189;
																	}
																}
																'b197: {
																	v938 = i5866c96a60c2fac4(cx, fp.wrapping_add(37376), v924, a0, v466, splat(v910 as u32));
																	v939 = ceq_r(v938, R([vdupq_n_u32(0); 1]));
																	v940 = v939;
																	v941 = bic_r(v924, v940);
																	v942 = any(&v941);
																	if v942 {
																		v944 = i5866c96a60c2fac4(cx, fp.wrapping_add(37376), v941, a0, v473, splat(v910 as u32));
																		v945 = bsl_r(v941, v944, v939);
																		v948 = v945;
																		break 'b197;
																	} else {
																		v948 = v939;
																		break 'b197;
																	}
																}
																'b203: {
																	v949 = v948;
																	v950 = bic_r(v924, v949);
																	v951 = any(&v950);
																	if v951 {
																		v953 = i86c213e55177c55e(cx, fp.wrapping_add(37376), v950, a0, a1, a2, v40, v466, splat(v910 as u32));
																		v955 = bsl_r(v950, ceq_r(v953, R([vdupq_n_u32(0); 1])), v948);
																		v958 = v955;
																		break 'b203;
																	} else {
																		v958 = v948;
																		break 'b203;
																	}
																}
																'b209: {
																	v959 = v958;
																	v960 = bic_r(v924, v959);
																	v961 = any(&v960);
																	if v961 {
																		v963 = i689bd75d42345c79(cx, fp.wrapping_add(37376), v960, a0, a1, a2, v40, splat(v910 as u32), (-1i64 as i32));
																		v965 = bsl_r(v960, ceq_r(v963, R([vdupq_n_u32(0); 1])), v958);
																		v968 = v965;
																		break 'b209;
																	} else {
																		v968 = v958;
																		break 'b209;
																	}
																}
																'b217: {
																	v969 = v968;
																	v970 = and_r(v924, v969);
																	v971 = bic_r(v924, v970);
																	v972 = bic_r(v971, v911);
																	v973 = any(&v972);
																	if v973 {
																		v975 = id09d285dfbe573e3(cx, fp.wrapping_add(37376), v972, a0, a1, a2, splat(v910 as u32), v502, splat64(a4 as u64), splat(a5 as u32), v912);
																		v976 = bsl_r(v972, v975, v912);
																		if a3 {
																			v985 = bsl_r(v972, v975, v913);
																			v986 = orr_r(v911, v972);
																			(v979, v980, v981) = (v986, v976, v985);
																			break 'b217;
																		} else {
																			(v979, v980, v981) = (v911, v976, v913);
																			break 'b217;
																		}
																	} else {
																		(v979, v980, v981) = (v911, v912, v913);
																		break 'b217;
																	}
																}
																v982 = bic_r(v924, v979);
																v983 = any(&v982);
																if v983 {
																	v989 = v910.wrapping_add(1u32);
																	(v909, v910, v911, v912, v913) = (v982, v989, v979, v980, v981);
																	continue 'l175;
																} else {
																	(v916, v917, v918) = (v979, v980, v981);
																	break 'b183;
																}
															} else {
																(v916, v917, v918) = (v911, v912, v913);
																break 'b183;
															}
														} else {
															(v916, v917, v918) = (v911, v912, v913);
															break 'b183;
														}
													}
													v919 = bic_r(v777, v916);
													v920 = bsl_r(v919, v917, v918);
													v60 = v920;
													break 'b5;
												}
											} else {
												v60 = v776;
												break 'b5;
											}
										}
									} else {
										v60 = v725;
										break 'b5;
									}
								} else {
									v60 = v656;
									break 'b5;
								}
							}
						} else {
							v60 = v533;
							break 'b5;
						}
					} else {
						v60 = v453;
						break 'b5;
					}
				} else {
					v60 = v357;
					break 'b5;
				}
			} else {
				v60 = v91;
				break 'b5;
			}
		} else {
			v60 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v60;
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2999c465c66cb72(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i1523cb0b72d87fea(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2c38041a07b2178(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: i32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v34: u64;
	let mut v40: R<2>;
	let mut v41: i64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v24: R<1>;
	let mut v55: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, 0u32, splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(splat(v17 as u32), a3);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v40 = i96079b0f039d6500(cx, fp.wrapping_add(4608), v29, a1, a2, ((((v34.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v41 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(4608), v29, a0, v17);
					v43 = ne64(v40, splat64(v41 as u64));
					v44 = and_r(v29, v43);
					v46 = lt64s(v40, splat64(v41 as u64));
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v50 = orr_r(v19, v44);
					v51 = bic_r(v29, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v17.wrapping_add(1u32);
						(v16, v17, v18, v19) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v22, v23) = (v50, v49);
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
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `merge_encsum`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2cf703a4b404215(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic9cdaf5b175536a6(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `square_map_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2dcf334e18b22cd(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i5862ee93d6f47e2c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_filter_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2ec796dfea7bfeb(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v12: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v152: u32;
	let mut v159: u32;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v189: u32;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v200: u32;
	let mut v195: u32;
	let mut v196: u64;
	let mut v198: u32;
	let mut v185: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u32;
	let mut v206: u32;
	let mut v211: u64;
	let mut v212: bool;
	let mut v221: u64;
	let mut v222: bool;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: R<1>;
	let mut v243: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v257: u64;
	let mut v258: u32;
	let mut v265: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v275: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v283: u32;
	let mut v289: u64;
	let mut v294: R<1>;
	let mut v296: u32;
	let mut v302: u64;
	let mut v307: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v309: u32;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(25088), v12);
	v65 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i1589d6829c219f01(cx, fp.wrapping_add(25088), v12, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = i31c96e1c255d59d3(cx, fp.wrapping_add(25088), v12, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v12, v109);
			v111 = bic_r(v12, v110);
			v112 = any(&v111);
			if v112 {
				v115 = cne_r(v102, splat(0u32 as u32));
				v116 = and_r(v111, v115);
				v117 = orr_r(v110, v116);
				v118 = bic_r(v111, v117);
				v119 = any(&v118);
				if v119 {
					v123 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v124 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v123);
					v126 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v127 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v126);
					v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v132 = 4u32.wrapping_add(v131);
					v133 = (((v79 as u64)) as *const u32).read_unaligned();
					(v136, v137, v138, v139) = (v118, 0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v140 = any(&v136);
							if v140 {
								v146 = splat(if ((v137 < v129)) { u32::MAX } else { 0 });
								v147 = and_r(v136, v146);
								v148 = any(&v147);
								if v148 {
									'b24: {
										v152 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v159 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v152.wrapping_mul(v137).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v162 = splat(if ((v159.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
										v163 = and_r(v147, v162);
										v164 = bic_r(v147, v163);
										v165 = bic_r(v164, v117);
										v166 = any(&v165);
										if v166 {
											v169 = i4352c662d3ba7db7(cx, fp.wrapping_add(25088), v165, v124, v127, v137, v133);
											if v169 {
												v179 = bsl_r(v165, add_r(v138, splat(((v159 & 268435455u32)) as u32)), v138);
												(v172, v173) = (v179, v139);
												break 'b24;
											} else {
												v183 = bsl_r(v165, add_r(v139, splat(((v159 & 268435455u32)) as u32)), v139);
												(v172, v173) = (v138, v183);
												break 'b24;
											}
										} else {
											(v172, v173) = (v138, v139);
											break 'b24;
										}
									}
									v174 = bic_r(v147, v117);
									v175 = any(&v174);
									if v175 {
										v185 = v137.wrapping_add(1u32);
										(v136, v137, v138, v139) = (v174, v185, v172, v173);
										continue 'l12;
									} else {
										(v142, v143) = (v173, v172);
										break 'b17;
									}
								} else {
									(v142, v143) = (v139, v138);
									break 'b17;
								}
							} else {
								(v142, v143) = (v139, v138);
								break 'b17;
							}
						}
						if v119 {
							'b29: {
								v189 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v189 != 0u32)) {
									v200 = 0u32;
									break 'b29;
								} else {
									v195 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v196 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v195);
									v198 = (((v196.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v200 = v198;
									break 'b29;
								}
							}
							v201 = v76.wrapping_add(28u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v202);
							v205 = (((v203.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v206 = 4u32.wrapping_mul(v132);
							v211 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v206 as u32), add_r(splat(v200 as u32), v142))), R([vdupq_n_u32(0); 1])))[first(&v118) & 7] as u64);
							v212 = idcafb06b740162c5(cx, fp.wrapping_add(25088), v118, v87, 4u32, v211);
							if ((!v212)) {
								return ;
							} else {
								if v119 {
									v221 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v206 as u32), add_r(splat(v205 as u32), v143))), R([vdupq_n_u32(0); 1])))[first(&v118) & 7] as u64);
									v222 = idcafb06b740162c5(cx, fp.wrapping_add(25088), v118, v87, 7u32, v221);
									if ((!v222)) {
										return ;
									} else {
										if v119 {
											v229 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v230 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v229);
											i6aa9d44c78d80880(cx, fp.wrapping_add(25088), v118, v124, v127, v230, v129, v133, 5u32);
											v233 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v234 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v233);
											v235 = (((v201 as u64)) as *const u32).read_unaligned();
											v236 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v235);
											v238 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v239 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v238);
											(v242, v243, v244, v245) = (v118, 0u32, splat(v205 as u32), splat(v200 as u32));
											'l38: loop {
												'b43: {
													v246 = any(&v242);
													if v246 {
														v252 = splat(if ((v243 < v129)) { u32::MAX } else { 0 });
														v253 = and_r(v242, v252);
														v254 = any(&v253);
														if v254 {
															'b50: {
																v257 = v127.wrapping_add(324u64);
																v258 = (((v257 as u64)) as *const u32).read_unaligned();
																v265 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v258.wrapping_mul(v243).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v268 = splat(if ((v265.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
																v269 = and_r(v253, v268);
																v270 = bic_r(v253, v269);
																v271 = bic_r(v270, v117);
																v272 = any(&v271);
																if v272 {
																	v275 = i4352c662d3ba7db7(cx, fp.wrapping_add(25088), v271, v124, v127, v243, v133);
																	if v275 {
																		v283 = (((v257 as u64)) as *const u32).read_unaligned();
																		v289 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v283.wrapping_mul(v243).wrapping_add(3u32))) as u64)));
																		(((v289 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v244))[last(&v271)] as u32));
																		v294 = bsl_r(v271, add_r(v244, splat(((v265 & 268435455u32)) as u32)), v244);
																		(v278, v279) = (v294, v245);
																		break 'b50;
																	} else {
																		v296 = (((v257 as u64)) as *const u32).read_unaligned();
																		v302 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v296.wrapping_mul(v243).wrapping_add(3u32))) as u64)));
																		(((v302 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v245))[last(&v271)] as u32));
																		v307 = bsl_r(v271, add_r(v245, splat(((v265 & 268435455u32)) as u32)), v245);
																		(v278, v279) = (v244, v307);
																		break 'b50;
																	}
																} else {
																	(v278, v279) = (v244, v245);
																	break 'b50;
																}
															}
															v280 = bic_r(v253, v117);
															v281 = any(&v280);
															if v281 {
																v309 = v243.wrapping_add(1u32);
																(v242, v243, v244, v245) = (v280, v309, v278, v279);
																continue 'l38;
															} else {
																(v248, v249) = (v279, v278);
																break 'b43;
															}
														} else {
															(v248, v249) = (v245, v244);
															break 'b43;
														}
													} else {
														(v248, v249) = (v245, v244);
														break 'b43;
													}
												}
												if v119 {
													(((v234.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v248)[last(&v118)] as u32));
													(((v234.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													(((v236.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v249)[last(&v118)] as u32));
													(((v236.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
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
		}
	}
}

/// `po_admitted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2f4856f3570edb4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v20: i32;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v144: bool;
	let mut v163: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	'b3: {
		v5 = k;
		v20 = 0i32;
		v21 = add64(a0, splat64(208u64 as u64));
		v22 = lda_u32(v21, v5);
		v23 = ceq_r(v22, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = bic_r(v5, v24);
		v26 = any(&v25);
		if v26 {
			v28 = idfb373f0bb6ff570(cx, fp.wrapping_add(35840), v25, a0, a1, a2);
			v30 = bsl_r(v25, ceq_r(v28, R([vdupq_n_u32(0); 1])), v23);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v23;
			break 'b3;
		}
	}
	'b8: {
		v34 = v33;
		v35 = and_r(v5, v34);
		v36 = bic_r(v5, v35);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v40 = lda_u32(add64(a0, splat64(180u64 as u64)), v36);
				v41 = add64(a1, splat64(24u64 as u64));
				v42 = lda_u64(v41, v36);
				v44 = lda_u64(add64(a1, splat64(32u64 as u64)), v36);
				v45 = if46dd2e4b927ddbc(cx, fp.wrapping_add(45568), v36, a0, v42, v44, a2);
				v46 = i59dd7146e4432b86(cx, fp.wrapping_add(45568), v36, a0, v40, v45, splat(5u32 as u32));
				v47 = lda_u64(a1, v36);
				v49 = lda_u32_o(add64(v47, splat64(408u64 as u64)), v36);
				v50 = cat_w(v49, R([vdupq_n_u32(0); 1]));
				v51 = lda_u64(a1, v36);
				v53 = lda_u32_o(add64(v51, splat64(412u64 as u64)), v36);
				v54 = cat_w(v53, R([vdupq_n_u32(0); 1]));
				v55 = fla((fp as u64).wrapping_add(10240), 368);
				v56 = lda_u32(v21, v36);
				v57 = lda_u64(v41, v36);
				v59 = lda_u64(add64(a1, splat64(40u64 as u64)), v36);
				v60 = fla((fp as u64).wrapping_add(42752), 368);
				v61 = fla((fp as u64).wrapping_add(54528), 368);
				v62 = (l64(a0)[first(&v36) & 7] as u64);
				v64 = eq64(a0, splat64(v62 as u64));
				v65 = bic_r(v36, v64);
				v66 = any(&v65);
				if v66 {
					i12b1d164e3362e19(cx, fp.wrapping_add(78336), v36, a0, v56);
					v72 = fla((fp as u64).wrapping_add(96256), 368);
					cpyb((fp as u64).wrapping_add(54528), (fp as u64).wrapping_add(96256), &v36, 368);
					break 'b9;
				} else {
					i2038aa69780055a3(cx, fp.wrapping_add(78336), v36, v62, v56);
					v76 = fla((fp as u64).wrapping_add(96256), 368);
					cpyb((fp as u64).wrapping_add(54528), (fp as u64).wrapping_add(96256), &v36, 368);
					break 'b9;
				}
			}
			cpyb((fp as u64).wrapping_add(42752), (fp as u64).wrapping_add(54528), &v36, 368);
			v80 = fla((fp as u64).wrapping_add(43056), 368);
			stj_u32(v36, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(43056)).wrapping_add(j as u64 * 368)) as *mut u8);
			v82 = fla((fp as u64).wrapping_add(43032), 368);
			stj_u64(v36, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(43032)).wrapping_add(j as u64 * 368)) as *mut u8);
			v84 = fla((fp as u64).wrapping_add(43016), 368);
			stj_u64(v36, v57, |j| (((fp as u64).wrapping_add(43016)).wrapping_add(j as u64 * 368)) as *mut u8);
			v86 = fla((fp as u64).wrapping_add(43024), 368);
			stj_u64(v36, v59, |j| (((fp as u64).wrapping_add(43024)).wrapping_add(j as u64 * 368)) as *mut u8);
			v88 = fla((fp as u64).wrapping_add(66560), 4);
			v90 = fla((fp as u64).wrapping_add(22016), 4);
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(42752), &v36, 368);
			v93 = i16ba363be5b10c8e(cx, fp.wrapping_add(35840), v36, v55);
			(v95, v96, v97, v98) = (v36, v93, v35, splat(if true { u32::MAX } else { 0 }));
			'l10: loop {
				'b15: {
					v99 = any(&v95);
					if v99 {
						v107 = cne_r(v96, splat(4294967295u32 as u32));
						v108 = and_r(v95, v107);
						v109 = any(&v108);
						if v109 {
							'b20: {
								v112 = lda_u32(v21, v108);
								v113 = i59dd7146e4432b86(cx, fp.wrapping_add(35840), v108, a0, v112, v96, splat(2u32 as u32));
								v115 = ne64(v113, v46);
								v116 = and_r(v108, v115);
								v117 = bic_r(v108, v116);
								v118 = bic_r(v117, v97);
								v119 = any(&v118);
								if v119 {
									'b21: {
										v122 = lda_u32(v21, v118);
										v123 = i59dd7146e4432b86(cx, fp.wrapping_add(35840), v118, a0, v122, v96, splat(3u32 as u32));
										v124 = lda_u32(v21, v118);
										v125 = i59dd7146e4432b86(cx, fp.wrapping_add(35840), v118, a0, v124, v96, splat(4u32 as u32));
										v126 = eq64(v123, v50);
										v127 = eq64(v123, v54);
										v128 = v127;
										v129 = and_r(v118, v128);
										v130 = bic_r(v118, v128);
										v131 = any(&v129);
										if v131 {
											v139 = i25a797a13b300769(cx, fp.wrapping_add(35840), v129, a0, a1, v125, a3);
											v140 = and_r(v139, splat(1));
											v143 = v140;
											break 'b21;
										} else {
											v143 = splat(v20 as u32);
											break 'b21;
										}
									}
									'b26: {
										v144 = any(&v130);
										if v144 {
											v146 = ib69ea21f3cbc684d(cx, fp.wrapping_add(35840), v130, a0, a1, a2, a3, true, v126, v125);
											v148 = bsl_r(v130, and_r(v146, splat(1)), v143);
											v151 = v148;
											break 'b26;
										} else {
											v151 = v143;
											break 'b26;
										}
									}
									v152 = cne_r(v151, R([vdupq_n_u32(0); 1]));
									v153 = ib69ea21f3cbc684d(cx, fp.wrapping_add(35840), v118, a0, a1, a2, a3, false, v126, v125);
									v155 = orr_r(v153, and_r(v127, v152));
									v158 = and_r(ceq_r(v152, R([vdupq_n_u32(0); 1])), v155);
									v159 = and_r(v118, v158);
									v160 = bsl_r(v159, splat(if false { u32::MAX } else { 0 }), v98);
									v161 = orr_r(v97, v159);
									(v134, v135) = (v161, v160);
									break 'b20;
								} else {
									(v134, v135) = (v97, v98);
									break 'b20;
								}
							}
							v136 = bic_r(v108, v134);
							v137 = any(&v136);
							if v137 {
								v163 = i16ba363be5b10c8e(cx, fp.wrapping_add(35840), v136, v55);
								(v95, v96, v97, v98) = (v136, v163, v134, v135);
								continue 'l10;
							} else {
								(v101, v102) = (v134, v135);
								break 'b15;
							}
						} else {
							(v101, v102) = (v97, v98);
							break 'b15;
						}
					} else {
						(v101, v102) = (v97, v98);
						break 'b15;
					}
				}
				v103 = bic_r(v36, v101);
				v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v102);
				v69 = v104;
				break 'b8;
			}
		} else {
			v69 = splat(if true { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v69;
}

/// `replace_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3436c0ba676736d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ib78a29f37686a7ba(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

