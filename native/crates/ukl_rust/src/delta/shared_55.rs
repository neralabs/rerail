//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_open`, called.
pub(super) unsafe extern "C" fn ib95df7d970515e35(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u32, a5: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v13: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v53: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v104: u64;
	let mut v317: u64;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v55: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: R<4>;
	let mut v315: u64;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v119: u32;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v147: R<4>;
	let mut v151: R<4>;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v175: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v183: R<4>;
	let mut v187: u64;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: u32;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v241: u32;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v260: u64;
	let mut v263: u64;
	let mut v266: u64;
	let mut v271: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v282: u32;
	let mut v290: u32;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v300: R<2>;
	let mut v304: u64;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v310: R<2>;
	let mut v312: R<2>;
	v13 = k;
	v39 = add64(a0, splat64(184u64 as u64));
	v40 = lda_u64(v39, v13);
	v42 = lda_u32_o(add64(v40, splat64(0u64 as u64)), v13);
	v43 = lda_u64(a1, v13);
	v45 = lda_u32_o(add64(v43, splat64(0u64 as u64)), v13);
	v46 = lda_u64(a1, v13);
	v48 = lda_u32_o(add64(v46, splat64(4u64 as u64)), v13);
	v49 = sub_r(v45, v48);
	(v51, v52) = (v13, 0u32);
	'l1: loop {
		'b6: {
			v53 = any(&v51);
			if v53 {
				v97 = clt_r(splat(v52 as u32), v42);
				v98 = and_r(v51, v97);
				v99 = any(&v98);
				if v99 {
					v102 = fla((fp as u64).wrapping_add(14080), 4);
					v104 = ((v52 as u64)).wrapping_mul(4u64);
					v317 = v104.wrapping_shl(5u64 as u32);
					v105 = add64(v102, splat64(v317 as u64));
					v106 = lda_u64(v39, v98);
					v110 = lda_u8(add64(v106, splat64(((32u32.wrapping_add(v52) as u64)) as u64)), v98);
					v113 = ceq_r(v110, splat(1u32 as u32));
					v114 = bic_r(v98, v113);
					{ let v = bsl_r(v114, splat(65540u32 as u32), splat(8u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v317 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v98, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v317 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					if v99 {
						v119 = v52.wrapping_add(1u32);
						(v51, v52) = (v98, v119);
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
		v55 = (fp as u64).wrapping_add(16128);
		core::ptr::write_bytes((v55 as u64) as *mut u8, 0, 24);
		(((v55 as u64)) as *mut u32).write_unaligned(65540u32);
		v58 = (fp as u64).wrapping_add(16132);
		(((v58 as u64)) as *mut u32).write_unaligned(8u32);
		v60 = (fp as u64).wrapping_add(16136);
		(((v60 as u64)) as *mut u32).write_unaligned(4u32);
		v62 = (fp as u64).wrapping_add(16140);
		(((v62 as u64)) as *mut u32).write_unaligned(4u32);
		v64 = (fp as u64).wrapping_add(16144);
		(((v64 as u64)) as *mut u32).write_unaligned(4u32);
		v66 = (fp as u64).wrapping_add(16148);
		(((v66 as u64)) as *mut u32).write_unaligned(4u32);
		v68 = (fp as u64).wrapping_add(16896);
		core::ptr::write_bytes((v68 as u64) as *mut u8, 0, 8);
		(((v68 as u64)) as *mut u32).write_unaligned(65540u32);
		v71 = (fp as u64).wrapping_add(16900);
		(((v71 as u64)) as *mut u32).write_unaligned(4u32);
		v73 = fla((fp as u64).wrapping_add(14080), 4);
		v315 = (fp as u64).wrapping_add(14080);
		v74 = lda_u64(v39, v13);
		v76 = lda_u8_o(add64(v74, splat64(48u64 as u64)), v13);
		v77 = v76;
		v78 = (words2(v42)[first(&v13) & 7] as u32);
		v79 = (words2(v77)[first(&v13) & 7] as u32);
		v80 = (words2(v48)[first(&v13) & 7] as u32);
		v81 = ida4b08ad0eea634f(cx, fp.wrapping_add(26112), v13[0], v13[1], a2, a5, 1u32, v315, v78, v79, v80);
		v82 = (words2(v45)[first(&v13) & 7] as u32);
		v83 = ia8d657c2d598e540(cx, fp.wrapping_add(26112), v13[0], v13[1], a2, a5, 1u32, v55, 6u32, 0u32, v82);
		v84 = (words2(v49)[first(&v13) & 7] as u32);
		v85 = ia8d657c2d598e540(cx, fp.wrapping_add(26112), v13[0], v13[1], a2, a5, 1u32, v68, 2u32, 0u32, v84);
		v86 = ceq_r(v81, splat(4294967295u32 as u32));
		v88 = orr_r(v86, ceq_r(v83, splat(4294967295u32 as u32)));
		v91 = orr_r(v88, ceq_r(v85, splat(4294967295u32 as u32)));
		v92 = and_r(v13, v91);
		v93 = bic_r(v13, v92);
		v94 = any(&v93);
		if v94 {
			'b15: {
				v122 = add64(a0, splat64(208u64 as u64));
				v123 = lda_u32(v122, v93);
				v125 = cne_r(v123, splat(4294967295u32 as u32));
				v126 = and_r(v93, v125);
				v127 = any(&v126);
				if v127 {
					'b16: {
						v130 = lda_u32(v122, v126);
						v131 = fla((fp as u64).wrapping_add(20480), 80);
						v132 = (l64(a0)[first(&v126) & 7] as u64);
						v134 = eq64(a0, splat64(v132 as u64));
						v135 = bic_r(v126, v134);
						v136 = any(&v135);
						if v136 {
							i740b77c32bd88b59(cx, fp.wrapping_add(26112), v126[0], v126[1], a0[0], a0[1], a0[2], a0[3], v130[0], v130[1]);
							v147 = fla((fp as u64).wrapping_add(34816), 80);
							cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(34816), &v126, 80);
							break 'b16;
						} else {
							i95f3445836814b05(cx, fp.wrapping_add(26112), v126[0], v126[1], v132, v130[0], v130[1]);
							v151 = fla((fp as u64).wrapping_add(34816), 80);
							cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(34816), &v126, 80);
							break 'b16;
						}
					}
					v155 = ld_u32(((fp as u64).wrapping_add(20480).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v156 = lda_u32(v122, v126);
					v157 = lda_u32(v122, v126);
					v158 = iac68457e1027d9d1(cx, fp.wrapping_add(26112), v126[0], v126[1], a0[0], a0[1], a0[2], a0[3], v157[0], v157[1]);
					v160 = lda_u64_o(add64(v158, splat64(336u64 as u64)), v126);
					v161 = lo::<2, 4>(v160);
					v162 = add_r(v81, splat(8u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v162, 1, v126, v155);
					v166 = add_r(v81, splat(208u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v166, 1, v126, v156);
					v170 = add_r(v81, splat(144u32 as u32));
					v172 = add64(splat64(a2 as u64), cat_w(v170, R([vdupq_n_u32(0); 2])));
					stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v170, 1, v126, cat_w(v161, R([vdupq_n_u32(0); 2])));
					v175 = add_r(v81, splat(4u32 as u32));
					v177 = add64(splat64(a2 as u64), cat_w(v175, R([vdupq_n_u32(0); 2])));
					v178 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v126, v175), 1);
					{ let i = words2(v175); stj_u32(v126, orr_r(v178, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b19: {
				v139 = fla((fp as u64).wrapping_add(17920), 216);
				v140 = (l64(a0)[first(&v93) & 7] as u64);
				v142 = eq64(a0, splat64(v140 as u64));
				v143 = bic_r(v93, v142);
				v144 = any(&v143);
				if v144 {
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(26112), v93[0], v93[1], a0[0], a0[1], a0[2], a0[3]);
					v183 = fla((fp as u64).wrapping_add(41984), 216);
					cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(41984), &v93, 216);
					break 'b19;
				} else {
					i5d5a4d28e9d42f8a(cx, fp.wrapping_add(26112), v93[0], v93[1], v140);
					v187 = (fp as u64).wrapping_add(41984);
					cpy(at((fp as u64).wrapping_add(17920), iota(0), 216), [(v187 as u64); 8], &v93, 216);
					break 'b19;
				}
			}
			'b22: {
				v190 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 216);
				v191 = (((fp as u64).wrapping_add(17920).wrapping_add(first(&v93) as u64 * 216)) as *const u32).read_unaligned();
				v192 = i60c55cdcceaf05c1(cx, fp.wrapping_add(26112), v93[0], v93[1], a2, a5, 1u32, v81[0], v81[1], v191, true);
				v193 = ceq_r(v192, R([vdupq_n_u32(0); 2]));
				v194 = v193;
				v195 = bic_r(v93, v194);
				v196 = any(&v195);
				if v196 {
					v198 = i60c55cdcceaf05c1(cx, fp.wrapping_add(26112), v195[0], v195[1], a2, a5, 1u32, v83[0], v83[1], 0u32, false);
					v200 = bsl_r(v195, ceq_r(v198, R([vdupq_n_u32(0); 2])), v193);
					v203 = v200;
					break 'b22;
				} else {
					v203 = v193;
					break 'b22;
				}
			}
			'b25: {
				v204 = v203;
				v205 = bic_r(v93, v204);
				v206 = any(&v205);
				if v206 {
					v208 = i60c55cdcceaf05c1(cx, fp.wrapping_add(26112), v205[0], v205[1], a2, a5, 1u32, v85[0], v85[1], 0u32, false);
					v210 = bsl_r(v205, ceq_r(v208, R([vdupq_n_u32(0); 2])), v203);
					v213 = v210;
					break 'b25;
				} else {
					v213 = v203;
					break 'b25;
				}
			}
			v214 = v213;
			v215 = and_r(v93, v214);
			v216 = orr_r(v92, v215);
			v217 = bic_r(v93, v216);
			v218 = any(&v217);
			if v218 {
				'b30: {
					v220 = lda_u64(v39, v217);
					v222 = lda_u32_o(add64(v220, splat64(12u64 as u64)), v217);
					v223 = cne_r(v222, splat(0u32 as u32));
					v224 = ceq_r(v223, R([vdupq_n_u32(0); 2]));
					v225 = v224;
					v226 = and_r(v217, v225);
					v227 = any(&v226);
					if v227 {
						v230 = (words2(v48)[first(&v226) & 7] as u32);
						v231 = i55f59ecd8f6fafe3(cx, fp.wrapping_add(26112), v226[0], v226[1], a2, a5, 1u32, v81[0], v81[1], v230);
						v233 = bsl_r(v226, ceq_r(v231, R([vdupq_n_u32(0); 2])), v224);
						v236 = v233;
						break 'b30;
					} else {
						v236 = v224;
						break 'b30;
					}
				}
				'b33: {
					v237 = v236;
					v238 = bic_r(v217, v237);
					v239 = any(&v238);
					if v239 {
						v241 = (words2(v49)[first(&v238) & 7] as u32);
						v242 = i55f59ecd8f6fafe3(cx, fp.wrapping_add(26112), v238[0], v238[1], a2, a5, 1u32, v85[0], v85[1], v241);
						v244 = bsl_r(v238, ceq_r(v242, R([vdupq_n_u32(0); 2])), v236);
						v247 = v244;
						break 'b33;
					} else {
						v247 = v236;
						break 'b33;
					}
				}
				v248 = v247;
				v249 = and_r(v217, v248);
				v250 = orr_r(v216, v249);
				v251 = bic_r(v217, v250);
				v252 = any(&v251);
				if v252 {
					'b39: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v260 = a2.wrapping_add(336u64);
						(((v260 as u64)) as *mut u64).write_unaligned((l64(cat_w(v81, R([vdupq_n_u32(0); 2])))[last(&v251)] as u64));
						v263 = a2.wrapping_add(344u64);
						(((v263 as u64)) as *mut u64).write_unaligned((l64(cat_w(v83, R([vdupq_n_u32(0); 2])))[last(&v251)] as u64));
						v266 = a2.wrapping_add(352u64);
						(((v266 as u64)) as *mut u64).write_unaligned((l64(cat_w(v85, R([vdupq_n_u32(0); 2])))[last(&v251)] as u64));
						if v252 {
							v271 = 360u32;
							'l38: loop {
								(((a2.wrapping_add(((v271 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v252 {
									v282 = v271.wrapping_add(4u32);
									if v252 {
										if ((v282 < 432u32)) {
											v271 = v282;
											continue 'l38;
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							}
						} else {
							break 'b39;
						}
					}
					'b48: {
						v276 = v223;
						v277 = and_r(v251, v276);
						v278 = any(&v277);
						if v278 {
							v290 = (words2(v48)[first(&v277) & 7] as u32);
							v291 = i2b29f0e501d909a9(cx, fp.wrapping_add(26112), v277[0], v277[1], a0[0], a0[1], a0[2], a0[3], a2, v290, a5);
							v293 = ceq_r(v291, splat(4294967295u32 as u32));
							v294 = and_r(v277, v293);
							v295 = orr_r(v250, v294);
							v296 = bic_r(v277, v295);
							v297 = any(&v296);
							if v297 {
								v304 = a2.wrapping_add(392u64);
								(((v304 as u64)) as *mut u64).write_unaligned((l64(cat_w(v291, R([vdupq_n_u32(0); 2])))[last(&v296)] as u64));
								v300 = v295;
								break 'b48;
							} else {
								v300 = v295;
								break 'b48;
							}
						} else {
							v300 = v250;
							break 'b48;
						}
					}
					v301 = bic_r(v251, v300);
					v302 = any(&v301);
					if v302 {
						v310 = lda_u32_o(add64(a3, splat64(32u64 as u64)), v301);
						v312 = { let c0: R<4> = cat_w(v310, R([vdupq_n_u32(0); 2])); idd8b07a493d32587(cx, fp.wrapping_add(26112), v301[0], v301[1], a5, a4, c0[0], c0[1], c0[2], c0[3]) };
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

/// `chains_names_inner`, called.
pub(super) unsafe extern "C" fn ib9a88646caefa920(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v29: R<2>;
	let mut v77: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v85: u32;
	let mut v89: u32;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v111: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v116: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u64;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v168: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v178: u32;
	let mut v186: u32;
	let mut v199: R<2>;
	let mut v231: u32;
	let mut v195: u64;
	let mut v203: u64;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u32;
	let mut v237: u32;
	let mut v238: u64;
	let mut v240: u64;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v246: u32;
	let mut v248: u64;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v210: u32;
	let mut v214: u32;
	let mut v212: u32;
	let mut v223: u32;
	let mut v297: u32;
	let mut v215: u64;
	let mut v217: u64;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v298: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v305: u32;
	let mut v307: u32;
	let mut v309: u32;
	let mut v315: u32;
	let mut v317: u32;
	let mut v319: u32;
	let mut v326: u32;
	let mut v331: u32;
	let mut v339: u32;
	v29 = k;
	v77 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3 as u64)) as *const u32).read_unaligned();
	v79 = (fp as u64).wrapping_add(7936);
	v80 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(24576), v29[0], v29[1]);
	v82 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v82 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	core::ptr::copy((v80 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	v85 = i21caf6f2fed31640(cx, fp.wrapping_add(24576), v29[0], v29[1], a27);
	if ((v85 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v89 = i7ae4700ab417ae6a(cx, fp.wrapping_add(24576), v29[0], v29[1], v85);
			v93 = a1.wrapping_add((((v85.wrapping_mul(v77) as u64)).wrapping_mul(4u64)));
			v99 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v103 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v104 = (v103 != 0u32);
			if v104 {
				v111 = v104;
				break 'b5;
			} else {
				v108 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v109 = (v108 != 0u32);
				v111 = v109;
				break 'b5;
			}
		}
		if v111 {
			return ;
		} else {
			v116 = add_r(splat(a27.wrapping_sub(v89).wrapping_mul(8u32) as u32), a28);
			v121 = (((v100.wrapping_add((((0u32.wrapping_add(v78) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v123 = cge_r(v116, splat(v121 as u32));
			v124 = and_r(v29, v123);
			v125 = bic_r(v29, v124);
			v126 = any(&v125);
			if v126 {
				'b13: {
					v129 = (((v93.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v130 = ifb64803d849ff25c(cx, fp.wrapping_add(24576), v125[0], v125[1], v79, v129);
					v132 = (((v93.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v133 = ifb64803d849ff25c(cx, fp.wrapping_add(24576), v125[0], v125[1], v79, v132);
					v134 = (fp as u64).wrapping_add(20480);
					v136 = (((v93.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v137 = ifb64803d849ff25c(cx, fp.wrapping_add(24576), v125[0], v125[1], v79, v136);
					v138 = (fp as u64).wrapping_add(24832);
					core::ptr::write_bytes((v138 as u64) as *mut u8, 0, 16);
					(((v138 as u64)) as *mut u64).write_unaligned(v137);
					v141 = (fp as u64).wrapping_add(24840);
					v143 = (((v137.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v141 as u64)) as *mut u32).write_unaligned(v143);
					v145 = (fp as u64).wrapping_add(25600);
					core::ptr::copy((v138 as u64) as *const u8, (v145 as u64) as *mut u8, 16);
					v147 = (fp as u64).wrapping_add(20992);
					core::ptr::copy((v145 as u64) as *const u8, (v147 as u64) as *mut u8, 16);
					core::ptr::copy((v147 as u64) as *const u8, (v134 as u64) as *mut u8, 16);
					if v126 {
						v152 = 0u32;
						'l12: loop {
							v153 = (fp as u64).wrapping_add(21760);
							v155 = (((v133.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							v157 = v155.wrapping_sub(33u32).wrapping_add(v152);
							v158 = (fp as u64).wrapping_add(22528);
							ibf680e1f47d83d6c(cx, fp.wrapping_add(24576), v125[0], v125[1], v133, v157);
							v160 = (fp as u64).wrapping_add(27136);
							core::ptr::copy((v160 as u64) as *const u8, (v158 as u64) as *mut u8, 24);
							core::ptr::copy((v158 as u64) as *const u8, (v153 as u64) as *mut u8, 24);
							v163 = id0793243686a7001(cx, fp.wrapping_add(24576), v125[0], v125[1], v153);
							v164 = if2ae9c7e53a82e53(cx, fp.wrapping_add(24576), v125[0], v125[1], v134, v153, v163[0], v163[1], v163[2], v163[3]);
							v168 = v130.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v152)) as u64)));
							v170 = ceq_r(v164, splat(4294967295u32 as u32));
							v171 = bic_r(v125, v170);
							(((v168 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v171, v164, splat(0u32 as u32)))[last(&v125)] as u32));
							if v126 {
								v178 = v152.wrapping_add(1u32);
								if v126 {
									if ((v178 < 33u32)) {
										v152 = v178;
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				'b21: {
					if v126 {
						v186 = 0u32;
						'l20: loop {
							'b30: {
								if ((v186 != 0u32)) {
									if ((v186 != 111u32)) {
										'b39: {
											v195 = (fp as u64).wrapping_add(22016);
											if ((v186 < 111u32)) {
												v210 = v186.wrapping_sub(1u32);
												v214 = v210;
												break 'b39;
											} else {
												v212 = v186.wrapping_sub(2u32);
												v214 = v212;
												break 'b39;
											}
										}
										v215 = (fp as u64).wrapping_add(22784);
										ibf680e1f47d83d6c(cx, fp.wrapping_add(24576), v125[0], v125[1], v133, v214);
										v217 = (fp as u64).wrapping_add(27136);
										core::ptr::copy((v217 as u64) as *const u8, (v215 as u64) as *mut u8, 24);
										core::ptr::copy((v215 as u64) as *const u8, (v195 as u64) as *mut u8, 24);
										v220 = id0793243686a7001(cx, fp.wrapping_add(24576), v125[0], v125[1], v195);
										v221 = if2ae9c7e53a82e53(cx, fp.wrapping_add(24576), v125[0], v125[1], v134, v195, v220[0], v220[1], v220[2], v220[3]);
										v199 = v221;
										break 'b30;
									} else {
										v199 = splat(4294967295u32 as u32);
										break 'b30;
									}
								} else {
									v199 = splat(4294967295u32 as u32);
									break 'b30;
								}
							}
							v203 = v130.wrapping_add(((608u32.wrapping_add(4u32.wrapping_mul(v186)) as u64)));
							v205 = ceq_r(v199, splat(4294967295u32 as u32));
							v206 = bic_r(v125, v205);
							(((v203 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v206, v199, splat(0u32 as u32)))[last(&v125)] as u32));
							if v126 {
								v223 = v186.wrapping_add(1u32);
								if v126 {
									if ((v223 < 156u32)) {
										v186 = v223;
										continue 'l20;
									} else {
										break 'b21;
									}
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						}
					} else {
						break 'b21;
					}
				}
				'b32: {
					if v126 {
						v231 = 0u32;
						'l31: loop {
							'b43: {
								v232 = (fp as u64).wrapping_add(21760);
								v233 = v133.wrapping_add(332u64);
								v234 = (((v233 as u64)) as *const u32).read_unaligned();
								v237 = v234.wrapping_sub(33u32).wrapping_sub(83u32).wrapping_add(v231);
								v238 = (fp as u64).wrapping_add(22528);
								ibf680e1f47d83d6c(cx, fp.wrapping_add(24576), v125[0], v125[1], v133, v237);
								v240 = (fp as u64).wrapping_add(27136);
								core::ptr::copy((v240 as u64) as *const u8, (v238 as u64) as *mut u8, 24);
								core::ptr::copy((v238 as u64) as *const u8, (v232 as u64) as *mut u8, 24);
								v243 = id0793243686a7001(cx, fp.wrapping_add(24576), v125[0], v125[1], v232);
								v244 = if2ae9c7e53a82e53(cx, fp.wrapping_add(24576), v125[0], v125[1], v134, v232, v243[0], v243[1], v243[2], v243[3]);
								v246 = 1232u32.wrapping_add(16u32.wrapping_mul(v231));
								v248 = v130.wrapping_add(((v246 as u64)));
								v250 = ceq_r(v244, splat(4294967295u32 as u32));
								v251 = bic_r(v125, v250);
								(((v248 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v251, v244, splat(0u32 as u32)))[last(&v125)] as u32));
								if v126 {
									v297 = 0u32;
									'l42: loop {
										v298 = v246.wrapping_add(4u32);
										v302 = v130.wrapping_add(((v298.wrapping_add(4u32.wrapping_mul(v297)) as u64)));
										v304 = (((v133.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v305 = (((v233 as u64)) as *const u32).read_unaligned();
										v307 = 336u32.wrapping_add(4u32.wrapping_mul(v304));
										v309 = v307.wrapping_add(4u32.wrapping_mul(v305));
										v315 = (((v133.wrapping_add(((v307.wrapping_add(4u32.wrapping_mul(v305.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v317 = v309.wrapping_add(v315).wrapping_add(3u32);
										v319 = (v317 & ((!3u32)));
										v326 = (((v133.wrapping_add(((v319.wrapping_add(4u32.wrapping_mul(3u32.wrapping_mul(v231).wrapping_add(v297))) as u64))) as u64)) as *const u32).read_unaligned();
										(((v302 as u64)) as *mut u32).write_unaligned(v326);
										if v126 {
											v331 = v297.wrapping_add(1u32);
											if v126 {
												if ((v331 < 3u32)) {
													v297 = v331;
													continue 'l42;
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										} else {
											break 'b43;
										}
									}
								} else {
									break 'b43;
								}
							}
							if v126 {
								v339 = v231.wrapping_add(1u32);
								if v126 {
									if ((v339 < 83u32)) {
										v231 = v339;
										continue 'l31;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
					} else {
						break 'b32;
					}
				}
				(((v130.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(576u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(588u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v130.wrapping_add(592u64) as u64)) as *mut u32).write_unaligned(0u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wave_retract_scan_items`'s chunk of every lane.
pub(super) unsafe fn ib9b0938fbc3a8dc8(cx: Cx) {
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
	ic4616c4c25da293a(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `consolidate_enckeys_items_n`, called.
pub(super) unsafe extern "C" fn ib9ce457ca5f55194(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v58: u32;
	let mut v56: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		ie04decce2bc13ff0(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, a1, a2, true);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(32768), v3[0], v3[1], v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		ieb1dad3b55a1a739(cx, fp.wrapping_add(32768), v3[0], v3[1], v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v58 = 0u32;
			break 'b3;
		} else {
			v56 = 2u32.wrapping_mul(v45).wrapping_mul(v47);
			v58 = v56;
			break 'b3;
		}
	}
	return v58;
}

/// `merge_passes_items_inner`, called.
pub(super) unsafe extern "C" fn ib9db534370b61c70(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
								v142 = i5e92bdd2512f9e08(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `docs_of_docs_of_inner`, called.
pub(super) unsafe extern "C" fn iba15eda7d994ba78(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v14: R<2>;
	let mut v59: u32;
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
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: u64;
	let mut v109: u32;
	let mut v110: bool;
	let mut v124: R<2>;
	let mut v121: u32;
	let mut v122: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v137: R<2>;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v141: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v138: R<2>;
	let mut v159: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v185: u64;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v408: u64;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v412: u64;
	let mut v413: u32;
	let mut v414: i64;
	let mut v418: i64;
	let mut v416: i64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: R<4>;
	let mut v204: u64;
	let mut v208: R<2>;
	let mut v420: u64;
	let mut v422: R<2>;
	let mut v425: u64;
	let mut v428: u64;
	let mut v226: u32;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v223: u32;
	let mut v227: R<4>;
	let mut v229: u64;
	let mut v230: R<4>;
	let mut v232: R<4>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: u64;
	let mut v239: u32;
	let mut v240: R<4>;
	let mut v303: u32;
	let mut v245: u32;
	let mut v253: u32;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v255: u64;
	let mut v256: R<4>;
	let mut v258: R<4>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: u64;
	let mut v265: u32;
	let mut v266: R<4>;
	let mut v307: R<4>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v271: u32;
	let mut v279: u32;
	let mut v314: u32;
	let mut v315: u32;
	let mut v281: u64;
	let mut v282: R<4>;
	let mut v284: R<4>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v324: R<4>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v327: R<4>;
	let mut v332: R<2>;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v341: R<2>;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v345: R<2>;
	let mut v350: R<2>;
	let mut v352: R<4>;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v359: R<2>;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v363: R<2>;
	let mut v368: R<2>;
	let mut v370: R<4>;
	let mut v371: R<4>;
	let mut v372: R<2>;
	let mut v377: R<2>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v386: R<2>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v390: R<2>;
	let mut v293: u32;
	let mut v395: R<4>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v400: u32;
	v14 = k;
	v59 = 0u32;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3 as u64)) as *const u32).read_unaligned();
	v72 = (fp as u64).wrapping_add(8704);
	v73 = (fp as u64).wrapping_add(14336);
	id61a63ee2e419770(cx, fp.wrapping_add(27648), v14[0], v14[1]);
	v75 = (fp as u64).wrapping_add(44544);
	core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	core::ptr::copy((v73 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	v78 = i21caf6f2fed31640(cx, fp.wrapping_add(27648), v14[0], v14[1], a29);
	if ((v78 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v82 = i7ae4700ab417ae6a(cx, fp.wrapping_add(27648), v14[0], v14[1], v78);
			v86 = a1.wrapping_add((((v78.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v89 = a2.wrapping_add(((v78.wrapping_mul(v70) as u64)));
			v95 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v96 = a4.wrapping_add(v95);
			v97 = a5.wrapping_add(v95);
			v98 = a29.wrapping_sub(v82);
			v100 = ceq_r(a30, splat(0u32 as u32));
			v101 = and_r(v14, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v104 = a27.wrapping_add(0u64);
					v109 = (((v96.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v110 = (v98 >= v109);
					if v110 {
						v124 = splat(if v110 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v121 = (((v97.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v122 = (v121 != 0u32);
							if v122 {
								v137 = splat(if v122 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v133 = (((v97.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v135 = bsl_r(v101, splat(if ((v133 != 0u32)) { u32::MAX } else { 0 }), splat(if v122 { u32::MAX } else { 0 }));
								v137 = v135;
								break 'b13;
							}
						}
						v138 = bsl_r(v101, v137, splat(if v110 { u32::MAX } else { 0 }));
						v124 = v138;
						break 'b8;
					}
				}
				v125 = v124;
				v126 = bic_r(v101, v125);
				v128 = (words2(bsl_r(v126, splat(0u32 as u32), splat(1u32 as u32)))[first(&v101) & 7] as u32);
				(((v104 as u64)) as *mut u32).write_unaligned(v128);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v115 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v116 = (v115 != 0u32);
		if v116 {
			return ;
		} else {
			'b16: {
				v141 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v89 as u64) as *const u8, (v141 as u64) as *mut u8, 24);
				v144 = (((v86.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v145 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v14[0], v14[1], v72, v144);
				v147 = (((v86.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v14[0], v14[1], v72, v147);
				v149 = (((v141 as u64)) as *const u64).read_unaligned();
				v150 = (v149 as u32);
				v152 = (((v145.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v154 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v152 < v154)) {
					v159 = v152;
					break 'b16;
				} else {
					v159 = v154;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v159)) {
					(v162, v163, v164, v165) = (0u32, 4294967295u32, 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v166 = add_r(splat(v162 as u32), a30);
							v167 = clt_r(v166, splat(v159 as u32));
							v168 = v167;
							v169 = and_r(v14, v168);
							v170 = any(&v169);
							if v170 {
								v185 = (((v145.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v191 = lda_u32(add64(splat64(v145 as u64), add64(splat64(v185 as u64), mul64(splat64(4u64 as u64), cat_w(v166, R([vdupq_n_u32(0); 2]))))), v169);
								v193 = bsl_r(v169, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v191.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v167);
								v196 = v193;
								break 'b25;
							} else {
								v196 = v167;
								break 'b25;
							}
						}
						'b33: {
							v197 = v196;
							v198 = and_r(v14, v197);
							v199 = any(&v198);
							if v199 {
								'b35: {
									v201 = (fp as u64).wrapping_add(21004);
									v202 = (((v201 as u64)) as *const u32).read_unaligned();
									v203 = fla((fp as u64).wrapping_add(24064), 12);
									v204 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v72 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v226 = 0u32;
										'l34: loop {
											v227 = fla((fp as u64).wrapping_add(34560), 32);
											v229 = ((v226 as u64)).wrapping_mul(8u64);
											v230 = add64(v227, splat64(v229 as u64));
											v232 = i7a48aae16f2fc846(cx, fp.wrapping_add(36352), v198[0], v198[1], v145, v166[0], v166[1], v202.wrapping_add(v226));
											stj_u64(v198, v232, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v229 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v245 = v226.wrapping_add(1u32);
												if v199 {
													if ((v245 < 4u32)) {
														v226 = v245;
														continue 'l34;
													} else {
														break 'b35;
													}
												} else {
													break 'b35;
												}
											} else {
												break 'b35;
											}
										}
									} else {
										break 'b35;
									}
								}
								'b46: {
									v235 = fla((fp as u64).wrapping_add(34560), 32);
									v236 = { let c0: R<4> = splat64(v204 as u64); let c1: R<2> = splat(v150 as u32); i6b339522a5f68cb4(cx, fp.wrapping_add(36352), v198[0], v198[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v235[0], v235[1], v235[2], v235[3], v203[0], v203[1], v203[2], v203[3]) };
									v237 = bsl_r(v198, v236, splat(if false { u32::MAX } else { 0 }));
									v238 = (fp as u64).wrapping_add(21008);
									v239 = (((v238 as u64)) as *const u32).read_unaligned();
									v240 = fla((fp as u64).wrapping_add(24576), 12);
									core::ptr::copy((v72 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v253 = 0u32;
										'l45: loop {
											v255 = ((v253 as u64)).wrapping_mul(8u64);
											v256 = add64(v235, splat64(v255 as u64));
											v258 = i7a48aae16f2fc846(cx, fp.wrapping_add(36352), v198[0], v198[1], v145, v166[0], v166[1], v239.wrapping_add(v253));
											stj_u64(v198, v258, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v255 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v271 = v253.wrapping_add(1u32);
												if v199 {
													if ((v271 < 4u32)) {
														v253 = v271;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v261 = { let c0: R<4> = splat64(v204 as u64); let c1: R<2> = splat(v150 as u32); i6b339522a5f68cb4(cx, fp.wrapping_add(36352), v198[0], v198[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v235[0], v235[1], v235[2], v235[3], v240[0], v240[1], v240[2], v240[3]) };
									v263 = bsl_r(v198, and_r(v261, v237), splat(if false { u32::MAX } else { 0 }));
									v264 = (fp as u64).wrapping_add(21012);
									v265 = (((v264 as u64)) as *const u32).read_unaligned();
									v266 = fla((fp as u64).wrapping_add(25088), 12);
									core::ptr::copy((v72 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v279 = 0u32;
										'l58: loop {
											v281 = ((v279 as u64)).wrapping_mul(8u64);
											v282 = add64(v235, splat64(v281 as u64));
											v284 = i7a48aae16f2fc846(cx, fp.wrapping_add(36352), v198[0], v198[1], v145, v166[0], v166[1], v265.wrapping_add(v279));
											stj_u64(v198, v284, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v281 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v293 = v279.wrapping_add(1u32);
												if v199 {
													if ((v293 < 4u32)) {
														v279 = v293;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v287 = { let c0: R<4> = splat64(v204 as u64); let c1: R<2> = splat(v150 as u32); i6b339522a5f68cb4(cx, fp.wrapping_add(36352), v198[0], v198[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v235[0], v235[1], v235[2], v235[3], v266[0], v266[1], v266[2], v266[3]) };
								v289 = bsl_r(v198, and_r(v287, v263), splat(if false { u32::MAX } else { 0 }));
								v208 = v289;
								break 'b33;
							} else {
								v208 = splat(if false { u32::MAX } else { 0 });
								break 'b33;
							}
						}
						'b42: {
							v209 = fla((fp as u64).wrapping_add(26112), 8);
							v210 = v208;
							v211 = bic_r(v14, v210);
							v212 = bsl_r(v211, splat(0u32 as u32), splat(1u32 as u32));
							v213 = fla((fp as u64).wrapping_add(26368), 8);
							i3d4fd505a370fe8b(cx, fp.wrapping_add(27648), v14[0], v14[1], v212[0], v212[1], a30[0], a30[1], a31, a27);
							v215 = fla((fp as u64).wrapping_add(30720), 8);
							cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(30720), &v14, 8);
							cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(26368), &v14, 8);
							v220 = and_r(v196, ceq_r(v208, R([vdupq_n_u32(0); 2])));
							v221 = bic_r(v14, v220);
							v223 = { let c0: R<2> = bsl_r(v221, splat(4294967295u32 as u32), v166); i1680ec648c3850be(cx, fp.wrapping_add(27648), v14[0], v14[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
							if ((v223 < v163)) {
								v303 = v223;
								break 'b42;
							} else {
								v303 = v163;
								break 'b42;
							}
						}
						'b55: {
							v304 = and_r(v14, v210);
							v305 = any(&v304);
							if v305 {
								v307 = fla((fp as u64).wrapping_add(25096), 12);
								v308 = ld_u32(((fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
								v309 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v308.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
								v312 = v309;
								break 'b55;
							} else {
								v312 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v314 = { let c0: R<2> = bsl_r(v211, splat(0u32 as u32), v312); ie37235c5b47f07a6(cx, fp.wrapping_add(27648), v14[0], v14[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
							v315 = v164.wrapping_add(v314);
							if v305 {
								v317 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v319 = mul_r(splat(8u32 as u32), add_r(v165, v317));
								v322 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(0u32 as u32))));
								v324 = add64(splat64(v148 as u64), cat_w(v322, R([vdupq_n_u32(0); 2])));
								v325 = (fp as u64).wrapping_add(21000);
								v326 = (((v325 as u64)) as *const u32).read_unaligned();
								v327 = i7a48aae16f2fc846(cx, fp.wrapping_add(27648), v304[0], v304[1], v145, v166[0], v166[1], v326);
								{ let i = words2(v322); stj_u64(v304, v327, |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v332 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(1u32 as u32))));
								v334 = add64(splat64(v148 as u64), cat_w(v332, R([vdupq_n_u32(0); 2])));
								v335 = fla((fp as u64).wrapping_add(24064), 12);
								v336 = ld_u32(((fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
								{ let i = words2(v332); stj_u64(v304, cat_w(v336, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v341 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(2u32 as u32))));
								v343 = add64(splat64(v148 as u64), cat_w(v341, R([vdupq_n_u32(0); 2])));
								v344 = fla((fp as u64).wrapping_add(24576), 12);
								v345 = ld_u32(((fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
								{ let i = words2(v341); stj_u64(v304, cat_w(v345, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v350 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(3u32 as u32))));
								v352 = add64(splat64(v148 as u64), cat_w(v350, R([vdupq_n_u32(0); 2])));
								v353 = fla((fp as u64).wrapping_add(25088), 12);
								v354 = ld_u32(((fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
								{ let i = words2(v350); stj_u64(v304, cat_w(v354, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v359 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(4u32 as u32))));
								v361 = add64(splat64(v148 as u64), cat_w(v359, R([vdupq_n_u32(0); 2])));
								v362 = fla((fp as u64).wrapping_add(24068), 12);
								v363 = ld_u32(((fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
								{ let i = words2(v359); stj_u64(v304, cat_w(v363, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v368 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(5u32 as u32))));
								v370 = add64(splat64(v148 as u64), cat_w(v368, R([vdupq_n_u32(0); 2])));
								v371 = fla((fp as u64).wrapping_add(24072), 12);
								v372 = ld_u32(((fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
								{ let i = words2(v368); stj_u64(v304, cat_w(v372, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v377 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(6u32 as u32))));
								v379 = add64(splat64(v148 as u64), cat_w(v377, R([vdupq_n_u32(0); 2])));
								v380 = fla((fp as u64).wrapping_add(24580), 12);
								v381 = ld_u32(((fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
								{ let i = words2(v377); stj_u64(v304, cat_w(v381, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v386 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(7u32 as u32))));
								v388 = add64(splat64(v148 as u64), cat_w(v386, R([vdupq_n_u32(0); 2])));
								v389 = fla((fp as u64).wrapping_add(24584), 12);
								v390 = ld_u32(((fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
								{ let i = words2(v386); stj_u64(v304, cat_w(v390, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v395 = fla((fp as u64).wrapping_add(26116), 8);
						v396 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v397 = add_r(v165, v396);
						v398 = any(&v14);
						if v398 {
							v400 = v162.wrapping_add(a31);
							if v398 {
								if ((v400 < v159)) {
									(v162, v163, v164, v165) = (v400, v303, v315, v397);
									continue 'l19;
								} else {
									(v172, v173, v174) = (v303, v397, v315);
									break 'b20;
								}
							} else {
								(v172, v173, v174) = (v303, v397, v315);
								break 'b20;
							}
						} else {
							(v172, v173, v174) = (v303, v397, v315);
							break 'b20;
						}
					}
				} else {
					(v172, v173, v174) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v177 = cne_r(a30, splat(0u32 as u32));
			v178 = and_r(v14, v177);
			v179 = bic_r(v14, v178);
			v180 = any(&v179);
			if v180 {
				'b30: {
					v408 = v148.wrapping_add(336u64);
					if ((v172 != 4294967295u32)) {
						v412 = (fp as u64).wrapping_add(21000);
						v413 = (((v412 as u64)) as *const u32).read_unaligned();
						v414 = i1f8f171825f4db07(cx, fp.wrapping_add(27648), v179[0], v179[1], v145, v172, v413);
						v418 = v414;
						break 'b30;
					} else {
						v416 = (9223372036854775808u64 as i64);
						v418 = v416;
						break 'b30;
					}
				}
				(((v408 as u64)) as *mut i64).write_unaligned(v418);
				v420 = v148.wrapping_add(320u64);
				v422 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v173));
				(((v420 as u64)) as *mut u64).write_unaligned((l64(cat_w(v422, R([vdupq_n_u32(0); 2])))[last(&v179)] as u64));
				v425 = v148.wrapping_add(328u64);
				(((v425 as u64)) as *mut u64).write_unaligned((l64(cat_w(v173, R([vdupq_n_u32(0); 2])))[last(&v179)] as u64));
				v428 = v148.wrapping_add(344u64);
				(((v428 as u64)) as *mut u64).write_unaligned(((v174 as u64)));
				(((v97.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words2(v422)[last(&v179)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `intern_scan_inner`, called.
pub(super) unsafe extern "C" fn iba1d7b38644bcd2d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v14: R<2>;
	let mut v58: bool;
	let mut v59: u32;
	let mut v69: u64;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v132: R<2>;
	let mut v129: u32;
	let mut v130: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v145: R<2>;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u64;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u64;
	let mut v168: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v190: u64;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v212: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v219: u32;
	let mut v221: u64;
	let mut v222: u32;
	let mut v226: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v233: u32;
	let mut v236: u32;
	let mut v240: u64;
	let mut v244: u64;
	let mut v246: R<2>;
	let mut v247: u32;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v146: R<2>;
	let mut v252: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v261: u64;
	let mut v263: u32;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v270: R<4>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v286: R<4>;
	let mut v288: R<4>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v653: u64;
	let mut v654: u32;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v317: R<4>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v337: R<4>;
	let mut v338: R<2>;
	let mut v342: R<2>;
	let mut v343: u32;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v356: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v347: R<2>;
	let mut v364: u32;
	let mut v367: u64;
	let mut v368: u32;
	let mut v369: bool;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v376: u32;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v404: R<4>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v409: R<2>;
	let mut v410: R<4>;
	let mut v411: R<2>;
	let mut v412: R<4>;
	let mut v414: R<4>;
	let mut v417: R<4>;
	let mut v418: R<4>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v428: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v435: u32;
	let mut v437: u64;
	let mut v438: u32;
	let mut v442: u32;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v386: u32;
	let mut v387: R<4>;
	let mut v389: R<4>;
	let mut v391: R<4>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v465: u32;
	let mut v466: u32;
	let mut v469: i64;
	let mut v470: u64;
	let mut v473: i32;
	let mut v478: u32;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<4>;
	let mut v482: R<4>;
	let mut v483: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v505: bool;
	let mut v491: R<2>;
	let mut v493: u32;
	let mut v494: R<4>;
	let mut v496: u32;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v401: u32;
	let mut v558: R<4>;
	let mut v559: R<4>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v507: R<2>;
	let mut v597: R<2>;
	let mut v598: u32;
	let mut v572: R<2>;
	let mut v573: u32;
	let mut v574: R<2>;
	let mut v509: u32;
	let mut v510: u32;
	let mut v511: u32;
	let mut v513: i64;
	let mut v514: u64;
	let mut v517: i32;
	let mut v521: u32;
	let mut v522: R<2>;
	let mut v525: R<2>;
	let mut v527: R<4>;
	let mut v528: R<2>;
	let mut v534: u32;
	let mut v535: u32;
	let mut v537: i64;
	let mut v538: u64;
	let mut v541: i32;
	let mut v545: u32;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v553: u32;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v575: bool;
	let mut v609: R<4>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: bool;
	let mut v619: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: bool;
	let mut v622: R<4>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: u32;
	let mut v628: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v638: R<2>;
	let mut v584: R<2>;
	let mut v586: R<4>;
	let mut v587: R<2>;
	let mut v588: u32;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v642: R<2>;
	let mut v646: R<2>;
	let mut v649: R<4>;
	let mut v650: R<2>;
	let mut v594: u32;
	v14 = k;
	v58 = false;
	v59 = 0u32;
	v69 = 0u64;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(8704);
	v81 = (fp as u64).wrapping_add(14336);
	id61a63ee2e419770(cx, fp.wrapping_add(47104), v14[0], v14[1]);
	v83 = (fp as u64).wrapping_add(64000);
	core::ptr::copy((v83 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	core::ptr::copy((v81 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = i21caf6f2fed31640(cx, fp.wrapping_add(47104), v14[0], v14[1], a29);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i7ae4700ab417ae6a(cx, fp.wrapping_add(47104), v14[0], v14[1], v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v106 = a29.wrapping_sub(v90);
			v108 = ceq_r(a30, splat(0u32 as u32));
			v109 = and_r(v14, v108);
			v110 = any(&v109);
			if v110 {
				'b8: {
					v112 = a27.wrapping_add(0u64);
					v117 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v118 = (v106 >= v117);
					if v118 {
						v132 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v129 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v130 = (v129 != 0u32);
							if v130 {
								v145 = splat(if v130 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v141 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v143 = bsl_r(v109, splat(if ((v141 != 0u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
								v145 = v143;
								break 'b13;
							}
						}
						v146 = bsl_r(v109, v145, splat(if v118 { u32::MAX } else { 0 }));
						v132 = v146;
						break 'b8;
					}
				}
				v133 = v132;
				v134 = bic_r(v109, v133);
				v136 = (words2(bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)))[first(&v109) & 7] as u32);
				(((v112 as u64)) as *mut u32).write_unaligned(v136);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v123 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v124 = (v123 != 0u32);
		if v124 {
			return ;
		} else {
			v149 = fla((fp as u64).wrapping_add(20992), 184);
			v150 = fla((fp as u64).wrapping_add(26880), 184);
			i70fcb022d293cb09(cx, fp.wrapping_add(47104), v14[0], v14[1], v80, v94, v97);
			v152 = fla((fp as u64).wrapping_add(60416), 184);
			cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(60416), &v14, 184);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(26880), &v14, 184);
			v155 = (fp as u64).wrapping_add(32768);
			v157 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v158 = ifb64803d849ff25c(cx, fp.wrapping_add(47104), v14[0], v14[1], v80, v157);
			v159 = (fp as u64).wrapping_add(47360);
			core::ptr::write_bytes((v159 as u64) as *mut u8, 0, 16);
			(((v159 as u64)) as *mut u64).write_unaligned(v158);
			v162 = (fp as u64).wrapping_add(47368);
			v164 = (((v158.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v162 as u64)) as *mut u32).write_unaligned(v164);
			v166 = (fp as u64).wrapping_add(48128);
			core::ptr::copy((v159 as u64) as *const u8, (v166 as u64) as *mut u8, 16);
			v168 = (fp as u64).wrapping_add(33280);
			core::ptr::copy((v166 as u64) as *const u8, (v168 as u64) as *mut u8, 16);
			core::ptr::copy((v168 as u64) as *const u8, (v155 as u64) as *mut u8, 16);
			v172 = (((v168.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v175 = ifb64803d849ff25c(cx, fp.wrapping_add(47104), v14[0], v14[1], v80, v174);
			v177 = (((v94.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v178 = ifb64803d849ff25c(cx, fp.wrapping_add(47104), v14[0], v14[1], v80, v177);
			v179 = fla((fp as u64).wrapping_add(21016), 184);
			v180 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 184);
			v182 = lda_u32_o(add64(v180, splat64(332u64 as u64)), v14);
			v185 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 184);
			v186 = fla((fp as u64).wrapping_add(34816), 24);
			v187 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 184);
			v188 = sub_r(v182, splat(1u32 as u32));
			v189 = fla((fp as u64).wrapping_add(35584), 24);
			v190 = (((fp as u64).wrapping_add(21016).wrapping_add(first(&v14) as u64 * 184)) as *const u64).read_unaligned();
			i4ea2f77887995d0e(cx, fp.wrapping_add(47104), v14[0], v14[1], v190, v188[0], v188[1]);
			v192 = fla((fp as u64).wrapping_add(49664), 24);
			cpyb((fp as u64).wrapping_add(35584), (fp as u64).wrapping_add(49664), &v14, 24);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(35584), &v14, 24);
			v195 = i6d320bfa0ee71d11(cx, fp.wrapping_add(47104), v14[0], v14[1], v186[0], v186[1], v186[2], v186[3]);
			v196 = { let c0: R<4> = splat64(v155 as u64); i46be1f8dbb2a9f17(cx, fp.wrapping_add(47104), v14[0], v14[1], c0[0], c0[1], c0[2], c0[3], v186[0], v186[1], v186[2], v186[3], v195[0], v195[1], v195[2], v195[3]) };
			v198 = ceq_r(v196, splat(4294967295u32 as u32));
			v199 = bic_r(v14, v198);
			v200 = bsl_r(v199, splat(0u32 as u32), v182);
			v201 = add_r(v200, splat(2u32 as u32));
			v203 = add_r(v201, mul_r(splat(2u32 as u32), v185));
			v204 = (fp as u64).wrapping_add(47104);
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v206 = (((v204 as u64)) as *const u64).read_unaligned();
			v207 = (fp as u64).wrapping_add(47112);
			v208 = (((v207 as u64)) as *const u32).read_unaligned();
			v212 = (((v206.wrapping_add(((v208.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v214 = (((v204 as u64)) as *const u64).read_unaligned();
			v215 = (((v207 as u64)) as *const u32).read_unaligned();
			v219 = (((v214.wrapping_add(((v215.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v221 = (((v204 as u64)) as *const u64).read_unaligned();
			v222 = (((v207 as u64)) as *const u32).read_unaligned();
			v226 = (((v221.wrapping_add(((v222.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v228 = (((v204 as u64)) as *const u64).read_unaligned();
			v229 = (((v207 as u64)) as *const u32).read_unaligned();
			v233 = (((v228.wrapping_add(((v229.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
			v236 = v233.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
			v240 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v244 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v246, v247, v248, v249, v250, v251) = (v14, 0u32, splat(if v58 { u32::MAX } else { 0 }), splat(if v58 { u32::MAX } else { 0 }), splat(v59 as u32), splat(v59 as u32));
			'l14: loop {
				'b19: {
					v252 = any(&v246);
					if v252 {
						v256 = clt_r(splat(v247 as u32), v203);
						v257 = and_r(v246, v256);
						v258 = any(&v257);
						if v258 {
							'b24: {
								v261 = i16f1c95bec40c802(cx, fp.wrapping_add(47104), v257[0], v257[1], v149[0], v149[1], v149[2], v149[3], v175, v200[0], v200[1], v203[0], v203[1], v247, v244, a30[0], a30[1], a31, a27);
								v263 = (v261.wrapping_shr(32u64 as u32) as u32);
								v266 = clt_r(a30, splat(((v261 as u32)) as u32));
								v267 = and_r(v257, v266);
								v268 = bic_r(v257, v266);
								v270 = mul64(cat_w(a30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v272 = ld_u32(base_on(&v267, 0u64.wrapping_add((v244 as u64))), ix_on(v267, a30), 4);
								v273 = bsl_r(v268, splat(4294967295u32 as u32), v272);
								v274 = bsl_r(v257, splat(if false { u32::MAX } else { 0 }), v248);
								v275 = bsl_r(v257, splat(if false { u32::MAX } else { 0 }), v249);
								v276 = bsl_r(v257, splat(4294967295u32 as u32), v250);
								v278 = cne_r(v273, splat(4294967295u32 as u32));
								v279 = and_r(v257, v278);
								v280 = any(&v279);
								if v280 {
									v283 = fla((fp as u64).wrapping_add(39168), 32);
									v284 = fla((fp as u64).wrapping_add(40192), 32);
									idc996cd23769377e(cx, fp.wrapping_add(47104), v279[0], v279[1], v149[0], v149[1], v149[2], v149[3], v175, v178, v200[0], v200[1], v273[0], v273[1]);
									v286 = fla((fp as u64).wrapping_add(54784), 32);
									cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(54784), &v279, 32);
									v288 = add64(v283, splat64(0u64 as u64));
									cpy(at((fp as u64).wrapping_add(39168).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(40192).wrapping_add(0u64), iota(0), 32), &v279, 24);
									v292 = cne_r(ld_u8(((fp as u64).wrapping_add(40192).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v294 = cne_r(ld_u8(((fp as u64).wrapping_add(40192).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v296 = ld_u32(((fp as u64).wrapping_add(40192).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v297 = bsl_r(v279, v292, v274);
									v298 = bsl_r(v279, v294, v275);
									v299 = bsl_r(v279, v296, v276);
									(v302, v303, v304) = (v297, v298, v299);
									break 'b24;
								} else {
									(v302, v303, v304) = (v274, v275, v276);
									break 'b24;
								}
							}
							'b27: {
								v305 = v302;
								v306 = and_r(v257, v305);
								v307 = bic_r(v257, v305);
								v308 = any(&v306);
								if v308 {
									v310 = fla((fp as u64).wrapping_add(39168), 32);
									v311 = i6d320bfa0ee71d11(cx, fp.wrapping_add(47104), v306[0], v306[1], v310[0], v310[1], v310[2], v310[3]);
									v314 = v311;
									break 'b27;
								} else {
									v314 = splat64(v69 as u64);
									break 'b27;
								}
							}
							'b30: {
								v315 = bsl_w(v307, splat64(0u64 as u64), v314);
								if v308 {
									v317 = fla((fp as u64).wrapping_add(39168), 32);
									v318 = { let c0: R<4> = splat64(v155 as u64); i46be1f8dbb2a9f17(cx, fp.wrapping_add(47104), v306[0], v306[1], c0[0], c0[1], c0[2], c0[3], v317[0], v317[1], v317[2], v317[3], v315[0], v315[1], v315[2], v315[3]) };
									v321 = v318;
									break 'b30;
								} else {
									v321 = splat(v59 as u32);
									break 'b30;
								}
							}
							v322 = bsl_r(v307, splat(4294967295u32 as u32), v321);
							v323 = and_r(v302, v303);
							v324 = ceq_r(v322, splat(4294967295u32 as u32));
							v325 = and_r(v323, v324);
							v326 = mul_r(splat(2u32 as u32), a30);
							v329 = add64(splat64(a28 as u64), mul64(cat_w(v326, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v330 = v325;
							v331 = bic_r(v257, v330);
							{ let i = words2(v326); stj_u32(v257, bsl_r(v331, splat(4294967295u32 as u32), v273), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v334 = add_r(v326, splat(1u32 as u32));
							v337 = add64(splat64(a28 as u64), mul64(cat_w(v334, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v338 = lo::<2, 4>(v315);
							{ let i = words2(v334); stj_u32(v257, v338, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v342, v343, v344) = (v257, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v345 = any(&v342);
									if v345 {
										v356 = and_r(v325, clt_r(splat(v343 as u32), a30));
										v359 = and_r(v356, ceq_r(v344, splat(4294967295u32 as u32)));
										v360 = and_r(v342, v359);
										v361 = any(&v360);
										if v361 {
											'b41: {
												v364 = 2u32.wrapping_mul(v343);
												v367 = a28.wrapping_add((((v364 as u64)).wrapping_mul(4u64)));
												v368 = (((v367 as u64)) as *const u32).read_unaligned();
												v369 = (v368 != 4294967295u32);
												if v369 {
													v376 = (((a28.wrapping_add((((v364.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v378 = bsl_r(v360, ceq_r(splat(v376 as u32), v338), splat(if v369 { u32::MAX } else { 0 }));
													v381 = v378;
													break 'b41;
												} else {
													v381 = splat(if v369 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v382 = v381;
												v383 = and_r(v360, v382);
												v384 = any(&v383);
												if v384 {
													v386 = (((v367 as u64)) as *const u32).read_unaligned();
													v387 = fla((fp as u64).wrapping_add(42496), 32);
													{ let c0: R<2> = splat(v386 as u32); idc996cd23769377e(cx, fp.wrapping_add(47104), v383[0], v383[1], v149[0], v149[1], v149[2], v149[3], v175, v178, v200[0], v200[1], c0[0], c0[1]) };
													v389 = fla((fp as u64).wrapping_add(54784), 32);
													cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(54784), &v383, 32);
													v391 = fla((fp as u64).wrapping_add(39168), 32);
													v392 = if38538c8b57b2645(cx, fp.wrapping_add(47104), v383[0], v383[1], v387[0], v387[1], v387[2], v387[3], v391[0], v391[1], v391[2], v391[3]);
													v393 = bsl_r(v383, v392, v381);
													v396 = v393;
													break 'b47;
												} else {
													v396 = v381;
													break 'b47;
												}
											}
											v397 = v396;
											v398 = and_r(v360, v397);
											v399 = bsl_r(v398, splat(v343 as u32), v344);
											if v361 {
												v401 = v343.wrapping_add(1u32);
												(v342, v343, v344) = (v360, v401, v399);
												continue 'l31;
											} else {
												v347 = v399;
												break 'b36;
											}
										} else {
											v347 = v344;
											break 'b36;
										}
									} else {
										v347 = v344;
										break 'b36;
									}
								}
								'b42: {
									v349 = and_r(v325, ceq_r(v347, splat(4294967295u32 as u32)));
									v350 = v349;
									v351 = and_r(v257, v350);
									v352 = bic_r(v257, v350);
									v353 = any(&v351);
									if v353 {
										v404 = fla((fp as u64).wrapping_add(39168), 32);
										v405 = i8398c26a4cb0a88e(cx, fp.wrapping_add(47104), v351[0], v351[1], v404[0], v404[1], v404[2], v404[3]);
										v408 = v405;
										break 'b42;
									} else {
										v408 = splat(v59 as u32);
										break 'b42;
									}
								}
								'b49: {
									v409 = bsl_r(v352, splat(0u32 as u32), v408);
									v410 = fla((fp as u64).wrapping_add(42752), 8);
									v411 = bsl_r(v352, splat(0u32 as u32), splat(1u32 as u32));
									v412 = fla((fp as u64).wrapping_add(43008), 8);
									i3d4fd505a370fe8b(cx, fp.wrapping_add(47104), v257[0], v257[1], v411[0], v411[1], a30[0], a30[1], a31, a27);
									v414 = fla((fp as u64).wrapping_add(50176), 8);
									cpyb((fp as u64).wrapping_add(43008), (fp as u64).wrapping_add(50176), &v257, 8);
									cpyb((fp as u64).wrapping_add(42752), (fp as u64).wrapping_add(43008), &v257, 8);
									v417 = fla((fp as u64).wrapping_add(43264), 8);
									v418 = fla((fp as u64).wrapping_add(43520), 8);
									i3d4fd505a370fe8b(cx, fp.wrapping_add(47104), v257[0], v257[1], v409[0], v409[1], a30[0], a30[1], a31, a27);
									cpyb((fp as u64).wrapping_add(43520), (fp as u64).wrapping_add(50176), &v257, 8);
									cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(43520), &v257, 8);
									core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
									v423 = (((v204 as u64)) as *const u64).read_unaligned();
									v424 = (((v207 as u64)) as *const u32).read_unaligned();
									v428 = (((v423.wrapping_add(((v424.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
									v430 = (((v204 as u64)) as *const u64).read_unaligned();
									v431 = (((v207 as u64)) as *const u32).read_unaligned();
									v435 = (((v430.wrapping_add(((v431.wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
									v437 = (((v204 as u64)) as *const u64).read_unaligned();
									v438 = (((v207 as u64)) as *const u32).read_unaligned();
									v442 = (((v437.wrapping_add(((v438.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v443 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v446 = and_r(v349, clt_r(add_r(splat(v428 as u32), v443), splat(v219 as u32)));
									v447 = v446;
									v448 = and_r(v257, v447);
									v449 = ld_u32(((fp as u64).wrapping_add(43264)) as *const u8, iota(0), 8);
									v453 = and_r(v446, cle_r(add_r(add_r(splat(v435 as u32), v449), v409), splat(v226 as u32)));
									v454 = v453;
									v455 = and_r(v257, v454);
									v456 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v460 = and_r(v453, clt_r(add_r(splat(v442 as u32), v456), splat(v236 as u32)));
									v461 = and_r(v257, v460);
									v462 = any(&v461);
									if v462 {
										core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
										v465 = (((v207 as u64)) as *const u32).read_unaligned();
										v466 = v465.wrapping_add(88u32);
										v469 = (((v466 & ((!0u32)))) as i64);
										v470 = (((v204 as u64)) as *const u64).read_unaligned();
										v473 = (((v470.wrapping_add(((v466 as u64))) as u64)) as *const i32).read_unaligned();
										v478 = ((v469.wrapping_add((((v473 as i64)).wrapping_mul((1i64 as i64)))) as u32)).wrapping_add(v435);
										v479 = ld_u32(((fp as u64).wrapping_add(43264)) as *const u8, iota(0), 8);
										v480 = add_r(splat(v478 as u32), v479);
										v481 = fla((fp as u64).wrapping_add(45312), 4);
										v482 = fla((fp as u64).wrapping_add(39176), 32);
										v483 = ld_u32(((fp as u64).wrapping_add(39176)) as *const u8, iota(0), 32);
										{ let p = ((fp as u64).wrapping_add(45312)) as *mut u32; let v: R<2> = v483; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v461.0[r], v.0[r], o)); } }
										(v502, v503, v504) = (v461, v251, v480);
										'l48: loop {
											'b58: {
												v505 = any(&v502);
												if v505 {
													v558 = fla((fp as u64).wrapping_add(39168), 32);
													v559 = fla((fp as u64).wrapping_add(45568), 4);
													v560 = ifa9149770a3b11e0(cx, fp.wrapping_add(47104), v502[0], v502[1], v558[0], v558[1], v558[2], v558[3], v481[0], v481[1], v481[2], v481[3], v559[0], v559[1], v559[2], v559[3]);
													v561 = bsl_r(v502, v560, v503);
													v562 = cne_r(v560, splat(0u32 as u32));
													v565 = and_r(v562, cne_r(v561, splat(4294967295u32 as u32)));
													v566 = and_r(v502, v565);
													v567 = any(&v566);
													if v567 {
														(v572, v573, v574) = (v566, 0u32, v504);
														'l60: loop {
															v575 = any(&v572);
															if v575 {
																v578 = clt_r(splat(v573 as u32), v561);
																v579 = and_r(v572, v578);
																v580 = any(&v579);
																if v580 {
																	v584 = bsl_r(v579, add_r(v574, splat(1u32 as u32)), v574);
																	v586 = add64(splat64(v172 as u64), cat_w(v574, R([vdupq_n_u32(0); 2])));
																	v587 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(45568)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v588 = 8u32.wrapping_mul(v573);
																	{ let i = words2(v574); stj_u8(v579, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v587.0[r], vdupq_n_s32(-(((v588 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(0xff)), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v580 {
																		v594 = v573.wrapping_add(1u32);
																		(v572, v573, v574) = (v579, v594, v584);
																		continue 'l60;
																	} else {
																		(v502, v503, v504) = (v566, v561, v584);
																		continue 'l48;
																	}
																} else {
																	(v502, v503, v504) = (v566, v561, v574);
																	continue 'l48;
																}
															} else {
																(v502, v503, v504) = (v566, v561, v574);
																continue 'l48;
															}
														}
													} else {
														v507 = v561;
														break 'b58;
													}
												} else {
													v507 = v503;
													break 'b58;
												}
											}
											core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
											v509 = (((v207 as u64)) as *const u32).read_unaligned();
											v510 = v509.wrapping_add(64u32);
											v511 = (!7u32);
											v513 = (((v510 & v511)) as i64);
											v514 = (((v204 as u64)) as *const u64).read_unaligned();
											v517 = (((v514.wrapping_add(((v510 as u64))) as u64)) as *const i32).read_unaligned();
											v521 = (v513.wrapping_add((((v517 as i64)).wrapping_mul((8i64 as i64)))) as u32);
											v522 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											v525 = add_r(splat(v521 as u32), mul_r(splat(8u32 as u32), add_r(splat(v428 as u32), v522)));
											v527 = add64(splat64(v172 as u64), cat_w(v525, R([vdupq_n_u32(0); 2])));
											v528 = ld_u32(((fp as u64).wrapping_add(43264)) as *const u8, iota(0), 8);
											{ let i = words2(v525); stj_u64(v461, cat_w(add_r(add_r(splat(v435 as u32), v528), v409), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
											v534 = (((v207 as u64)) as *const u32).read_unaligned();
											v535 = v534.wrapping_add(72u32);
											v537 = (((v535 & v511)) as i64);
											v538 = (((v204 as u64)) as *const u64).read_unaligned();
											v541 = (((v538.wrapping_add(((v535 as u64))) as u64)) as *const i32).read_unaligned();
											v545 = (v537.wrapping_add((((v541 as i64)).wrapping_mul((8i64 as i64)))) as u32);
											v546 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											v549 = add_r(splat(v545 as u32), mul_r(splat(8u32 as u32), add_r(splat(v428 as u32), v546)));
											{ let i = words2(v549); stj_u64(v461, v315, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v553 = v212.wrapping_add(v428);
											v554 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											v556 = bsl_r(v461, add_r(splat(v553 as u32), v554), splat(4294967295u32 as u32));
											(v487, v488) = (v556, v507);
											break 'b49;
										}
									} else {
										(v487, v488) = (splat(4294967295u32 as u32), v251);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words2(a30); stj_u32(v257, v487, |j| ((0u64.wrapping_add((v240 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v491 = bic_r(v257, v460);
									v493 = { let c0: R<2> = bsl_r(v491, splat(0u32 as u32), splat(1u32 as u32)); ie37235c5b47f07a6(cx, fp.wrapping_add(47104), v257[0], v257[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
									v494 = fla((fp as u64).wrapping_add(45312), 4);
									v496 = { let c0: R<2> = bsl_r(v491, splat(0u32 as u32), v409); ie37235c5b47f07a6(cx, fp.wrapping_add(47104), v257[0], v257[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
									{ let p = ((fp as u64).wrapping_add(45312)) as *mut u32; let v: R<2> = splat(v496 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v257.0[r], v.0[r], o)); } }
									v499 = and_r(v257, v108);
									v500 = any(&v499);
									if v500 {
										v597 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(45312)) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v598 = (((fp as u64).wrapping_add(45312).wrapping_add(first(&v499) as u64 * 4)) as *const u32).read_unaligned();
										i0ef2725ff56449ab(cx, fp.wrapping_add(47104), v499[0], v499[1], v155, v212, v428, v493, v442, v435, v598);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v605 = and_r(v302, cne_r(v304, splat(4294967295u32 as u32)));
									v606 = and_r(v257, v605);
									v607 = any(&v606);
									if v607 {
										'b70: {
											v609 = fla((fp as u64).wrapping_add(45568), 4);
											{ let p = ((fp as u64).wrapping_add(45568)) as *mut u32; let v: R<2> = v322; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v606.0[r], v.0[r], o)); } }
											v613 = and_r(ceq_r(v303, R([vdupq_n_u32(0); 2])), v324);
											v614 = and_r(v606, v613);
											v615 = bic_r(v606, v613);
											v616 = any(&v614);
											if v616 {
												v622 = fla((fp as u64).wrapping_add(39168), 32);
												v623 = { let c0: R<4> = splat64(v155 as u64); i46be1f8dbb2a9f17(cx, fp.wrapping_add(47104), v614[0], v614[1], c0[0], c0[1], c0[2], c0[3], v622[0], v622[1], v622[2], v622[3], v315[0], v315[1], v315[2], v315[3]) };
												v624 = cne_r(v623, splat(4294967295u32 as u32));
												v625 = v624;
												v626 = and_r(v614, v625);
												v627 = v212.wrapping_add(v428);
												v628 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
												v632 = and_r(v624, clt_r(v623, add_r(splat(v627 as u32), v628)));
												v633 = bic_r(v614, v632);
												{ let p = ((fp as u64).wrapping_add(45568)) as *mut u32; let v: R<2> = bsl_r(v633, splat(0u32 as u32), v623); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v614.0[r], v.0[r], o)); } }
												v638 = v623;
												break 'b70;
											} else {
												v638 = v488;
												break 'b70;
											}
										}
										v639 = and_r(v615, v350);
										v640 = bic_r(v615, v350);
										{ let p = ((fp as u64).wrapping_add(45568)) as *mut u32; let v: R<2> = v487; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v639.0[r], v.0[r], o)); } }
										v642 = and_r(v640, v330);
										v646 = ld_u32(base_on(&v642, 0u64.wrapping_add((v240 as u64))), ix_on(v642, v347), 4);
										{ let p = ((fp as u64).wrapping_add(45568)) as *mut u32; let v: R<2> = v646; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v642.0[r], v.0[r], o)); } }
										v649 = add64(splat64(v175 as u64), cat_w(v304, R([vdupq_n_u32(0); 2])));
										v650 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(45568)) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let i = words2(v304); stj_u32(v606, v650, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v619 = v638;
										break 'b67;
									} else {
										v619 = v488;
										break 'b67;
									}
								}
								(v246, v247, v248, v249, v250, v251) = (v257, v263, v302, v303, v304, v619);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v110 {
					v653 = v105.wrapping_add(380u64);
					v654 = (((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v109) as u64 * 184)) as *const u32).read_unaligned();
					(((v653 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v654)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `rg_of`, called.
pub(super) unsafe extern "C" fn iba502414155bfe6b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3: u64, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v73: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v28: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v59: u32;
	'b4: {
		v1 = k;
		v62 = fla((fp as u64).wrapping_add(0), 4);
		v63 = (fp as u64).wrapping_add(0);
		v64 = a2.wrapping_sub(v63);
		v65 = add64(v62, splat64(v64 as u64));
		v66 = fla((fp as u64).wrapping_add(0), 4);
		v67 = (fp as u64).wrapping_add(0);
		v69 = add64(v66, splat64(a3.wrapping_sub(v67) as u64));
		v70 = fla((fp as u64).wrapping_add(0), 4);
		v71 = (fp as u64).wrapping_add(0);
		v73 = add64(v70, splat64(a4.wrapping_sub(v71) as u64));
		v17 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v19 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v17, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			(v30, v31, v32) = (v23, 0u32, a1);
			'l3: loop {
				'b9: {
					v33 = any(&v30);
					if v33 {
						v41 = clt_r(splat(v31 as u32), v19);
						v42 = and_r(v30, v41);
						v43 = any(&v42);
						if v43 {
							v49 = lda_u32(add64(a0, cat_w(add_r(v32, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v42);
							v54 = bsl_r(v42, add_r(v32, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v49)))), v32);
							v55 = bic_r(v42, v22);
							v56 = any(&v55);
							if v56 {
								v59 = v31.wrapping_add(1u32);
								(v30, v31, v32) = (v55, v59, v54);
								continue 'l3;
							} else {
								v35 = v54;
								break 'b9;
							}
						} else {
							v35 = v32;
							break 'b9;
						}
					} else {
						v35 = v32;
						break 'b9;
					}
				}
				{ let v = v35; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v64 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v23, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v64 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v37 = i227d82f113c72e9c(cx, fp.wrapping_add(2560), v23[0], v23[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v35[0], v35[1], a3, a4);
				v38 = bsl_r(v23, v37, splat(if false { u32::MAX } else { 0 }));
				v28 = v38;
				break 'b4;
			}
		} else {
			v28 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v28;
}

/// `st_grouped`, called.
pub(super) unsafe extern "C" fn iba7d5b6a6325eb48(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v26: bool;
	'b5: {
		v0 = k;
		v12 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v14 = ((v12 & 234881024u32)).wrapping_shr(25u32 as u32);
		v17 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 == 6u32);
		if v18 {
			v20 = (v14 == 1u32);
			if v20 {
				v23 = v20;
				break 'b5;
			} else {
				v26 = (v14 == 2u32);
				v23 = v26;
				break 'b5;
			}
		} else {
			v23 = v18;
			break 'b5;
		}
	}
	return v23;
}

