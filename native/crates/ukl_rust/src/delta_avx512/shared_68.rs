//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_rbound`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfc90aeea3baab71(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v57: u64;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v69: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v67: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v114: u32;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v93: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v106: R<1>;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v211: u64;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v220: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: u64;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u64;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: u64;
	let mut v255: u64;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v274: R<1>;
	let mut v285: R<2>;
	let mut v286: u64;
	let mut v287: u64;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v296: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<2>;
	let mut v322: u64;
	let mut v323: u64;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: u64;
	let mut v350: u64;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v339: R<1>;
	'b5: {
		v1 = k;
		v13 = 0u32;
		v26 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v31 = add_r(a2, splat(4u32 as u32));
		v34 = ldg_u32_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v1, v31), 1);
		v35 = i35eeb4bfdc4f7521(cx, fp.wrapping_add(37376), v1, v26, v34);
		v36 = add_r(a2, splat(12u32 as u32));
		v38 = add64(splat64(v28 as u64), cat_w(v36, R([vdupq_n_u32(0); 1])));
		v39 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v1, v36), 1);
		v41 = and_r(R([{ let r = 0usize; vshlq_u32(v39.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v43 = ceq_r(v35, splat(4294967295u32 as u32));
		v44 = and_r(v1, v43);
		v45 = bic_r(v1, v44);
		v46 = any(&v45);
		if v46 {
			'b8: {
				v49 = ceq_r(v41, splat(2u32 as u32));
				v50 = and_r(v45, v49);
				v51 = bic_r(v45, v49);
				v52 = any(&v50);
				if v52 {
					'b9: {
						v57 = a0.wrapping_add(200u64);
						v58 = ie625f28ae00be32c(cx, fp.wrapping_add(37376), v50, v26, v57, v35);
						v60 = cne_r(v58, splat(4294967295u32 as u32));
						v61 = and_r(v50, v60);
						v62 = any(&v61);
						if v62 {
							v69 = (fp as u64).wrapping_add(37376);
							core::ptr::copy((v57 as u64) as *const u8, (v69 as u64) as *mut u8, 56);
							v71 = (fp as u64).wrapping_add(37384);
							v72 = (((v71 as u64)) as *const u64).read_unaligned();
							v74 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v58));
							v77 = ldg_u32_o((0u64.wrapping_add((v72 as u64))) as *const u8, ix_on(v61, v74), 1);
							v78 = i3ef6c1b953b7e901(cx, fp.wrapping_add(37376), v61, v57, v58);
							v80 = clt_r(v77, v78);
							v81 = bic_r(v61, v80);
							v84 = bsl_r(v61, bsl_r(v81, splat(0u32 as u32), sub_r(v78, v77)), splat(0u32 as u32));
							v85 = orr_r(v44, v61);
							(v88, v89) = (v85, v84);
							break 'b9;
						} else {
							(v88, v89) = (v44, splat(0u32 as u32));
							break 'b9;
						}
					}
					v90 = bic_r(v50, v88);
					v91 = any(&v90);
					if v91 {
						'b22: {
							v93 = (fp as u64).wrapping_add(37376);
							core::ptr::copy((v57 as u64) as *const u8, (v93 as u64) as *mut u8, 56);
							v95 = (fp as u64).wrapping_add(37416);
							v96 = (((v95 as u64)) as *const u32).read_unaligned();
							v97 = (v96 <= 1u32);
							if v97 {
								v106 = splat(if v97 { u32::MAX } else { 0 });
								break 'b22;
							} else {
								v101 = (fp as u64).wrapping_add(37420);
								v102 = (((v101 as u64)) as *const u32).read_unaligned();
								v104 = bsl_r(v90, splat(if ((v102 == 2u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
								v106 = v104;
								break 'b22;
							}
						}
						v108 = ceq_r(v106, R([vdupq_n_u32(0); 1]));
						v109 = and_r(v90, v108);
						v110 = bsl_r(v109, splat(0u32 as u32), v89);
						v111 = orr_r(v88, v109);
						(v65, v66) = (v110, v111);
						break 'b8;
					} else {
						(v65, v66) = (v89, v88);
						break 'b8;
					}
				} else {
					(v65, v66) = (splat(0u32 as u32), v44);
					break 'b8;
				}
			}
			'b16: {
				v67 = any(&v51);
				if v67 {
					'b19: {
						v114 = (((v30.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v118 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v114 as u32), a1), splat(2u32 as u32))));
						v121 = ldg_u32_o((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v51, v118), 1);
						v123 = i6ecc327aca2e85f6(cx, fp.wrapping_add(37376), v51, a0, a1, v35, v41, v121);
						v125 = id7f0179b6aeeb19b(cx, fp.wrapping_add(37376), v51, v26, a0.wrapping_add(200u64), v35);
						v127 = cne_r(v125, splat(4294967295u32 as u32));
						v128 = and_r(v51, v127);
						v129 = bic_r(v51, v127);
						v130 = any(&v128);
						if v130 {
							v138 = i3d679d7c99d26f7b(cx, fp.wrapping_add(37376), v128, a0, a1, a2, v125);
							v141 = v138;
							break 'b19;
						} else {
							v141 = splat(v13 as u32);
							break 'b19;
						}
					}
					v142 = bsl_r(v129, splat(0u32 as u32), v141);
					v144 = ceq_r(v123, splat(4294967295u32 as u32));
					v145 = and_r(v51, v144);
					v146 = bsl_r(v145, v142, v65);
					v147 = orr_r(v66, v145);
					v148 = bic_r(v51, v147);
					v149 = any(&v148);
					if v149 {
						'b30: {
							v151 = ceq_r(v41, splat(4u32 as u32));
							v152 = v151;
							v153 = and_r(v148, v152);
							v154 = any(&v153);
							if v154 {
								v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v35), splat(2u32 as u32))));
								v163 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v153, v160), 1);
								v165 = bsl_r(v153, ceq_r(v163, splat(4294967295u32 as u32)), v151);
								v168 = v165;
								break 'b30;
							} else {
								v168 = v151;
								break 'b30;
							}
						}
						v169 = v168;
						v170 = and_r(v148, v169);
						v171 = bsl_r(v170, splat(0u32 as u32), v146);
						v172 = orr_r(v147, v170);
						v173 = bic_r(v148, v172);
						v174 = any(&v173);
						if v174 {
							v176 = fla((fp as u64).wrapping_add(11264), 384);
							v177 = fla((fp as u64).wrapping_add(23552), 384);
							v178 = (fp as u64).wrapping_add(23552);
							v179 = (fp as u64).wrapping_add(73728);
							i5d8799be08efec6f(cx, fp.wrapping_add(37376), v173, a0, a1, a2, v35, v123, v178.wrapping_sub(v179));
							cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(23552), &v173, 384);
							i835011a9901a8c30(cx, fp.wrapping_add(37376), v173, splat64(a0 as u64), a1, v176, a2, v35, v125);
							v184 = ibf51b953cce004ec(cx, fp.wrapping_add(37376), v173, v176);
							v186 = bsl_r(v173, add_r(v184, v142), v171);
							v187 = orr_r(v172, v173);
							(v133, v134) = (v187, v186);
							break 'b16;
						} else {
							(v133, v134) = (v172, v171);
							break 'b16;
						}
					} else {
						(v133, v134) = (v147, v146);
						break 'b16;
					}
				} else {
					(v133, v134) = (v66, v65);
					break 'b16;
				}
			}
			v135 = bic_r(v45, v133);
			v136 = any(&v135);
			if v136 {
				'b29: {
					v190 = mul_r(splat(8u32 as u32), v35);
					v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v190, splat(2u32 as u32))));
					v196 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v135, v193), 1);
					v199 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v190, splat(3u32 as u32))));
					v202 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v135, v199), 1);
					v203 = ceq_r(v196, splat(4294967295u32 as u32));
					v204 = v203;
					v205 = bic_r(v135, v204);
					v206 = any(&v205);
					if v206 {
						v209 = fla((fp as u64).wrapping_add(43264), 80);
						v210 = (fp as u64).wrapping_add(43264);
						v211 = (fp as u64).wrapping_add(55296);
						i66d9b3ba0075fbd4(cx, fp.wrapping_add(46592), v205, a0, v196, v210.wrapping_sub(v211));
						v215 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v216 = bsl_r(v205, v215, splat(0u32 as u32));
						v219 = v216;
						break 'b29;
					} else {
						v219 = splat(0u32 as u32);
						break 'b29;
					}
				}
				'b37: {
					v220 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v135, v36), 1);
					v224 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v220.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
					v225 = bic_r(v135, v224);
					v226 = bsl_r(v225, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v227 = ie824508dc89db98c(cx, fp.wrapping_add(37376), v135, a0, a1);
					v228 = a0.wrapping_add(200u64);
					v229 = i5f9de38883d99901(cx, fp.wrapping_add(37376), v135, v228, v226, v227);
					v231 = i5f9de38883d99901(cx, fp.wrapping_add(37376), v135, v228, sub_r(R([vdupq_n_u32(0); 1]), v226), v227);
					v233 = ceq_r(v202, splat(4294967295u32 as u32));
					v234 = and_r(v135, v233);
					v235 = any(&v234);
					if v235 {
						v239 = orr_r(v203, ceq_r(v231, R([vdupq_n_u32(0); 1])));
						v240 = and_r(v234, v239);
						v241 = bsl_r(v240, splat(0u32 as u32), v134);
						v242 = orr_r(v133, v240);
						v243 = bic_r(v234, v242);
						v244 = any(&v243);
						if v244 {
							v252 = fla((fp as u64).wrapping_add(12288), 384);
							v253 = fla((fp as u64).wrapping_add(24576), 384);
							v254 = (fp as u64).wrapping_add(24576);
							v255 = (fp as u64).wrapping_add(55808);
							ica855d72ba1e090d(cx, fp.wrapping_add(37376), v243, a0, v196, v254.wrapping_sub(v255));
							cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24576), &v243, 384);
							v259 = ibf51b953cce004ec(cx, fp.wrapping_add(37376), v243, v252);
							v260 = bsl_r(v243, v259, v241);
							v261 = orr_r(v242, v243);
							(v247, v248) = (v261, v260);
							break 'b37;
						} else {
							(v247, v248) = (v242, v241);
							break 'b37;
						}
					} else {
						(v247, v248) = (v133, v134);
						break 'b37;
					}
				}
				v249 = bic_r(v135, v247);
				v250 = any(&v249);
				if v250 {
					'b44: {
						v264 = v229;
						v265 = and_r(v249, v264);
						v266 = bic_r(v249, v264);
						v267 = any(&v265);
						if v267 {
							'b45: {
								v270 = bic_r(v265, v233);
								v271 = any(&v270);
								if v271 {
									v285 = fla((fp as u64).wrapping_add(43264), 80);
									v286 = (fp as u64).wrapping_add(43264);
									v287 = (fp as u64).wrapping_add(55296);
									i66d9b3ba0075fbd4(cx, fp.wrapping_add(46592), v270, a0, v202, v286.wrapping_sub(v287));
									v291 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v292 = bsl_r(v270, v291, splat(0u32 as u32));
									v295 = v292;
									break 'b45;
								} else {
									v295 = splat(0u32 as u32);
									break 'b45;
								}
							}
							v296 = sub_r(v295, v219);
							v274 = v296;
							break 'b44;
						} else {
							v274 = splat(v13 as u32);
							break 'b44;
						}
					}
					v275 = bsl_r(v266, splat(0u32 as u32), v274);
					v278 = orr_r(v203, ceq_r(v231, R([vdupq_n_u32(0); 1])));
					v279 = and_r(v249, v278);
					v280 = bsl_r(v279, v275, v248);
					v281 = orr_r(v247, v279);
					v282 = bic_r(v249, v281);
					v283 = any(&v282);
					if v283 {
						(v300, v301) = (v282, v202);
						'l48: loop {
							'b53: {
								v302 = any(&v300);
								if v302 {
									v313 = cne_r(v301, splat(4294967295u32 as u32));
									v316 = and_r(v313, cne_r(v301, v196));
									v317 = and_r(v300, v316);
									v318 = any(&v317);
									if v318 {
										v321 = fla((fp as u64).wrapping_add(12800), 80);
										v322 = (fp as u64).wrapping_add(12800);
										v323 = (fp as u64).wrapping_add(46080);
										i66d9b3ba0075fbd4(cx, fp.wrapping_add(37376), v317, a0, v301, v322.wrapping_sub(v323));
										v327 = ld_u32(((fp as u64).wrapping_add(12800).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v328 = bsl_r(v317, v327, v301);
										v329 = bic_r(v317, v281);
										(v300, v301) = (v329, v328);
										continue 'l48;
									} else {
										break 'b53;
									}
								} else {
									break 'b53;
								}
							}
							v305 = cne_r(v301, v196);
							v306 = and_r(v282, v305);
							v308 = bsl_r(v306, add_r(v275, v219), v280);
							v309 = orr_r(v281, v306);
							v310 = bic_r(v282, v309);
							v311 = any(&v310);
							if v311 {
								(v334, v335, v336) = (v310, v202, v275);
								'l56: loop {
									'b61: {
										v337 = any(&v334);
										if v337 {
											v342 = cne_r(v335, v196);
											v343 = and_r(v334, v342);
											v344 = any(&v343);
											if v344 {
												v347 = fla((fp as u64).wrapping_add(12800), 80);
												v348 = fla((fp as u64).wrapping_add(15360), 80);
												v349 = (fp as u64).wrapping_add(15360);
												v350 = (fp as u64).wrapping_add(46080);
												i66d9b3ba0075fbd4(cx, fp.wrapping_add(37376), v343, a0, v335, v349.wrapping_sub(v350));
												cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(15360), &v343, 80);
												v355 = ld_u32(((fp as u64).wrapping_add(15360).wrapping_add(52u64)) as *const u8, iota(0), 80);
												v356 = i317a612b8e3ead77(cx, fp.wrapping_add(37376), v343, v347);
												v358 = bsl_r(v343, add_r(v336, v356), v336);
												v359 = bsl_r(v343, v355, v335);
												v360 = bic_r(v343, v309);
												(v334, v335, v336) = (v360, v359, v358);
												continue 'l56;
											} else {
												break 'b61;
											}
										} else {
											break 'b61;
										}
									}
									v339 = bsl_r(v310, v336, v308);
									v55 = v339;
									break 'b5;
								}
							} else {
								v55 = v308;
								break 'b5;
							}
						}
					} else {
						v55 = v280;
						break 'b5;
					}
				} else {
					v55 = v248;
					break 'b5;
				}
			} else {
				v55 = v134;
				break 'b5;
			}
		} else {
			v55 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v55;
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfd4a6c612ec2678(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v44: u32;
	let mut v37: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(47616);
		i1c9e7a3b96f93dcf(cx, fp.wrapping_add(27648), v2, a0, a1, a2, true, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i69bb0c54529c180e(cx, fp.wrapping_add(27648), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(21248);
		v21 = (fp as u64).wrapping_add(30720);
		i3f3bdbd4039de31e(cx, fp.wrapping_add(27648), v2, v19, v16, v20.wrapping_sub(v21));
		v25 = (((v20.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v26 = (((v17 as u64)) as *const u32).read_unaligned();
		v27 = i69bb0c54529c180e(cx, fp.wrapping_add(27648), v2, a0, v26);
		v28 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v37 = (((v25.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
				v39 = (((v28 as u64)) as *const u64).read_unaligned();
				v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v37 > v41)) {
					v48 = v37;
					break 'b6;
				} else {
					v48 = v41;
					break 'b6;
				}
			}
			v49 = (fp as u64).wrapping_add(25600);
			v50 = (fp as u64).wrapping_add(37376);
			icdfed237f59a7203(cx, fp.wrapping_add(27648), v2, v11, v49.wrapping_sub(v50));
			v53 = (((v49 as u64)) as *const u32).read_unaligned();
			v54 = (fp as u64).wrapping_add(26368);
			icdfed237f59a7203(cx, fp.wrapping_add(27648), v2, v11, v54.wrapping_sub(v50));
			v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v59 = v53.wrapping_add(v58);
			core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
			v61 = (((v28 as u64)) as *const u64).read_unaligned();
			v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v64 = v59.wrapping_mul(v63);
			if ((v48 > v64)) {
				v44 = v48;
				break 'b3;
			} else {
				v44 = v64;
				break 'b3;
			}
		}
	}
	return v44;
}

/// `ch_fn_entries`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibff09a87ba4d952c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v49: R<1>;
	'b4: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v19 = add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), a1));
			v23 = lda_u32_o(add64(a0, cat_w(add_r(v19, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v25 = and_r(R([{ let r = 0usize; vshlq_u32(v23.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
			(v31, v32) = (1u32, v25);
			'l3: loop {
				'b9: {
					v38 = lda_u32(add64(a0, cat_w(add_r(v19, splat(4u32.wrapping_mul(1u32.wrapping_add(v31)) as u32)), R([vdupq_n_u32(0); 1]))), v0);
					v39 = cne_r(v38, splat(0u32 as u32));
					v41 = and_r(R([{ let r = 0usize; vshlq_u32(v38.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(15u32 as u32));
					v44 = and_r(v39, cgt_r(v41, v32));
					v45 = and_r(v0, v44);
					v46 = bsl_r(v45, v41, v32);
					v47 = any(&v0);
					if v47 {
						v51 = v31.wrapping_add(1u32);
						if v47 {
							if ((v51 < 3u32)) {
								(v31, v32) = (v51, v46);
								continue 'l3;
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
				v49 = add_r(v46, splat(1u32 as u32));
				v29 = v49;
				break 'b4;
			}
		} else {
			v27 = i0b85dedf41a3853f(cx, fp.wrapping_add(0), v0, v12, a1);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `consolidate_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0358b29d7fa73e8(cx: Cx) {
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
	ie68b3cbea1047f34(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic09fed16cebcb80f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u64) {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v22: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v20: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v48: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v13, v14) = (0u32, 0u64);
			'l3: loop {
				v15 = (v13 as u64);
				v19 = (v14 | v15.wrapping_shl(((4u32.wrapping_mul(v13) as u64)) as u32));
				v20 = any(&v1);
				if v20 {
					v48 = v13.wrapping_add(1u32);
					if v20 {
						if ((v48 < a4)) {
							(v13, v14) = (v48, v19);
							continue 'l3;
						} else {
							v22 = v19;
							break 'b4;
						}
					} else {
						v22 = v19;
						break 'b4;
					}
				} else {
					v22 = v19;
					break 'b4;
				}
			}
		} else {
			v22 = 0u64;
			break 'b4;
		}
	}
	v23 = (fp as u64).wrapping_add(38656);
	v24 = (fp as u64).wrapping_add(94208);
	i1350765690b361da(cx, fp.wrapping_add(75776), v1, a0, a1, v23.wrapping_sub(v24));
	v27 = fla((fp as u64).wrapping_add(38960), 384);
	stj_u32(v1, splat(a4 as u32), |j| (((fp as u64).wrapping_add(38960)).wrapping_add(j as u64 * 384)) as *mut u8);
	v29 = fla((fp as u64).wrapping_add(38832), 384);
	stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(38832)).wrapping_add(j as u64 * 384)) as *mut u8);
	v31 = fla((fp as u64).wrapping_add(38952), 384);
	stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(38952)).wrapping_add(j as u64 * 384)) as *mut u8);
	v33 = fla((fp as u64).wrapping_add(38936), 384);
	stj_u64(v1, splat64(v22 as u64), |j| (((fp as u64).wrapping_add(38936)).wrapping_add(j as u64 * 384)) as *mut u8);
	v35 = fla((fp as u64).wrapping_add(38944), 384);
	stj_u64(v1, splat64(v22 as u64), |j| (((fp as u64).wrapping_add(38944)).wrapping_add(j as u64 * 384)) as *mut u8);
	v37 = fla((fp as u64).wrapping_add(38656), 384);
	v38 = fla((fp as u64).wrapping_add(63488), 4);
	v40 = fla((fp as u64).wrapping_add(6912), 4);
	v42 = fla((fp as u64).wrapping_add(19456), 384);
	cpyb((fp as u64).wrapping_add(19456).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(38656), &v1, 384);
	return ;
}

/// `wave_head_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0a701f03c45f5da(cx: Cx) {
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
	i8468937d81203f1d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_first2`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0dd838aab2a67b8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v35: R<1>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 4294967295u32)) {
				v18 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 384);
					v22 = fla((fp as u64).wrapping_add(18688), 384);
					if v12 {
						v24 = (fp as u64).wrapping_add(18688);
						v25 = (fp as u64).wrapping_add(63488);
						id0bea5b7837aa711(cx, fp.wrapping_add(31744), v0, a0, a1, 0u32, a2, 1u32, a3, v24.wrapping_sub(v25));
						break 'b8;
					} else {
						v29 = (fp as u64).wrapping_add(18688);
						v30 = (fp as u64).wrapping_add(63488);
						i494d6f761e93c99b(cx, fp.wrapping_add(31744), v0, v8, a1, 0u32, a2, 1u32, a3, v29.wrapping_sub(v30));
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18688), &v0, 384);
				v35 = id8de6f534f9a2dfd(cx, fp.wrapping_add(31744), v0, v21);
				v18 = v35;
				break 'b5;
			}
		} else {
			v16 = i68a2fc9035dfad9a(cx, fp.wrapping_add(0), v0, v8, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0e7666d7902d7b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v14: u8;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: u8;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v31, v32);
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
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0e826d052e7dd1c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v34: u32;
	'b3: {
		v1 = k;
		v11 = i5737ee83a83f0050(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
		v13 = (v11.wrapping_shr(32u64 as u32) as u32);
		v14 = (v11 as u32);
		if ((v14 == 4294967295u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v18 = i75facd77699aae80(cx, fp.wrapping_add(3072), v1, a0, v13, 0u32, 4u32);
			v19 = (v18 as u32);
			if ((1u32 <= v14)) {
				(v24, v25) = (1u32, v19);
				'l6: loop {
					v28 = ie346c07215ded2ae(cx, fp.wrapping_add(3072), v1, a0, a1, a2, v13, v24, 1u32, 2u32, a3.wrapping_sub(v14).wrapping_add(v24));
					v29 = v25.wrapping_add(v28);
					v30 = any(&v1);
					if v30 {
						v34 = v24.wrapping_add(1u32);
						if v30 {
							if ((v34 <= v14)) {
								(v24, v25) = (v34, v29);
								continue 'l6;
							} else {
								v22 = v29;
								break 'b3;
							}
						} else {
							v22 = v29;
							break 'b3;
						}
					} else {
						v22 = v29;
						break 'b3;
					}
				}
			} else {
				v22 = v19;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `wv_view_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0ed560d8368291f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: u32;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	'b3: {
		v1 = k;
		v20 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a3), 1);
		v21 = ceq_r(v20, splat(1u32 as u32));
		v23 = orr_r(v21, ceq_r(v20, splat(2u32 as u32)));
		v25 = orr_r(v23, ceq_r(v20, splat(3u32 as u32)));
		v27 = orr_r(v25, ceq_r(v20, splat(4u32 as u32)));
		v29 = orr_r(v27, ceq_r(v20, splat(10u32 as u32)));
		v30 = v29;
		v31 = and_r(v1, v30);
		v32 = any(&v31);
		if v32 {
			v34 = add_r(a3, splat(12u32 as u32));
			v37 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v34), 1);
			v40 = bsl_r(v31, ceq_r(and_r(v37, splat(255u32 as u32)), splat(255u32 as u32)), v29);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v29;
			break 'b3;
		}
	}
	v45 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v45 as u32), a2), splat(0u32 as u32))));
	v52 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v49), 1);
	v53 = i47dfd46a6356521d(cx, fp.wrapping_add(3584), v1, a0, v52);
	v54 = ceq_r(v53, splat(0u32 as u32));
	v56 = orr_r(v54, ceq_r(v53, splat(5u32 as u32)));
	v58 = orr_r(v56, ceq_r(v53, splat(6u32 as u32)));
	v60 = orr_r(v58, ceq_r(v53, splat(10u32 as u32)));
	v62 = orr_r(v60, ceq_r(v53, splat(11u32 as u32)));
	return and_r(v62, ceq_r(v43, R([vdupq_n_u32(0); 1])));
}

/// `wv_wclaim`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0f6d0d8f002732a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u64) -> u32 {
	let mut v1: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v32: u32;
	let mut v57: u32;
	let mut v37: bool;
	let mut v41: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: bool;
	let mut v59: u32;
	let mut v62: u32;
	let mut v64: bool;
	let mut v67: bool;
	'b3: {
		v1 = k;
		v24 = a6.wrapping_add(324u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a8).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v32.wrapping_shr(28u32 as u32) != 6u32)) {
			v57 = 4294967295u32;
			break 'b3;
		} else {
			v37 = i6cd84d9e57f0367a(cx, fp.wrapping_add(11264), v1, a1, a4, a6, a8, a9, a10, a11);
			if ((!v37)) {
				v57 = 4294967295u32;
				break 'b3;
			} else {
				'b8: {
					v41 = (((v24 as u64)) as *const u32).read_unaligned();
					v48 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v41.wrapping_mul(a8).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v49 = i09f775682f7a3f4e(cx, fp.wrapping_add(11264), v1, a1, v48, a9);
					v51 = (((a11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v53 = (((a11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v54 = i43634d3d31fc1b5f(cx, fp.wrapping_add(11264), v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v49, v51, v53, a9, a10);
					v55 = (v54 != 4294967295u32);
					if v55 {
						v59 = i3c529e71e1a5b58d(cx, fp.wrapping_add(11264), v1, a7, v54, 0u32);
						v62 = (((a7.wrapping_add(((v59 as u64))) as u64)) as *const u32).read_unaligned();
						v64 = (v62 == a8.wrapping_add(1u32));
						v67 = v64;
						break 'b8;
					} else {
						v67 = v55;
						break 'b8;
					}
				}
				if v67 {
					v57 = v54;
					break 'b3;
				} else {
					v57 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v57;
}

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic108e8d9037f5ca7(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i2704ba0464879e32(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic13a7d90a27ba6a0(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v6: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: u64;
	let mut v111: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v137: u64;
	let mut v138: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(73728);
	i9698089b3dd3cd53(cx, fp.wrapping_add(56832), v6, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v6) & 15] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = iaa5f307f01ec3341(cx, fp.wrapping_add(56832), v6, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = id1ba8af78dbc54b1(cx, fp.wrapping_add(56832), v6, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v47) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v6, v97);
			v99 = bic_r(v6, v98);
			v100 = any(&v99);
			if v100 {
				v103 = cne_r(v90, splat(0u32 as u32));
				v104 = and_r(v99, v103);
				v105 = orr_r(v98, v104);
				v106 = bic_r(v99, v105);
				v107 = any(&v106);
				if v107 {
					v110 = (fp as u64).wrapping_add(19968);
					v111 = (fp as u64).wrapping_add(76800);
					i1c9e7a3b96f93dcf(cx, fp.wrapping_add(56832), v106, v49, v64, v67, false, v110.wrapping_sub(v111));
					v115 = (((v110.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v116 = v64.wrapping_add(4u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					v118 = i69bb0c54529c180e(cx, fp.wrapping_add(56832), v106, v49, v117);
					v119 = (fp as u64).wrapping_add(33792);
					v120 = (fp as u64).wrapping_add(59904);
					i3f3bdbd4039de31e(cx, fp.wrapping_add(56832), v106, v118, v115, v119.wrapping_sub(v120));
					v123 = (((v116 as u64)) as *const u32).read_unaligned();
					v124 = i69bb0c54529c180e(cx, fp.wrapping_add(56832), v106, v49, v123);
					v126 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v127 = i69bb0c54529c180e(cx, fp.wrapping_add(56832), v106, v49, v126);
					v128 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v119 as u64) as *const u8, (v128 as u64) as *mut u8, 64);
					v130 = (((v128 as u64)) as *const u64).read_unaligned();
					v132 = (((v130.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v133 = (fp as u64).wrapping_add(38144);
					v134 = (fp as u64).wrapping_add(70656);
					i20dd00b5b46c757e(cx, fp.wrapping_add(56832), v106, v127, v110, v132, v133.wrapping_sub(v134));
					v137 = (fp as u64).wrapping_add(44800);
					v138 = (fp as u64).wrapping_add(89088);
					i01d4c3da083460bd(cx, fp.wrapping_add(56832), v106, v110, v119, v124, v133, v137.wrapping_sub(v138));
					idf00d203de52b7fb(cx, fp.wrapping_add(56832), v106, v137, v124, v75);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `merge_rowsout`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic172d8e94825dd3d(cx: Cx) {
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
	ic2a960f35fecc957(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `live_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1afed779898b603(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v7: u32;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v27: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v16: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	(v9, v10, v11, v12, v13) = (v0, splat(a1 as u32), splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v14 = any(&v9);
			if v14 {
				v20 = cne_r(v10, splat(4294967295u32 as u32));
				v21 = and_r(v9, v20);
				v22 = any(&v21);
				if v22 {
					'b9: {
						v25 = fla((fp as u64).wrapping_add(7680), 80);
						v26 = (fp as u64).wrapping_add(7680);
						v27 = (fp as u64).wrapping_add(22528);
						i66d9b3ba0075fbd4(cx, fp.wrapping_add(13824), v21, a0, v10, v26.wrapping_sub(v27));
						v31 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v32 = bsl_r(v21, v31, v11);
						v33 = if45312513674fc7d(cx, fp.wrapping_add(13824), v21, splat64(a0 as u64), v25, a2);
						v34 = cne_r(v33, splat(4294967295u32 as u32));
						v35 = v34;
						v36 = and_r(v21, v35);
						v37 = any(&v36);
						if v37 {
							v40 = i9e49908103704b56(cx, fp.wrapping_add(13824), v36, a0, a1, v33);
							v41 = bsl_r(v36, v40, v34);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v34;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = and_r(v21, v45);
					v47 = bsl_r(v46, v33, v12);
					v48 = orr_r(v13, v46);
					v49 = bic_r(v21, v48);
					v50 = bsl_r(v49, v32, v10);
					(v9, v10, v11, v12, v13) = (v49, v50, v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v16 = bic_r(v0, v13);
		return bsl_r(v16, splat(4294967295u32 as u32), v12);
	}
}

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic244443ad7b4cd4a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v41: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v74: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v108: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v140: bool;
	let mut v144: u32;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v156: u32;
	let mut v150: bool;
	let mut v152: R<1>;
	let mut v162: u32;
	let mut v164: u32;
	let mut v234: R<1>;
	let mut v235: u32;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v237: bool;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v167: u32;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v463: u64;
	let mut v464: u64;
	let mut v168: u32;
	let mut v173: u64;
	let mut v174: u32;
	let mut v180: u32;
	let mut v181: bool;
	let mut v245: R<1>;
	let mut v246: u32;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v249: u32;
	let mut v317: R<2>;
	let mut v200: u32;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v268: bool;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v276: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v455: u32;
	let mut v211: u32;
	let mut v307: u32;
	let mut v282: u32;
	let mut v337: u32;
	let mut v338: u64;
	let mut v339: u32;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v224: u32;
	let mut v283: bool;
	let mut v347: R<1>;
	let mut v348: u32;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v289: R<1>;
	let mut v287: R<1>;
	let mut v351: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v295: R<1>;
	let mut v362: R<1>;
	let mut v363: R<2>;
	let mut v301: R<1>;
	let mut v299: R<1>;
	let mut v355: R<1>;
	let mut v356: u32;
	let mut v357: R<1>;
	let mut v358: R<2>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v359: u32;
	let mut v447: u32;
	let mut v372: R<1>;
	let mut v373: R<2>;
	let mut v378: bool;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v380: u32;
	let mut v386: u32;
	let mut v387: bool;
	let mut v388: bool;
	let mut v439: u32;
	let mut v395: R<1>;
	let mut v393: R<1>;
	let mut v396: bool;
	let mut v399: R<1>;
	let mut v404: R<1>;
	let mut v402: i32;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v437: R<2>;
	v10 = k;
	v41 = R([vdupq_n_u32(0); 1]);
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(41472);
	i9698089b3dd3cd53(cx, fp.wrapping_add(24576), v10, v67.wrapping_sub(v68));
	v71 = fla((fp as u64).wrapping_add(7936), 176);
	v72 = (l64(v71)[first(&v10) & 15] as u64);
	core::ptr::copy((v72 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = iaa5f307f01ec3341(cx, fp.wrapping_add(24576), v10, a27);
	if ((v74 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v78 = id1ba8af78dbc54b1(cx, fp.wrapping_add(24576), v10, v74);
			v82 = a1.wrapping_add((((v74.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v85 = a2.wrapping_add(((v74.wrapping_mul(v65) as u64)));
			v91 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v92 = a4.wrapping_add(v91);
			v93 = a5.wrapping_add(v91);
			v95 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v96 = (v95 != 0u32);
			if v96 {
				v103 = v96;
				break 'b5;
			} else {
				v100 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v101 = (v100 != 0u32);
				v103 = v101;
				break 'b5;
			}
		}
		if v103 {
			return ;
		} else {
			v108 = add_r(splat(a27.wrapping_sub(v78).wrapping_mul(16u32) as u32), a28);
			v113 = (((v92.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v115 = cge_r(v108, splat(v113 as u32));
			v116 = and_r(v10, v115);
			v117 = bic_r(v10, v116);
			v118 = any(&v117);
			if v118 {
				v121 = cne_r(v108, splat(0u32 as u32));
				v122 = and_r(v117, v121);
				v123 = orr_r(v116, v122);
				v124 = bic_r(v117, v123);
				v125 = any(&v124);
				if v125 {
					'b16: {
						v129 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v130 = i69bb0c54529c180e(cx, fp.wrapping_add(24576), v124, v67, v129);
						v132 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v133 = i69bb0c54529c180e(cx, fp.wrapping_add(24576), v124, v67, v132);
						v135 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v137 = (((v85.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v139 = (((v133.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v140 = (v137 == 4u32);
						if v140 {
							'b17: {
								v144 = (((v133.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									break 'b17;
								} else {
									v156 = (((v133.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									if ((v156 != 0u32)) {
										break 'b17;
									} else {
										if v125 {
											v162 = (((v133.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
											v164 = (((v133.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
											if v125 {
												if ((0u32 < v139)) {
													v167 = 0u32;
													'l36: loop {
														'b67: {
															'b47: {
																v168 = 8u32.wrapping_mul(v167);
																v173 = v133.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v168.wrapping_add(5u32))) as u64)));
																v174 = (((v173 as u64)) as *const u32).read_unaligned();
																v180 = (((v133.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v168.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v181 = (v180 != 0u32);
																if ((v162 == 1u32)) {
																	if ((v174 == 1u32)) {
																		v200 = (((v133.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v168.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v200 == v164)) {
																			'b76: {
																				if ((!v181)) {
																					v211 = 5u32;
																					break 'b76;
																				} else {
																					if ((4294967295u32.wrapping_sub(v180) <= v164)) {
																						v211 = 2u32;
																						break 'b76;
																					} else {
																						v211 = 7u32;
																						break 'b76;
																					}
																				}
																			}
																			(((v173 as u64)) as *mut u32).write_unaligned(v211);
																			break 'b67;
																		} else {
																			break 'b47;
																		}
																	} else {
																		break 'b47;
																	}
																} else {
																	break 'b47;
																}
															}
															if ((v162 == 2u32)) {
																if ((v174 == 3u32)) {
																	if v181 {
																		(((v173 as u64)) as *mut u32).write_unaligned(6u32);
																		break 'b67;
																	} else {
																		break 'b67;
																	}
																} else {
																	break 'b67;
																}
															} else {
																break 'b67;
															}
														}
														if v125 {
															v224 = v167.wrapping_add(1u32);
															if v125 {
																if ((v224 < v139)) {
																	v167 = v224;
																	continue 'l36;
																} else {
																	(v148, v149) = (v124, v123);
																	break 'b16;
																}
															} else {
																(v148, v149) = (v124, v123);
																break 'b16;
															}
														} else {
															(v148, v149) = (v124, v123);
															break 'b16;
														}
													}
												} else {
													(v148, v149) = (v124, v123);
													break 'b16;
												}
											} else {
												(v148, v149) = (v124, v123);
												break 'b16;
											}
										} else {
											(v148, v149) = (v124, v123);
											break 'b16;
										}
									}
								}
							}
							v152 = orr_r(v123, v124);
							(v148, v149) = (v41, v152);
							break 'b16;
						} else {
							(v148, v149) = (v124, v123);
							break 'b16;
						}
					}
					v150 = any(&v148);
					if v150 {
						'b29: {
							if v150 {
								(v234, v235, v236) = (v148, 0u32, splat64(0u64 as u64));
								'l28: loop {
									'b39: {
										v237 = any(&v234);
										if v237 {
											if ((0u32 < v139)) {
												(v245, v246, v247, v248) = (v234, 0u32, splat(0u32 as u32), splat(0u32 as u32));
												'l42: loop {
													'b57: {
														v249 = iadb5a0c4c182cded(cx, fp.wrapping_add(24576), v245, v130, v133, v246, v135, v137);
														if ((v249 != v235)) {
															(v262, v263) = (v247, v248);
															break 'b57;
														} else {
															v268 = any(&v245);
															if v268 {
																'b85: {
																	v276 = (((v133.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v246).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v276 != 6u32)) {
																		v282 = 1u32;
																		break 'b85;
																	} else {
																		v282 = 0u32;
																		break 'b85;
																	}
																}
																'b99: {
																	v283 = (v276 == 6u32);
																	if v283 {
																		v289 = splat(if v283 { u32::MAX } else { 0 });
																		break 'b99;
																	} else {
																		v287 = bsl_r(v245, splat(if ((v276 == 7u32)) { u32::MAX } else { 0 }), splat(if v283 { u32::MAX } else { 0 }));
																		v289 = v287;
																		break 'b99;
																	}
																}
																'b107: {
																	v290 = v289;
																	v291 = bic_r(v245, v290);
																	v295 = bsl_r(v245, add_r(v247, add_r(splat(v282 as u32), bsl_r(v291, splat(0u32 as u32), splat(1u32 as u32)))), v247);
																	if v283 {
																		v301 = splat(if v283 { u32::MAX } else { 0 });
																		break 'b107;
																	} else {
																		v299 = bsl_r(v245, splat(if ((v276 == 7u32)) { u32::MAX } else { 0 }), splat(if v283 { u32::MAX } else { 0 }));
																		v301 = v299;
																		break 'b107;
																	}
																}
																v302 = v301;
																v303 = and_r(v245, v302);
																v305 = bsl_r(v303, add_r(v248, splat(1u32 as u32)), v248);
																(v262, v263) = (v295, v305);
																break 'b57;
															} else {
																(v262, v263) = (v247, v248);
																break 'b57;
															}
														}
													}
													v264 = bic_r(v245, v149);
													v265 = any(&v264);
													if v265 {
														v307 = v246.wrapping_add(1u32);
														if v265 {
															if ((v307 < v139)) {
																(v245, v246, v247, v248) = (v264, v307, v262, v263);
																continue 'l42;
															} else {
																(v252, v253) = (v263, v262);
																break 'b39;
															}
														} else {
															(v252, v253) = (v263, v262);
															break 'b39;
														}
													} else {
														(v252, v253) = (v263, v262);
														break 'b39;
													}
												}
											} else {
												(v252, v253) = (splat(0u32 as u32), splat(0u32 as u32));
												break 'b39;
											}
										} else {
											(v252, v253) = (splat(0u32 as u32), splat(0u32 as u32));
											break 'b39;
										}
									}
									'b52: {
										v254 = bic_r(v234, v149);
										v255 = any(&v254);
										if v255 {
											'b60: {
												if v140 {
													(((v133.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v235)) as u64))) as u64)) as *mut u32).write_unaligned((words1(v252)[last(&v254)] as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v327 = ceq_r(v253, splat(0u32 as u32));
											v328 = and_r(v254, v327);
											v329 = bic_r(v254, v328);
											v330 = bic_r(v329, v149);
											v331 = any(&v330);
											if v331 {
												v337 = (((v82.wrapping_add((((2u32.wrapping_add(v235) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v338 = i69bb0c54529c180e(cx, fp.wrapping_add(24576), v330, v67, v337);
												v339 = (words1(v253)[first(&v330) & 15] as u32);
												v340 = i097d2297fb74646d(cx, fp.wrapping_add(24576), v330, v338, v339);
												v342 = ceq_r(v340, splat(4294967295u32 as u32));
												v343 = bic_r(v330, v342);
												v344 = bsl_r(v343, v340, splat(268435455u32 as u32));
												if v331 {
													(v347, v348, v349, v350) = (v330, 0u32, v344, v236);
													'l96: loop {
														'b106: {
															v351 = any(&v347);
															if v351 {
																if ((0u32 < v139)) {
																	(v355, v356, v357, v358) = (v347, 0u32, v349, v350);
																	'l108: loop {
																		'b115: {
																			v359 = iadb5a0c4c182cded(cx, fp.wrapping_add(24576), v355, v130, v133, v356, v135, v137);
																			if ((v359 != v235)) {
																				(v372, v373) = (v357, v358);
																				break 'b115;
																			} else {
																				v378 = any(&v355);
																				if v378 {
																					'b126: {
																						v380 = 8u32.wrapping_mul(v356);
																						v386 = (((v133.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v380.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v387 = (v386 != 6u32);
																						v388 = (v386 == 6u32);
																						if v388 {
																							v395 = splat(if v388 { u32::MAX } else { 0 });
																							break 'b126;
																						} else {
																							v393 = bsl_r(v355, splat(if ((v386 == 7u32)) { u32::MAX } else { 0 }), splat(if v388 { u32::MAX } else { 0 }));
																							v395 = v393;
																							break 'b126;
																						}
																					}
																					'b131: {
																						v396 = (v348 != 0u32);
																						if v396 {
																							v399 = and_r(ceq_r(v395, R([vdupq_n_u32(0); 1])), splat(1));
																							v404 = v399;
																							break 'b131;
																						} else {
																							v402 = (((!v387)) as i32);
																							v404 = splat(v402 as u32);
																							break 'b131;
																						}
																					}
																					v406 = cne_r(v404, R([vdupq_n_u32(0); 1]));
																					v407 = and_r(v355, v406);
																					v408 = bic_r(v355, v407);
																					v409 = bic_r(v408, v149);
																					v410 = any(&v409);
																					if v410 {
																						'b139: {
																							'b138: {
																								if v396 {
																									if v387 {
																										(((v133.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v380.wrapping_add(6u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v357)[last(&v409)] as u32));
																										break 'b139;
																									} else {
																										break 'b138;
																									}
																								} else {
																									break 'b138;
																								}
																							}
																							(((v133.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v380.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v357)[last(&v409)] as u32));
																							break 'b139;
																						}
																						v432 = cne_r(v357, splat(268435455u32 as u32));
																						v433 = and_r(v409, v432);
																						v435 = bsl_r(v433, add_r(v357, splat(1u32 as u32)), v357);
																						v437 = bsl_w(v433, add64(v358, splat64(1u64 as u64)), v358);
																						(v372, v373) = (v435, v437);
																						break 'b115;
																					} else {
																						(v372, v373) = (v357, v358);
																						break 'b115;
																					}
																				} else {
																					(v372, v373) = (v357, v358);
																					break 'b115;
																				}
																			}
																		}
																		v374 = bic_r(v355, v149);
																		v375 = any(&v374);
																		if v375 {
																			v439 = v356.wrapping_add(1u32);
																			if v375 {
																				if ((v439 < v139)) {
																					(v355, v356, v357, v358) = (v374, v439, v372, v373);
																					continue 'l108;
																				} else {
																					(v362, v363) = (v372, v373);
																					break 'b106;
																				}
																			} else {
																				(v362, v363) = (v372, v373);
																				break 'b106;
																			}
																		} else {
																			(v362, v363) = (v372, v373);
																			break 'b106;
																		}
																	}
																} else {
																	(v362, v363) = (v349, v350);
																	break 'b106;
																}
															} else {
																(v362, v363) = (v349, v350);
																break 'b106;
															}
														}
														v364 = bic_r(v347, v149);
														v365 = any(&v364);
														if v365 {
															v447 = v348.wrapping_add(1u32);
															if v365 {
																if ((v447 < 2u32)) {
																	(v347, v348, v349, v350) = (v364, v447, v362, v363);
																	continue 'l96;
																} else {
																	v317 = v363;
																	break 'b52;
																}
															} else {
																v317 = v363;
																break 'b52;
															}
														} else {
															v317 = v363;
															break 'b52;
														}
													}
												} else {
													v317 = v236;
													break 'b52;
												}
											} else {
												v317 = v236;
												break 'b52;
											}
										} else {
											v317 = v236;
											break 'b52;
										}
									}
									if v255 {
										v455 = v235.wrapping_add(1u32);
										if v255 {
											if ((v455 < 8u32)) {
												(v234, v235, v236) = (v254, v455, v317);
												continue 'l28;
											} else {
												v239 = v317;
												break 'b29;
											}
										} else {
											v239 = v317;
											break 'b29;
										}
									} else {
										v239 = v317;
										break 'b29;
									}
								}
							} else {
								v239 = splat64(0u64 as u64);
								break 'b29;
							}
						}
						v240 = bic_r(v148, v149);
						v241 = any(&v240);
						if v241 {
							v463 = v133.wrapping_add(344u64);
							v464 = (((v463 as u64)) as *const u64).read_unaligned();
							(((v463 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v464 as u64), v239))[last(&v240)] as u64));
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
		}
	}
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2509bdd5307a63a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v17: R<1>;
	let mut v48: R<1>;
	let mut v66: bool;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v82: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: u64;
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
	let mut v148: u64;
	let mut v149: u32;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: R<1>;
	let mut v170: u32;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u32;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: u64;
	let mut v192: u64;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v199: u32;
	let mut v200: u32;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v250: R<1>;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v256: u32;
	let mut v258: R<1>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v362: R<1>;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: u64;
	let mut v375: u64;
	let mut v377: u64;
	let mut v378: u64;
	let mut v381: R<2>;
	let mut v382: u64;
	let mut v388: R<2>;
	let mut v393: R<1>;
	let mut v269: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v394: bool;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v401: R<1>;
	let mut v289: u32;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v293: u64;
	let mut v295: u64;
	let mut v297: u64;
	let mut v298: u64;
	let mut v301: R<2>;
	let mut v302: u64;
	let mut v308: R<2>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v314: u32;
	let mut v335: u32;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v590: u32;
	let mut v594: R<1>;
	let mut v417: u64;
	let mut v420: R<1>;
	let mut v422: R<2>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v435: u32;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v448: u64;
	let mut v451: R<1>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v457: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v488: bool;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v502: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v505: u64;
	let mut v510: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v519: R<1>;
	let mut v503: bool;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: u64;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v588: R<1>;
	let mut v529: u64;
	let mut v531: u64;
	let mut v533: u64;
	let mut v534: u64;
	let mut v535: u32;
	let mut v536: R<1>;
	let mut v540: R<1>;
	let mut v541: R<2>;
	let mut v543: R<1>;
	let mut v545: R<2>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v66 = false;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (fp as u64).wrapping_add(7936);
	v78 = (fp as u64).wrapping_add(51200);
	i9698089b3dd3cd53(cx, fp.wrapping_add(34304), v17, v77.wrapping_sub(v78));
	v81 = fla((fp as u64).wrapping_add(7936), 176);
	v82 = (l64(v81)[first(&v17) & 15] as u64);
	core::ptr::copy((v82 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v84 = iaa5f307f01ec3341(cx, fp.wrapping_add(34304), v17, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v88 = id1ba8af78dbc54b1(cx, fp.wrapping_add(34304), v17, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v75) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v105 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v106 = (v105 != 0u32);
			if v106 {
				v113 = v106;
				break 'b5;
			} else {
				v110 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v111 = (v110 != 0u32);
				v113 = v111;
				break 'b5;
			}
		}
		if v113 {
			return ;
		} else {
			v118 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(16u32) as u32), a28);
			v123 = (((v102.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v17, v125);
			v127 = bic_r(v17, v126);
			v128 = any(&v127);
			if v128 {
				v131 = (((v92.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = i69bb0c54529c180e(cx, fp.wrapping_add(34304), v127, v77, v131);
				v134 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v135 = i69bb0c54529c180e(cx, fp.wrapping_add(34304), v127, v77, v134);
				v137 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v138 = i69bb0c54529c180e(cx, fp.wrapping_add(34304), v127, v77, v137);
				v140 = (((v92.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v141 = i69bb0c54529c180e(cx, fp.wrapping_add(34304), v127, v77, v140);
				v143 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = i69bb0c54529c180e(cx, fp.wrapping_add(34304), v127, v77, v143);
				v146 = (((v92.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v147 = i69bb0c54529c180e(cx, fp.wrapping_add(34304), v127, v77, v146);
				v148 = v144.wrapping_add(324u64);
				v149 = (((v148 as u64)) as *const u32).read_unaligned();
				v153 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v149 as u32), v118), splat(3u32 as u32))));
				v156 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v127, v153), 1);
				v159 = cne_r(R([{ let r = 0usize; vshlq_u32(v156.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
				v160 = and_r(v127, v159);
				v161 = orr_r(v126, v160);
				v162 = bic_r(v127, v161);
				v163 = any(&v162);
				if v163 {
					'b16: {
						v166 = (((v95 as u64)) as *const u32).read_unaligned();
						v168 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v169 = i293ed1c7fb6d23de(cx, fp.wrapping_add(34304), v162, v132, v141, v144, v118, v166);
						v170 = (((v148 as u64)) as *const u32).read_unaligned();
						v174 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v170 as u32), v118), splat(0u32 as u32))));
						v177 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v162, v174), 1);
						v178 = i8e6c54258fbdf2b2(cx, fp.wrapping_add(34304), v162, v132, v177, v166);
						v179 = v147.wrapping_add(320u64);
						v180 = (((v179 as u64)) as *const u32).read_unaligned();
						v181 = v180.wrapping_sub(1u32);
						v183 = (((v92.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
						v184 = i69bb0c54529c180e(cx, fp.wrapping_add(34304), v162, v77, v183);
						v186 = (((v92.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v187 = i69bb0c54529c180e(cx, fp.wrapping_add(34304), v162, v77, v186);
						v189 = (((v92.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v190 = i69bb0c54529c180e(cx, fp.wrapping_add(34304), v162, v77, v189);
						v191 = (fp as u64).wrapping_add(22784);
						v192 = (fp as u64).wrapping_add(37888);
						id0567631421cdd28(cx, fp.wrapping_add(34304), v162, v92, v184, v187, 5u32, v168, 2u32, v190, v191.wrapping_sub(v192));
						v195 = fla((fp as u64).wrapping_add(22784), 56);
						v196 = (l64(v195)[first(&v162) & 15] as u64);
						core::ptr::copy((v196 as u64) as *const u8, (v191 as u64) as *mut u8, 56);
						v199 = (((v191.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v200 = (((v148 as u64)) as *const u32).read_unaligned();
						v204 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v200 as u32), v118), splat(2u32 as u32))));
						v207 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v162, v204), 1);
						v208 = v207;
						v209 = i19bcf4884fa705cd(cx, fp.wrapping_add(34304), v162, v132, v141, v144, v118, v166);
						v210 = cne_r(v209, splat(4294967295u32 as u32));
						v211 = i564e5f8161b50048(cx, fp.wrapping_add(34304), v162, v132, v141, v144, v118, v166, v168);
						v212 = i8944a1576d0a6d50(cx, fp.wrapping_add(34304), v162, v77, v132, v135, v138, v141, v191, v144, v118, v178, v211);
						v213 = and_r(v212, splat(v181 as u32));
						if v163 {
							if ((0u32 <= v181)) {
								(v216, v217, v218, v219, v220) = (v162, v213, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
								'l17: loop {
									'b24: {
										v221 = v147.wrapping_add(384u64);
										v222 = mul_r(splat(16u32 as u32), v217);
										v224 = add64(splat64(v221 as u64), cat_w(v222, R([vdupq_n_u32(0); 1])));
										v225 = { let mut b = bits(&v216); let mut o = [0; 16]; if b != 0 { let _ix = words1(v222); let _ab: u64 = 0u64.wrapping_add((v221 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v227 = ceq_r(v225, splat(0u32 as u32));
										v228 = and_r(v216, v227);
										v229 = any(&v228);
										if v229 {
											v240 = { let mut b = bits(&v228); let mut o = [0; 16]; if b != 0 { let _ix = words1(v222); let _ab: u64 = 0u64.wrapping_add((v221 as u64)); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v118, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
											v241 = bsl_r(v228, v240, v225);
											v244 = v241;
											break 'b24;
										} else {
											v244 = v225;
											break 'b24;
										}
									}
									'b31: {
										v246 = ceq_r(v244, splat(0u32 as u32));
										v247 = and_r(v216, v246);
										v248 = any(&v247);
										if v248 {
											v250 = bsl_r(v247, splat(if true { u32::MAX } else { 0 }), v218);
											v251 = (((v179 as u64)) as *const u32).read_unaligned();
											v253 = 384u32.wrapping_add(16u32.wrapping_mul(v251));
											v255 = (((v147.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
											v256 = 8u32.wrapping_mul(v255);
											v258 = add_r(splat(v253 as u32), mul_r(splat(v256 as u32), v217));
											(v267, v268) = (v247, 0u32);
											'l30: loop {
												'b41: {
													v269 = any(&v267);
													if v269 {
														v274 = add_r(v178, splat(8u32 as u32));
														v277 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v267, v274), 1);
														v278 = i549e902dd2ce1ede(cx, fp.wrapping_add(35328), v267, v132, v178);
														v279 = v278;
														v280 = bic_r(v267, v279);
														v284 = clt_r(splat(v268 as u32), sub_r(v277, bsl_r(v280, splat(0u32 as u32), splat(1u32 as u32))));
														v285 = and_r(v267, v284);
														v286 = any(&v285);
														if v286 {
															v289 = 8u32.wrapping_mul(v268);
															v290 = add_r(v258, splat(v289 as u32));
															v292 = add64(splat64(v147 as u64), cat_w(v290, R([vdupq_n_u32(0); 1])));
															v293 = (fp as u64).wrapping_add(34304);
															core::ptr::copy((v77 as u64) as *const u8, (v293 as u64) as *mut u8, 176);
															v295 = (fp as u64).wrapping_add(40960);
															core::ptr::copy((v191 as u64) as *const u8, (v295 as u64) as *mut u8, 56);
															v297 = (fp as u64).wrapping_add(43776);
															v298 = (fp as u64).wrapping_add(81408);
															ie01c505effd3bd5d(cx, fp.wrapping_add(53760), v285, v293, v132, v135, v138, v141, v295, v144, v297.wrapping_sub(v298));
															v301 = fla((fp as u64).wrapping_add(43776), 296);
															v302 = (l64(v301)[first(&v285) & 15] as u64);
															core::ptr::copy((v302 as u64) as *const u8, (v297 as u64) as *mut u8, 296);
															v308 = i69d69cfaa0f49fcc(cx, fp.wrapping_add(53760), v285, v297, v118, add_r(v178, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v268))) as u32)));
															{ let i = words1(v290); stj_u64(v285, v308, |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v310 = bic_r(v285, v161);
															v311 = any(&v310);
															if v311 {
																v314 = v268.wrapping_add(1u32);
																(v267, v268) = (v310, v314);
																continue 'l30;
															} else {
																break 'b41;
															}
														} else {
															break 'b41;
														}
													} else {
														break 'b41;
													}
												}
												v271 = bic_r(v247, v161);
												v272 = orr_r(v219, v271);
												(v261, v262) = (v272, v250);
												break 'b31;
											}
										} else {
											(v261, v262) = (v219, v218);
											break 'b31;
										}
									}
									'b42: {
										v263 = bic_r(v216, v261);
										v264 = bic_r(v263, v161);
										v265 = any(&v264);
										if v265 {
											v318 = ifb463512acf86a42(cx, fp.wrapping_add(34304), v264, v77, v132, v135, v138, v141, v191, v144, v118, v178, v211, sub_r(v244, splat(1u32 as u32)), v166, v168);
											v319 = v318;
											v320 = and_r(v264, v319);
											v321 = orr_r(v261, v320);
											v322 = bic_r(v264, v321);
											v323 = bic_r(v322, v161);
											v326 = bsl_r(v323, and_r(add_r(v217, splat(1u32 as u32)), splat(v181 as u32)), v217);
											(v329, v330) = (v321, v326);
											break 'b42;
										} else {
											(v329, v330) = (v261, v217);
											break 'b42;
										}
									}
									v331 = bic_r(v216, v329);
									v332 = bic_r(v331, v161);
									v333 = any(&v332);
									if v333 {
										v335 = v220.wrapping_add(1u32);
										if v333 {
											if ((v335 <= v181)) {
												(v216, v217, v218, v219, v220) = (v332, v330, v262, v329, v335);
												continue 'l17;
											} else {
												(v231, v232) = (v330, v262);
												break 'b16;
											}
										} else {
											(v231, v232) = (v330, v262);
											break 'b16;
										}
									} else {
										(v231, v232) = (v330, v262);
										break 'b16;
									}
								}
							} else {
								(v231, v232) = (v213, splat(if false { u32::MAX } else { 0 }));
								break 'b16;
							}
						} else {
							(v231, v232) = (v213, splat(if false { u32::MAX } else { 0 }));
							break 'b16;
						}
					}
					if v163 {
						'b25: {
							v343 = fla((fp as u64).wrapping_add(27648), 24);
							v344 = i07e1bedd5a75e8cf(cx, fp.wrapping_add(34304), v162, splat64(v132 as u64), splat64(v141 as u64), splat64(v144 as u64), v118, v166, v168, v343);
							v345 = v344;
							v346 = and_r(v162, v345);
							v347 = any(&v346);
							if v347 {
								i1a78817cff283908(cx, fp.wrapping_add(34304), v346, splat64(v77 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v191 as u64), splat64(v144 as u64), splat64(v147 as u64), v118, v178, v343, v166, v168);
								break 'b25;
							} else {
								break 'b25;
							}
						}
						'b32: {
							v353 = i549e902dd2ce1ede(cx, fp.wrapping_add(34304), v162, v132, v178);
							v354 = v353;
							v355 = and_r(v162, v354);
							v356 = bic_r(v162, v354);
							v357 = any(&v355);
							if v357 {
								v362 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v231), splat(1u32 as u32))));
								v363 = sx64(v208);
								v364 = add_r(v178, splat(8u32 as u32));
								v367 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v355, v364), 1);
								v368 = i549e902dd2ce1ede(cx, fp.wrapping_add(35328), v355, v132, v178);
								v369 = v368;
								v370 = bic_r(v355, v369);
								v372 = sub_r(v367, bsl_r(v370, splat(0u32 as u32), splat(1u32 as u32)));
								v373 = (fp as u64).wrapping_add(34304);
								core::ptr::copy((v77 as u64) as *const u8, (v373 as u64) as *mut u8, 176);
								v375 = (fp as u64).wrapping_add(40960);
								core::ptr::copy((v191 as u64) as *const u8, (v375 as u64) as *mut u8, 56);
								v377 = (fp as u64).wrapping_add(43776);
								v378 = (fp as u64).wrapping_add(81408);
								ie01c505effd3bd5d(cx, fp.wrapping_add(53760), v355, v373, v132, v135, v138, v141, v375, v144, v377.wrapping_sub(v378));
								v381 = fla((fp as u64).wrapping_add(43776), 296);
								v382 = (l64(v381)[first(&v355) & 15] as u64);
								core::ptr::copy((v382 as u64) as *const u8, (v377 as u64) as *mut u8, 296);
								v388 = i69d69cfaa0f49fcc(cx, fp.wrapping_add(53760), v355, v377, v118, add_r(v178, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v372)))));
								i1d3a566465d17d4f(cx, fp.wrapping_add(34304), v355, v147, v362, mul64(v363, v388));
								v393 = v232;
								break 'b32;
							} else {
								v393 = splat(if v66 { u32::MAX } else { 0 });
								break 'b32;
							}
						}
						'b45: {
							v394 = any(&v356);
							if v394 {
								'b50: {
									v396 = v210;
									v397 = bic_r(v356, v396);
									v398 = any(&v397);
									if v398 {
										v407 = ia6831a88f2d0de84(cx, fp.wrapping_add(34304), v397, v132, v178);
										v408 = bsl_r(v397, v407, v210);
										v411 = v408;
										break 'b50;
									} else {
										v411 = v210;
										break 'b50;
									}
								}
								'b59: {
									v412 = v411;
									v413 = and_r(v356, v412);
									v414 = bic_r(v356, v412);
									v415 = any(&v413);
									if v415 {
										v417 = v147.wrapping_add(384u64);
										v420 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v231), splat(1u32 as u32)));
										v422 = add64(splat64(v417 as u64), cat_w(v420, R([vdupq_n_u32(0); 1])));
										{ let mut b = bits(&v413); if b != 0 { let _ix = words1(v420); let _ab: u64 = 0u64.wrapping_add((v417 as u64)); let xs = words1(v208);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
										v425 = bsl_r(v413, v232, v393);
										v428 = v425;
										break 'b59;
									} else {
										v428 = v393;
										break 'b59;
									}
								}
								v429 = any(&v414);
								if v429 {
									'b64: {
										v431 = and_r(v211, splat(2147483647u32 as u32));
										v433 = add_r(splat(v168.wrapping_mul(8u32) as u32), v431);
										v435 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v438 = add_r(add_r(splat(v435 as u32), mul_r(splat(128u32 as u32), v433)), splat(8u32 as u32));
										v441 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v414, v438), 1);
										v442 = cne_r(v441, splat(0u32 as u32));
										v443 = v442;
										v444 = and_r(v414, v443);
										v445 = any(&v444);
										if v445 {
											v448 = v147.wrapping_add(384u64);
											v451 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v231), splat(2u32 as u32)));
											v453 = add64(splat64(v448 as u64), cat_w(v451, R([vdupq_n_u32(0); 1])));
											v454 = i123e25168a924daa(cx, fp.wrapping_add(34304), v444, v77, v132, v141, v191, v144, v118);
											{ let mut b = bits(&v444); if b != 0 { let _ix = words1(v451); let _ab: u64 = 0u64.wrapping_add((v448 as u64)); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v454))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
											break 'b64;
										} else {
											break 'b64;
										}
									}
									v461 = ceq_r(v232, R([vdupq_n_u32(0); 1]));
									v462 = and_r(v414, v461);
									v463 = bic_r(v414, v461);
									v464 = bsl_r(v462, splat(if false { u32::MAX } else { 0 }), v428);
									v465 = any(&v463);
									if v465 {
										'b71: {
											v469 = and_r(v442, splat(if ((v199 != 0u32)) { u32::MAX } else { 0 }));
											v470 = and_r(v463, v469);
											v471 = bic_r(v463, v469);
											v472 = any(&v470);
											if v472 {
												v475 = fla((fp as u64).wrapping_add(29184), 128);
												v476 = if67b5ec9594e0ce4(cx, fp.wrapping_add(34304), v470, splat64(v77 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v191 as u64), splat64(v144 as u64), v118, v178, v475);
												v477 = i258996524fe27a7b(cx, fp.wrapping_add(34304), v470, splat64(v77 as u64), splat64(v141 as u64), splat64(v191 as u64), v431, v475, v476);
												v479 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v208.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v480 = and_r(v470, v479);
												v481 = bic_r(v470, v479);
												v482 = ceq_r(v477, splat(0u32 as u32));
												v483 = bsl_r(v480, v482, v464);
												v484 = any(&v481);
												if v484 {
													'b78: {
														v490 = v482;
														v491 = and_r(v481, v490);
														v492 = bic_r(v481, v490);
														v493 = any(&v491);
														if v493 {
															'b81: {
																v496 = ceq_r(v169, splat(4294967295u32 as u32));
																v497 = v496;
																v498 = bic_r(v491, v497);
																v499 = any(&v498);
																if v499 {
																	v505 = (fp as u64).wrapping_add(34304);
																	core::ptr::copy((v77 as u64) as *const u8, (v505 as u64) as *mut u8, 176);
																	v510 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(2u32 as u32))));
																	v513 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v498, v510), 1);
																	v514 = i838599ebd2eb5ce8(cx, fp.wrapping_add(41984), v498, v505, v147, v231, v476, v513);
																	v516 = bsl_r(v498, ceq_r(v514, splat(4294967295u32 as u32)), v496);
																	v519 = v516;
																	break 'b81;
																} else {
																	v519 = v496;
																	break 'b81;
																}
															}
															v520 = bsl_r(v491, v519, v483);
															v502 = v520;
															break 'b78;
														} else {
															v502 = v483;
															break 'b78;
														}
													}
													v503 = any(&v492);
													if v503 {
														'b87: {
															v523 = ceq_r(and_r(v477, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v524 = v523;
															v525 = and_r(v492, v524);
															v526 = any(&v525);
															if v526 {
																v529 = (fp as u64).wrapping_add(34304);
																core::ptr::copy((v77 as u64) as *const u8, (v529 as u64) as *mut u8, 176);
																v531 = (fp as u64).wrapping_add(39936);
																core::ptr::copy((v191 as u64) as *const u8, (v531 as u64) as *mut u8, 56);
																v533 = (((v531 as u64)) as *const u64).read_unaligned();
																v534 = (fp as u64).wrapping_add(39968);
																v535 = (((v534 as u64)) as *const u32).read_unaligned();
																v536 = add_r(splat(v535 as u32), v431);
																v540 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v533 as u64))) as *const u32, v536.0[r], v525.0[r]) }]);
																v541 = i7a377461558249a5(cx, fp.wrapping_add(42496), v525, v529, v540);
																v543 = sub_r(and_r(v477, splat(268435455u32 as u32)), splat(1u32 as u32));
																v545 = lda_u64_o(add64(v541, splat64(600u64 as u64)), v525);
																v551 = lda_u32_o(add64(v541, add64(v545, mul64(splat64(4u64 as u64), cat_w(v543, R([vdupq_n_u32(0); 1]))))), v525);
																v553 = bsl_r(v525, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v551.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v523);
																v556 = v553;
																break 'b87;
															} else {
																v556 = v523;
																break 'b87;
															}
														}
														v557 = bsl_r(v492, v556, v502);
														v487 = v557;
														break 'b71;
													} else {
														v487 = v502;
														break 'b71;
													}
												} else {
													v487 = v483;
													break 'b71;
												}
											} else {
												v487 = v464;
												break 'b71;
											}
										}
										v488 = any(&v471);
										if v488 {
											'b84: {
												v559 = ceq_r(v169, splat(4294967295u32 as u32));
												v560 = v559;
												v561 = bic_r(v471, v560);
												v562 = any(&v561);
												if v562 {
													v565 = add_r(v178, splat(8u32 as u32));
													v568 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v561, v565), 1);
													v569 = (fp as u64).wrapping_add(34304);
													core::ptr::copy((v77 as u64) as *const u8, (v569 as u64) as *mut u8, 176);
													v574 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(2u32 as u32))));
													v577 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v561, v574), 1);
													v578 = i838599ebd2eb5ce8(cx, fp.wrapping_add(41984), v561, v569, v147, v231, v568, v577);
													v579 = cne_r(v578, splat(4294967295u32 as u32));
													v580 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v208.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
													v581 = and_r(v579, splat(1));
													v584 = bsl_r(v561, ceq_r(v581, and_r(v580, splat(1))), v559);
													v587 = v584;
													break 'b84;
												} else {
													v587 = v559;
													break 'b84;
												}
											}
											v588 = bsl_r(v471, v587, v487);
											v401 = v588;
											break 'b45;
										} else {
											v401 = v487;
											break 'b45;
										}
									} else {
										v401 = v464;
										break 'b45;
									}
								} else {
									v401 = v428;
									break 'b45;
								}
							} else {
								v401 = v393;
								break 'b45;
							}
						}
						v403 = ceq_r(v401, R([vdupq_n_u32(0); 1]));
						v404 = and_r(v162, v403);
						v405 = any(&v404);
						if v405 {
							v590 = (((v148 as u64)) as *const u32).read_unaligned();
							v594 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v590 as u32), v118), splat(3u32 as u32))));
							stg_u32_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v594, 1, v404, splat(1879048191u32 as u32));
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
		}
	}
}

