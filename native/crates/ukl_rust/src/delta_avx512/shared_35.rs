//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `phase_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i728ff21911f80d44(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: R<2>, a4: u32, a5: u64) {
	let mut v13: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v53: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v104: u64;
	let mut v317: u64;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v55: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v315: u64;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v119: u32;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v183: R<2>;
	let mut v187: u64;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: u32;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v241: u32;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v260: u64;
	let mut v263: u64;
	let mut v266: u64;
	let mut v271: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v282: u32;
	let mut v290: u32;
	let mut v291: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<1>;
	let mut v304: u64;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v310: R<1>;
	let mut v312: R<1>;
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
					{ let v = bsl_r(v114, splat(65540u32 as u32), splat(8u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v317 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v98, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v317 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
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
		v78 = (words1(v42)[first(&v13) & 15] as u32);
		v79 = (words1(v77)[first(&v13) & 15] as u32);
		v80 = (words1(v48)[first(&v13) & 15] as u32);
		v81 = ie85ffdc796789c9f(cx, fp.wrapping_add(26112), v13, a2, a5, 1u32, v315, v78, v79, v80);
		v82 = (words1(v45)[first(&v13) & 15] as u32);
		v83 = i4543143cee04a7a3(cx, fp.wrapping_add(26112), v13, a2, a5, 1u32, v55, 6u32, 0u32, v82);
		v84 = (words1(v49)[first(&v13) & 15] as u32);
		v85 = i4543143cee04a7a3(cx, fp.wrapping_add(26112), v13, a2, a5, 1u32, v68, 2u32, 0u32, v84);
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
						v132 = (l64(a0)[first(&v126) & 15] as u64);
						v134 = eq64(a0, splat64(v132 as u64));
						v135 = bic_r(v126, v134);
						v136 = any(&v135);
						if v136 {
							i1d472cdadba40591(cx, fp.wrapping_add(26112), v126, a0, v130);
							v147 = fla((fp as u64).wrapping_add(34816), 80);
							cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(34816), &v126, 80);
							break 'b16;
						} else {
							i2396c7b44d56350e(cx, fp.wrapping_add(26112), v126, v132, v130);
							v151 = fla((fp as u64).wrapping_add(34816), 80);
							cpyb((fp as u64).wrapping_add(20480), (fp as u64).wrapping_add(34816), &v126, 80);
							break 'b16;
						}
					}
					v155 = ld_u32(((fp as u64).wrapping_add(20480).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v156 = lda_u32(v122, v126);
					v157 = lda_u32(v122, v126);
					v158 = i89459692454c6d47(cx, fp.wrapping_add(26112), v126, a0, v157);
					v160 = lda_u64_o(add64(v158, splat64(336u64 as u64)), v126);
					v161 = lo::<1, 2>(v160);
					v162 = add_r(v81, splat(8u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v162, 1, v126, v155);
					v166 = add_r(v81, splat(208u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v166, 1, v126, v156);
					v170 = add_r(v81, splat(144u32 as u32));
					v172 = add64(splat64(a2 as u64), cat_w(v170, R([vdupq_n_u32(0); 1])));
					stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v170, 1, v126, cat_w(v161, R([vdupq_n_u32(0); 1])));
					v175 = add_r(v81, splat(4u32 as u32));
					v177 = add64(splat64(a2 as u64), cat_w(v175, R([vdupq_n_u32(0); 1])));
					v178 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v126, v175), 1);
					{ let i = words1(v175); stj_u32(v126, orr_r(v178, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b19: {
				v139 = fla((fp as u64).wrapping_add(17920), 216);
				v140 = (l64(a0)[first(&v93) & 15] as u64);
				v142 = eq64(a0, splat64(v140 as u64));
				v143 = bic_r(v93, v142);
				v144 = any(&v143);
				if v144 {
					i9d38344f4e17ca70(cx, fp.wrapping_add(26112), v93, a0);
					v183 = fla((fp as u64).wrapping_add(41984), 216);
					cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(41984), &v93, 216);
					break 'b19;
				} else {
					i1de3f5fd90a88e65(cx, fp.wrapping_add(26112), v93, v140);
					v187 = (fp as u64).wrapping_add(41984);
					cpy(at((fp as u64).wrapping_add(17920), iota(0), 216), [(v187 as u64); 16], &v93, 216);
					break 'b19;
				}
			}
			'b22: {
				v190 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 216);
				v191 = (((fp as u64).wrapping_add(17920).wrapping_add(first(&v93) as u64 * 216)) as *const u32).read_unaligned();
				v192 = i0fbb4bc000ab5b89(cx, fp.wrapping_add(26112), v93, a2, a5, 1u32, v81, v191, true);
				v193 = ceq_r(v192, R([vdupq_n_u32(0); 1]));
				v194 = v193;
				v195 = bic_r(v93, v194);
				v196 = any(&v195);
				if v196 {
					v198 = i0fbb4bc000ab5b89(cx, fp.wrapping_add(26112), v195, a2, a5, 1u32, v83, 0u32, false);
					v200 = bsl_r(v195, ceq_r(v198, R([vdupq_n_u32(0); 1])), v193);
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
					v208 = i0fbb4bc000ab5b89(cx, fp.wrapping_add(26112), v205, a2, a5, 1u32, v85, 0u32, false);
					v210 = bsl_r(v205, ceq_r(v208, R([vdupq_n_u32(0); 1])), v203);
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
					v224 = ceq_r(v223, R([vdupq_n_u32(0); 1]));
					v225 = v224;
					v226 = and_r(v217, v225);
					v227 = any(&v226);
					if v227 {
						v230 = (words1(v48)[first(&v226) & 15] as u32);
						v231 = idb58014725d06e05(cx, fp.wrapping_add(26112), v226, a2, a5, 1u32, v81, v230);
						v233 = bsl_r(v226, ceq_r(v231, R([vdupq_n_u32(0); 1])), v224);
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
						v241 = (words1(v49)[first(&v238) & 15] as u32);
						v242 = idb58014725d06e05(cx, fp.wrapping_add(26112), v238, a2, a5, 1u32, v85, v241);
						v244 = bsl_r(v238, ceq_r(v242, R([vdupq_n_u32(0); 1])), v236);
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
						(((v260 as u64)) as *mut u64).write_unaligned((l64(cat_w(v81, R([vdupq_n_u32(0); 1])))[last(&v251)] as u64));
						v263 = a2.wrapping_add(344u64);
						(((v263 as u64)) as *mut u64).write_unaligned((l64(cat_w(v83, R([vdupq_n_u32(0); 1])))[last(&v251)] as u64));
						v266 = a2.wrapping_add(352u64);
						(((v266 as u64)) as *mut u64).write_unaligned((l64(cat_w(v85, R([vdupq_n_u32(0); 1])))[last(&v251)] as u64));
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
							v290 = (words1(v48)[first(&v277) & 15] as u32);
							v291 = iab55500bf6017060(cx, fp.wrapping_add(26112), v277, a0, a2, v290, a5);
							v293 = ceq_r(v291, splat(4294967295u32 as u32));
							v294 = and_r(v277, v293);
							v295 = orr_r(v250, v294);
							v296 = bic_r(v277, v295);
							v297 = any(&v296);
							if v297 {
								v304 = a2.wrapping_add(392u64);
								(((v304 as u64)) as *mut u64).write_unaligned((l64(cat_w(v291, R([vdupq_n_u32(0); 1])))[last(&v296)] as u64));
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
						v312 = i95e83e3a7eda492c(cx, fp.wrapping_add(26112), v301, a5, a4, cat_w(v310, R([vdupq_n_u32(0); 1])));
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

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72ad83a6afcd8bd3(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	ia85c20f27f0a73a0(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = iaa5f307f01ec3341(cx, fp.wrapping_add(20480), v6, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = id1ba8af78dbc54b1(cx, fp.wrapping_add(20480), v6, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v112 = v67.wrapping_add(8u64);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = if157af20bb01d583(cx, fp.wrapping_add(20480), v102, v51, v113);
					v116 = (((v70.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v118 = if157af20bb01d583(cx, fp.wrapping_add(20480), v102, v51, ((v116 as u32)));
					i84f24d96b9cbb69e(cx, fp.wrapping_add(20480), v102, v114, v118);
					v120 = (((v112 as u64)) as *const u32).read_unaligned();
					v121 = if157af20bb01d583(cx, fp.wrapping_add(20480), v102, v51, v120);
					v122 = (((v112 as u64)) as *const u32).read_unaligned();
					v123 = idb479dd8c62ca4e9(cx, fp.wrapping_add(20480), v102, v58, v122);
					v125 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2dda5a281d7e32d9(cx, fp.wrapping_add(20480), v102, v121, v125);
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

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72f536b00b2cf578(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: i32;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	'b5: {
		v3 = k;
		v13 = 0i32;
		v14 = 0u32;
		v15 = id98398a227981afb(cx, fp.wrapping_add(15360), v3, a3, a4);
		v17 = ceq_r(v15, R([vdupq_n_u32(0); 1]));
		v18 = and_r(v3, v17);
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a3, splat64(60u64 as u64));
				v23 = lda_u32(v22, v19);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v19, v25);
				v27 = any(&v26);
				if v27 {
					v32 = lda_u32(v22, v26);
					v33 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(18944), v26, a3, a4, v32);
					v34 = bsl_w(v26, v33, splat64((0i64 as i64) as u64));
					v37 = v34;
					break 'b6;
				} else {
					v37 = splat64((0i64 as i64) as u64);
					break 'b6;
				}
			}
			(v39, v40, v41, v42, v43) = (v19, a1, splat(v14 as u32), splat(if false { u32::MAX } else { 0 }), v18);
			'l7: loop {
				'b12: {
					v44 = any(&v39);
					if v44 {
						v50 = cne_r(v40, a2);
						v51 = and_r(v39, v50);
						v52 = any(&v51);
						if v52 {
							'b15: {
								v55 = fla((fp as u64).wrapping_add(9472), 80);
								v56 = fla((fp as u64).wrapping_add(12032), 80);
								v57 = (l64(a0)[first(&v51) & 15] as u64);
								v59 = eq64(a0, splat64(v57 as u64));
								v60 = bic_r(v51, v59);
								v61 = any(&v60);
								if v61 {
									i1d472cdadba40591(cx, fp.wrapping_add(15360), v51, a0, v40);
									v65 = fla((fp as u64).wrapping_add(24064), 80);
									cpyb((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(24064), &v51, 80);
									break 'b15;
								} else {
									i2396c7b44d56350e(cx, fp.wrapping_add(15360), v51, v57, v40);
									v69 = fla((fp as u64).wrapping_add(24064), 80);
									cpyb((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(24064), &v51, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(12032), &v51, 80);
								v74 = ld_u32(((fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v75 = bsl_r(v51, v74, v41);
								v76 = fla((fp as u64).wrapping_add(15360), 80);
								cpyb((fp as u64).wrapping_add(15360), (fp as u64).wrapping_add(9472), &v51, 80);
								v78 = fla((fp as u64).wrapping_add(15424), 80);
								v79 = cne_r(ld_u8(((fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v80 = v79;
								v81 = and_r(v51, v80);
								v82 = bic_r(v51, v80);
								v83 = any(&v81);
								if v83 {
									v85 = i32962f1f73981f49(cx, fp.wrapping_add(21504), v81, v76, a3, a4);
									v87 = and_r(R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v85.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(1));
									v90 = v87;
									break 'b18;
								} else {
									v90 = splat(v13 as u32);
									break 'b18;
								}
							}
							'b21: {
								v91 = any(&v82);
								if v91 {
									v93 = iff62f4087aadfd50(cx, fp.wrapping_add(21504), v82, v76, v37, a4);
									v95 = bsl_r(v82, and_r(v93, splat(1)), v90);
									v98 = v95;
									break 'b21;
								} else {
									v98 = v90;
									break 'b21;
								}
							}
							v100 = cne_r(v98, R([vdupq_n_u32(0); 1]));
							v101 = and_r(v51, v100);
							v102 = bsl_r(v101, splat(if false { u32::MAX } else { 0 }), v42);
							v103 = orr_r(v43, v101);
							v104 = bic_r(v51, v103);
							v105 = bsl_r(v104, v75, v40);
							(v39, v40, v41, v42, v43) = (v104, v105, v75, v102, v103);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v46 = bic_r(v19, v43);
				v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v42);
				v30 = v47;
				break 'b5;
			}
		} else {
			v30 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v30;
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7327b663bccee9be(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: i64, a5: i64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8960), 368);
			v19 = fla((fp as u64).wrapping_add(40704), 368);
			v20 = (fp as u64).wrapping_add(52480);
			ie838cc11fbf0224e(cx, fp.wrapping_add(76288), v2, a0, v14);
			v22 = (fp as u64).wrapping_add(94208);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 368);
			cpy(at((fp as u64).wrapping_add(40704), iota(0), 368), [(v20 as u64); 16], &v2, 368);
			v25 = fla((fp as u64).wrapping_add(41008), 368);
			stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(41008)).wrapping_add(j as u64 * 368)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(40984), 368);
			stj_u64(v2, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40984)).wrapping_add(j as u64 * 368)) as *mut u8);
			v29 = fla((fp as u64).wrapping_add(40968), 368);
			stj_u64(v2, a1, |j| (((fp as u64).wrapping_add(40968)).wrapping_add(j as u64 * 368)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(40976), 368);
			stj_u64(v2, a2, |j| (((fp as u64).wrapping_add(40976)).wrapping_add(j as u64 * 368)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(64512), 368);
			cpyb((fp as u64).wrapping_add(64512), (fp as u64).wrapping_add(40704), &v2, 368);
			v35 = fla((fp as u64).wrapping_add(20736), 368);
			cpyb((fp as u64).wrapping_add(20736), (fp as u64).wrapping_add(64512), &v2, 368);
			cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20736), &v2, 368);
			v38 = i5690adb4d65f4322(cx, fp.wrapping_add(33792), v2, v18);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = ia1004872f846412e(cx, fp.wrapping_add(43520), v51, a0, splat(v14 as u32), v43);
							v56 = fla((fp as u64).wrapping_add(40192), 80);
							i2396c7b44d56350e(cx, fp.wrapping_add(43520), v51, a0, v55);
							v58 = fla((fp as u64).wrapping_add(52224), 80);
							cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v51, 80);
							v60 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(43520), v51, v56, v43, splat(2u32 as u32));
							v61 = ia1004872f846412e(cx, fp.wrapping_add(43520), v51, a0, splat(v14 as u32), v43);
							i2396c7b44d56350e(cx, fp.wrapping_add(43520), v51, a0, v61);
							cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v51, 80);
							v64 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(43520), v51, v56, v43, splat(3u32 as u32));
							v65 = (!a3);
							if v65 {
								v68 = lt64s(splat64(a4 as u64), v60);
								v69 = eq64(splat64(a4 as u64), v60);
								v74 = bsl_r(v51, ceq_r(orr_r(v68, and_r(v69, lt64s(splat64(a5 as u64), v64))), R([vdupq_n_u32(0); 1])), splat(if v65 { u32::MAX } else { 0 }));
								v77 = v74;
								break 'b11;
							} else {
								v77 = splat(if v65 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v78 = v77;
							v79 = and_r(v51, v78);
							v80 = bic_r(v51, v79);
							v81 = any(&v80);
							if v81 {
								'b17: {
									v83 = ceq_r(v44, splat(4294967295u32 as u32));
									v84 = v83;
									v85 = bic_r(v80, v84);
									v86 = any(&v85);
									if v86 {
										v93 = lt64s(v60, v45);
										v94 = eq64(v60, v45);
										v98 = bsl_r(v85, orr_r(v93, and_r(v94, lt64s(v64, v46))), v83);
										v101 = v98;
										break 'b17;
									} else {
										v101 = v83;
										break 'b17;
									}
								}
								v102 = v101;
								v103 = and_r(v80, v102);
								v104 = bsl_r(v103, v43, v44);
								v105 = bsl_w(v103, v60, v45);
								v106 = bsl_w(v103, v64, v46);
								(v89, v90, v91) = (v104, v105, v106);
								break 'b16;
							} else {
								(v89, v90, v91) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v108 = i5690adb4d65f4322(cx, fp.wrapping_add(33792), v51, v18);
							(v42, v43, v44, v45, v46) = (v51, v108, v89, v90, v91);
							continue 'l4;
						} else {
							v40 = v89;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73430e2711d44836(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: R<1>;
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
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v87: u32;
	let mut v80: bool;
	let mut v83: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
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
							v80 = i87609c73baca47b4(cx, fp.wrapping_add(4096), v3, a0, v61.wrapping_sub(v24), a1);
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

/// `replaced_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7343fc358e667697(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v146: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v75: R<1>;
	let mut v154: R<1>;
	let mut v196: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v156: u32;
	let mut v161: u64;
	let mut v162: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v95: R<1>;
	let mut v157: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v101: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v175: u32;
	let mut v218: R<1>;
	let mut v103: R<1>;
	let mut v143: R<1>;
	let mut v224: R<2>;
	let mut v228: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v105: R<1>;
	let mut v106: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: u64;
	let mut v122: R<1>;
	let mut v237: bool;
	let mut v313: u32;
	let mut v306: u64;
	let mut v308: u64;
	let mut v311: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v231: R<1>;
	let mut v135: u32;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v254: R<1>;
	let mut v315: u32;
	let mut v316: R<1>;
	let mut v260: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v398: R<1>;
	let mut v317: u32;
	let mut v318: bool;
	let mut v262: R<1>;
	let mut v302: R<1>;
	let mut v400: u32;
	let mut v405: R<1>;
	let mut v407: u64;
	let mut v408: R<1>;
	let mut v325: R<2>;
	let mut v327: u64;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v264: R<1>;
	let mut v265: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v280: u64;
	let mut v281: R<1>;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v421: u32;
	let mut v341: R<1>;
	let mut v294: u32;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v387: u32;
	let mut v349: R<1>;
	let mut v350: u32;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: u64;
	let mut v366: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v379: u32;
	'b5: {
		v2 = k;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 1]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((fp as u64).wrapping_add(7680), 368);
									v62 = fla((fp as u64).wrapping_add(19456), 368);
									ief4353e968ff23a5(cx, fp.wrapping_add(44032), v40, a0, a1, a2, a3, a5);
									v64 = fla((fp as u64).wrapping_add(62976), 368);
									cpyb((fp as u64).wrapping_add(19456), (fp as u64).wrapping_add(62976), &v40, 368);
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(19456), &v40, 368);
									v67 = i5690adb4d65f4322(cx, fp.wrapping_add(44032), v40, v61);
									(v70, v71, v72) = (v40, v67, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v73 = any(&v70);
											if v73 {
												v81 = cne_r(v71, splat(4294967295u32 as u32));
												v82 = and_r(v70, v81);
												v83 = any(&v82);
												if v83 {
													'b45: {
														v86 = i69c8544e25b3fd25(cx, fp.wrapping_add(44032), v82, a0, a1, v71, a2, a3, a5);
														v87 = v86;
														v88 = and_r(v82, v87);
														v89 = any(&v88);
														if v89 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v89 {
																			if ((0u32 < a4)) {
																				(v105, v106) = (v88, 0u32);
																				'l69: loop {
																					v107 = add_r(a7, v72);
																					v108 = ia1004872f846412e(cx, fp.wrapping_add(53760), v105, a0, splat(a1 as u32), v71);
																					v109 = fla((fp as u64).wrapping_add(50432), 80);
																					i2396c7b44d56350e(cx, fp.wrapping_add(53760), v105, a0, v108);
																					v111 = fla((fp as u64).wrapping_add(62464), 80);
																					cpyb((fp as u64).wrapping_add(50432), (fp as u64).wrapping_add(62464), &v105, 80);
																					v113 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(53760), v105, v109, v71, splat(v106 as u32));
																					i9f8eb48817896c13(cx, fp.wrapping_add(44032), v105, a6, v107, v106, v113);
																					v115 = bic_r(v105, v29);
																					v116 = any(&v115);
																					if v116 {
																						v135 = v106.wrapping_add(1u32);
																						if v116 {
																							if ((v135 < a4)) {
																								(v105, v106) = (v115, v135);
																								continue 'l69;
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
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																	v118 = bic_r(v88, v29);
																	v119 = add_r(a7, v72);
																	v121 = (((base_on(&v118, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v122 = mul_r(splat(4u32 as u32), v119);
																	{ let i = words1(v122); stj_u32(v118, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v121 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	icccbad4366cbed26(cx, fp.wrapping_add(45568), v118, a6, v119, (-1i64 as i32));
																	v101 = v118;
																	break 'b54;
																} else {
																	v101 = v88;
																	break 'b54;
																}
															}
															v103 = bsl_r(v101, add_r(v72, splat(1u32 as u32)), v72);
															v95 = v103;
															break 'b45;
														} else {
															v95 = v72;
															break 'b45;
														}
													}
													v96 = bic_r(v82, v29);
													v97 = any(&v96);
													if v97 {
														v143 = i5690adb4d65f4322(cx, fp.wrapping_add(44032), v96, v61);
														(v70, v71, v72) = (v96, v143, v95);
														continue 'l18;
													} else {
														v75 = v95;
														break 'b31;
													}
												} else {
													v75 = v72;
													break 'b31;
												}
											} else {
												v75 = v72;
												break 'b31;
											}
										}
										v76 = bic_r(v40, v29);
										v77 = bsl_r(v76, v75, splat(0u32 as u32));
										v78 = orr_r(v29, v76);
										(v49, v50) = (v78, v77);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				v146 = (a1 == 4294967295u32);
				if v146 {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v156 = 0u32;
										'l39: loop {
											v157 = ide2349571c0550cb(cx, fp.wrapping_add(44032), v51, a2, a3, v156);
											i9f8eb48817896c13(cx, fp.wrapping_add(44032), v51, a6, a7, v156, v157);
											if v52 {
												v175 = v156.wrapping_add(1u32);
												if v52 {
													if ((v175 < a4)) {
														v156 = v175;
														continue 'l39;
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
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v161 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v162 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v161 as u64)).wrapping_add((a6 as u64))) as *mut u8, v162, 1, v51, splat((1i64 as i32) as u32));
							icccbad4366cbed26(cx, fp.wrapping_add(45568), v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v154 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v154;
					break 'b5;
				} else {
					if v52 {
						v183 = fla((fp as u64).wrapping_add(7424), 368);
						v184 = fla((fp as u64).wrapping_add(19200), 368);
						ief4353e968ff23a5(cx, fp.wrapping_add(44032), v51, a0, a1, a2, a3, a5);
						v186 = fla((fp as u64).wrapping_add(62976), 368);
						cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(62976), &v51, 368);
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(19200), &v51, 368);
						v189 = i5690adb4d65f4322(cx, fp.wrapping_add(44032), v51, v183);
						(v192, v193, v194, v195) = (v51, v189, v50, v49);
						'l28: loop {
							'b42: {
								v196 = any(&v192);
								if v196 {
									v204 = cne_r(v193, splat(4294967295u32 as u32));
									v205 = and_r(v192, v204);
									v206 = any(&v205);
									if v206 {
										v209 = i69c8544e25b3fd25(cx, fp.wrapping_add(44032), v205, a0, a1, v193, a2, a3, a4);
										v210 = v209;
										v211 = and_r(v205, v210);
										v212 = bsl_r(v211, splat(0u32 as u32), v194);
										v213 = orr_r(v195, v211);
										v214 = bic_r(v205, v213);
										v215 = any(&v214);
										if v215 {
											v218 = i5690adb4d65f4322(cx, fp.wrapping_add(44032), v214, v183);
											(v192, v193, v194, v195) = (v214, v218, v212, v213);
											continue 'l28;
										} else {
											(v198, v199) = (v213, v212);
											break 'b42;
										}
									} else {
										(v198, v199) = (v195, v194);
										break 'b42;
									}
								} else {
									(v198, v199) = (v195, v194);
									break 'b42;
								}
							}
							v200 = bic_r(v51, v198);
							v201 = any(&v200);
							if v201 {
								'b77: {
									if ((a5 > 0u32)) {
										v224 = fla((fp as u64).wrapping_add(31232), 368);
										ief4353e968ff23a5(cx, fp.wrapping_add(44032), v200, a0, a1, a2, a3, a5);
										cpyb((fp as u64).wrapping_add(31232), (fp as u64).wrapping_add(62976), &v200, 368);
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(31232), &v200, 368);
										v228 = i5690adb4d65f4322(cx, fp.wrapping_add(44032), v200, v183);
										(v234, v235, v236) = (v200, v228, splat(0u32 as u32));
										'l66: loop {
											v237 = any(&v234);
											if v237 {
												v240 = cne_r(v235, splat(4294967295u32 as u32));
												v241 = and_r(v234, v240);
												v242 = any(&v241);
												if v242 {
													'b92: {
														v245 = i69c8544e25b3fd25(cx, fp.wrapping_add(44032), v241, a0, a1, v235, a2, a3, a5);
														v246 = v245;
														v247 = and_r(v241, v246);
														v248 = any(&v247);
														if v248 {
															'b99: {
																if ((a6 != 0u64)) {
																	'b109: {
																		if v248 {
																			if ((0u32 < a4)) {
																				(v264, v265) = (v247, 0u32);
																				'l112: loop {
																					v266 = add_r(a7, v236);
																					v267 = ia1004872f846412e(cx, fp.wrapping_add(53760), v264, a0, splat(a1 as u32), v235);
																					v268 = fla((fp as u64).wrapping_add(50432), 80);
																					i2396c7b44d56350e(cx, fp.wrapping_add(53760), v264, a0, v267);
																					v270 = fla((fp as u64).wrapping_add(62464), 80);
																					cpyb((fp as u64).wrapping_add(50432), (fp as u64).wrapping_add(62464), &v264, 80);
																					v272 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(53760), v264, v268, v235, splat(v265 as u32));
																					i9f8eb48817896c13(cx, fp.wrapping_add(44032), v264, a6, v266, v265, v272);
																					v274 = bic_r(v264, v198);
																					v275 = any(&v274);
																					if v275 {
																						v294 = v265.wrapping_add(1u32);
																						if v275 {
																							if ((v294 < a4)) {
																								(v264, v265) = (v274, v294);
																								continue 'l112;
																							} else {
																								break 'b109;
																							}
																						} else {
																							break 'b109;
																						}
																					} else {
																						break 'b109;
																					}
																				}
																			} else {
																				break 'b109;
																			}
																		} else {
																			break 'b109;
																		}
																	}
																	v277 = bic_r(v247, v198);
																	v278 = add_r(a7, v236);
																	v280 = (((base_on(&v277, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v281 = mul_r(splat(4u32 as u32), v278);
																	{ let i = words1(v281); stj_u32(v277, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v280 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	icccbad4366cbed26(cx, fp.wrapping_add(45568), v277, a6, v278, (-1i64 as i32));
																	v260 = v277;
																	break 'b99;
																} else {
																	v260 = v247;
																	break 'b99;
																}
															}
															v262 = bsl_r(v260, add_r(v236, splat(1u32 as u32)), v236);
															v254 = v262;
															break 'b92;
														} else {
															v254 = v236;
															break 'b92;
														}
													}
													v255 = bic_r(v241, v198);
													v256 = any(&v255);
													if v256 {
														v302 = i5690adb4d65f4322(cx, fp.wrapping_add(44032), v255, v183);
														(v234, v235, v236) = (v255, v302, v254);
														continue 'l66;
													} else {
														v231 = v254;
														break 'b77;
													}
												} else {
													v231 = v236;
													break 'b77;
												}
											} else {
												v231 = v236;
												break 'b77;
											}
										}
									} else {
										'b72: {
											if v146 {
												v313 = 0u32;
												break 'b72;
											} else {
												v306 = (fp as u64).wrapping_add(49920);
												i884e77aa3c4c70b9(cx, fp.wrapping_add(53248), v200, a0, a1);
												v308 = (fp as u64).wrapping_add(61952);
												core::ptr::copy((v308 as u64) as *const u8, (v306 as u64) as *mut u8, 80);
												v311 = (((v306.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												v313 = v311;
												break 'b72;
											}
										}
										if v201 {
											if ((0u32 < v313)) {
												(v315, v316) = (0u32, splat(0u32 as u32));
												'l96: loop {
													'b111: {
														v317 = ia3a361d177b019e6(cx, fp.wrapping_add(53760), v200, a0, a1, v315);
														v318 = (v317 != 4294967295u32);
														if v318 {
															v325 = fla((fp as u64).wrapping_add(50432), 80);
															i884e77aa3c4c70b9(cx, fp.wrapping_add(53760), v200, a0, v317);
															v327 = (fp as u64).wrapping_add(62464);
															cpy(at((fp as u64).wrapping_add(50432), iota(0), 80), [(v327 as u64); 16], &v200, 80);
															v329 = i72f536b00b2cf578(cx, fp.wrapping_add(53760), v200, splat64(a0 as u64), splat(a1 as u32), splat(v317 as u32), v325, splat(v315 as u32));
															v330 = bsl_r(v200, v329, splat(if v318 { u32::MAX } else { 0 }));
															v333 = v330;
															break 'b111;
														} else {
															v333 = splat(if v318 { u32::MAX } else { 0 });
															break 'b111;
														}
													}
													'b123: {
														v334 = v333;
														v335 = and_r(v200, v334);
														v336 = any(&v335);
														if v336 {
															'b130: {
																if ((a6 != 0u64)) {
																	'b137: {
																		if v336 {
																			if ((0u32 < a4)) {
																				(v349, v350) = (v335, 0u32);
																				'l140: loop {
																					v351 = add_r(a7, v316);
																					v352 = ia1004872f846412e(cx, fp.wrapping_add(53760), v349, a0, splat(a1 as u32), splat(v315 as u32));
																					v353 = fla((fp as u64).wrapping_add(50432), 80);
																					i2396c7b44d56350e(cx, fp.wrapping_add(53760), v349, a0, v352);
																					v355 = fla((fp as u64).wrapping_add(62464), 80);
																					cpyb((fp as u64).wrapping_add(50432), (fp as u64).wrapping_add(62464), &v349, 80);
																					v357 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(53760), v349, v353, splat(v315 as u32), splat(v350 as u32));
																					i9f8eb48817896c13(cx, fp.wrapping_add(44032), v349, a6, v351, v350, v357);
																					v359 = bic_r(v349, v198);
																					v360 = any(&v359);
																					if v360 {
																						v379 = v350.wrapping_add(1u32);
																						if v360 {
																							if ((v379 < a4)) {
																								(v349, v350) = (v359, v379);
																								continue 'l140;
																							} else {
																								break 'b137;
																							}
																						} else {
																							break 'b137;
																						}
																					} else {
																						break 'b137;
																					}
																				}
																			} else {
																				break 'b137;
																			}
																		} else {
																			break 'b137;
																		}
																	}
																	v362 = bic_r(v335, v198);
																	v363 = add_r(a7, v316);
																	v365 = (((base_on(&v362, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v366 = mul_r(splat(4u32 as u32), v363);
																	{ let i = words1(v366); stj_u32(v362, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v365 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	icccbad4366cbed26(cx, fp.wrapping_add(45568), v362, a6, v363, (-1i64 as i32));
																	v345 = v362;
																	break 'b130;
																} else {
																	v345 = v335;
																	break 'b130;
																}
															}
															v347 = bsl_r(v345, add_r(v316, splat(1u32 as u32)), v316);
															v341 = v347;
															break 'b123;
														} else {
															v341 = v316;
															break 'b123;
														}
													}
													if v201 {
														v387 = v315.wrapping_add(1u32);
														if v201 {
															if ((v387 < v313)) {
																(v315, v316) = (v387, v341);
																continue 'l96;
															} else {
																v231 = v341;
																break 'b77;
															}
														} else {
															v231 = v341;
															break 'b77;
														}
													} else {
														v231 = v341;
														break 'b77;
													}
												}
											} else {
												v231 = splat(0u32 as u32);
												break 'b77;
											}
										} else {
											v231 = splat(0u32 as u32);
											break 'b77;
										}
									}
								}
								'b95: {
									if ((a6 != 0u64)) {
										'b104: {
											if v201 {
												if ((0u32 < a4)) {
													v400 = 0u32;
													'l110: loop {
														v401 = add_r(a7, v231);
														v402 = ide2349571c0550cb(cx, fp.wrapping_add(44032), v200, a2, a3, v400);
														i9f8eb48817896c13(cx, fp.wrapping_add(44032), v200, a6, v401, v400, v402);
														if v201 {
															v421 = v400.wrapping_add(1u32);
															if v201 {
																if ((v421 < a4)) {
																	v400 = v421;
																	continue 'l110;
																} else {
																	break 'b104;
																}
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
												} else {
													break 'b104;
												}
											} else {
												break 'b104;
											}
										}
										v405 = add_r(a7, v231);
										v407 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v408 = mul_r(splat(4u32 as u32), v405);
										stg_u32_o((0u64.wrapping_add((v407 as u64)).wrapping_add((a6 as u64))) as *mut u8, v408, 1, v200, splat((1i64 as i32) as u32));
										icccbad4366cbed26(cx, fp.wrapping_add(45568), v200, a6, v405, (1i64 as i32));
										break 'b95;
									} else {
										break 'b95;
									}
								}
								v398 = bsl_r(v200, add_r(v231, splat(1u32 as u32)), v199);
								v44 = v398;
								break 'b5;
							} else {
								v44 = v199;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `intern_made_hash`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i737ec81b4c801b49(cx: Cx) {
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
	ia7b7ea48c84eb265(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `cache_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73ccc4a716658bad(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<1>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i52c18c6c4879dc95(cx, fp.wrapping_add(2560), v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = i151345f0372f4644(cx, fp.wrapping_add(2560), v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `probe_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73d95814700cedd1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v17: i32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v71: bool;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v98: R<2>;
	v3 = k;
	v17 = 0i32;
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26, v27, v28, v29) = (v3, a1, splat64(v18 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }), splat64(0u64 as u64));
	'l1: loop {
		v30 = any(&v22);
		if v30 {
			v33 = cne_r(v23, splat(4294967295u32 as u32));
			v34 = and_r(v22, v33);
			v35 = any(&v34);
			if v35 {
				'b10: {
					v38 = fla((fp as u64).wrapping_add(6912), 80);
					v39 = fla((fp as u64).wrapping_add(9472), 80);
					i2396c7b44d56350e(cx, fp.wrapping_add(13312), v34, a0, v23);
					v41 = fla((fp as u64).wrapping_add(22016), 80);
					cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v34, 80);
					cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v34, 80);
					v45 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(0u64)) as *const u8, iota(0), 80);
					v47 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v49 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v51 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v53 = cne_r(ld_u8(((fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v54 = bsl_w(v34, v45, v24);
					v55 = bsl_r(v34, v47, v25);
					v56 = bsl_r(v34, v49, v26);
					v57 = bsl_r(v34, v51, v27);
					v58 = bsl_r(v34, v53, v28);
					v60 = (((a2 as u32)) & 15u32);
					v61 = v58;
					v62 = and_r(v34, v61);
					v63 = bic_r(v34, v61);
					v64 = any(&v62);
					if v64 {
						'b11: {
							v67 = (a3 > 0u32);
							if v67 {
								v77 = lda_u64(add64(v54, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v60)) as u64)) as u64)), v62);
								v79 = bsl_r(v62, ne64(v77, splat64(0u64 as u64)), splat(if v67 { u32::MAX } else { 0 }));
								v82 = v79;
								break 'b11;
							} else {
								v82 = splat(if v67 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						v83 = and_r(v82, splat(1));
						v70 = v83;
						break 'b10;
					} else {
						v70 = splat(v17 as u32);
						break 'b10;
					}
				}
				'b14: {
					v71 = any(&v63);
					if v71 {
						v85 = i215f1c4c1bdcccf7(cx, fp.wrapping_add(13312), v63, v38, splat64(a2 as u64), splat(a3 as u32));
						v87 = bsl_r(v63, and_r(v85, splat(1)), v70);
						v90 = v87;
						break 'b14;
					} else {
						v90 = v70;
						break 'b14;
					}
				}
				v92 = cne_r(v90, R([vdupq_n_u32(0); 1]));
				v93 = bic_r(v34, v92);
				v98 = bsl_w(v34, add64(v29, bsl_w(v93, cat_w(sub_r(v56, v55), R([vdupq_n_u32(0); 1])), splat64(1u64 as u64))), v29);
				(v22, v23, v24, v25, v26, v27, v28, v29) = (v34, v57, v54, v55, v56, v57, v58, v98);
				continue 'l1;
			} else {
				return v29;
			}
		} else {
			return v29;
		}
	}
}

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73df84ab95da5ce6(cx: Cx) {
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
	ie96df62aa855c9ba(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rx_out`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i744a5d87ceb4e17d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v58: bool;
	v3 = k;
	v12 = (l64(a0)[first(&v3) & 15] as u64);
	v14 = eq64(a0, splat64(v12 as u64));
	v15 = bic_r(v3, v14);
	v16 = any(&v15);
	if v16 {
		'b5: {
			v19 = ceq_r(a1, splat(92u32 as u32));
			v20 = and_r(v3, v19);
			v21 = bic_r(v3, v19);
			v22 = any(&v20);
			if v22 {
				sta_u32(add64(a0, splat64(40u64 as u64)), v20, splat(1u32 as u32));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v30 = any(&v21);
		if v30 {
			'b10: {
				v33 = ceq_r(a1, splat(91u32 as u32));
				v34 = and_r(v21, v33);
				v35 = bic_r(v21, v33);
				v36 = any(&v34);
				if v36 {
					sta_u32(add64(a0, splat64(44u64 as u64)), v34, splat(1u32 as u32));
					sta_u32(add64(a0, splat64(40u64 as u64)), v34, splat(7u32 as u32));
					break 'b10;
				} else {
					break 'b10;
				}
			}
			v45 = any(&v35);
			if v45 {
				'b15: {
					v48 = ceq_r(a1, splat(40u32 as u32));
					v49 = and_r(v35, v48);
					v50 = bic_r(v35, v48);
					v51 = any(&v49);
					if v51 {
						sta_u32(add64(a0, splat64(40u64 as u64)), v49, splat(2u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v58 = any(&v50);
				if v58 {
					sta_u32(add64(a0, splat64(40u64 as u64)), v50, splat(0u32 as u32));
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
		ic08e3fb60814804c(cx, fp.wrapping_add(0), v3, v12, a1);
		return ;
	}
}

/// `wv_xany`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74813fbc0e392f4d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v102: R<1>;
	'b5: {
		v3 = k;
		v16 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
		v18 = lda_u64(add64(a0, splat64(176u64 as u64)), v3);
		v22 = lda_u32_o(add64(v18, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v23 = i85726ac7d9e6a363(cx, fp.wrapping_add(34816), v3, v16, v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v3, v25);
		v27 = bic_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a0, splat64(192u64 as u64));
			v31 = lda_u64(v30, v27);
			v32 = lda_u64(v30, v27);
			v34 = lda_u32(add64(a0, splat64(200u64 as u64)), v27);
			v36 = lda_u32_o(add64(v32, splat64(324u64 as u64)), v27);
			v43 = lda_u32_o(add64(v31, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v36, v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v27);
			v45 = i269cf7dd4731d325(cx, fp.wrapping_add(34816), v27, a0, v23, splat(a2 as u32), v43);
			v47 = ceq_r(v45, splat(4294967295u32 as u32));
			v48 = and_r(v27, v47);
			v49 = orr_r(v26, v48);
			v50 = bic_r(v27, v49);
			v51 = any(&v50);
			if v51 {
				'b8: {
					v56 = fla((fp as u64).wrapping_add(10240), 368);
					v57 = fla((fp as u64).wrapping_add(22016), 368);
					v58 = (l64(a0)[first(&v50) & 15] as u64);
					v60 = eq64(a0, splat64(v58 as u64));
					v61 = bic_r(v50, v60);
					v62 = any(&v61);
					if v62 {
						id567e89a0886a55c(cx, fp.wrapping_add(34816), v50, a0, a1, v23, v45);
						v66 = fla((fp as u64).wrapping_add(69632), 368);
						cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(69632), &v50, 368);
						break 'b8;
					} else {
						i2a05a7084e5e69d4(cx, fp.wrapping_add(34816), v50, v58, a1, v23, v45);
						v70 = fla((fp as u64).wrapping_add(69632), 368);
						cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(69632), &v50, 368);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(22016), &v50, 368);
				v74 = i5690adb4d65f4322(cx, fp.wrapping_add(34816), v50, v56);
				(v76, v77, v78, v79) = (v50, v74, splat(if false { u32::MAX } else { 0 }), v49);
				'l9: loop {
					'b14: {
						v80 = any(&v76);
						if v80 {
							v88 = cne_r(v77, splat(4294967295u32 as u32));
							v89 = and_r(v76, v88);
							v90 = any(&v89);
							if v90 {
								v93 = iced8e8348fed7038(cx, fp.wrapping_add(34816), v89, a0, a1, v23, v45, v77);
								v94 = v93;
								v95 = and_r(v89, v94);
								v96 = bsl_r(v95, splat(if true { u32::MAX } else { 0 }), v78);
								v97 = orr_r(v79, v95);
								v98 = bic_r(v89, v97);
								v99 = any(&v98);
								if v99 {
									v102 = i5690adb4d65f4322(cx, fp.wrapping_add(34816), v98, v56);
									(v76, v77, v78, v79) = (v98, v102, v96, v97);
									continue 'l9;
								} else {
									(v82, v83) = (v97, v96);
									break 'b14;
								}
							} else {
								(v82, v83) = (v79, v78);
								break 'b14;
							}
						} else {
							(v82, v83) = (v79, v78);
							break 'b14;
						}
					}
					v84 = bic_r(v50, v82);
					v85 = bsl_r(v84, splat(if false { u32::MAX } else { 0 }), v83);
					v54 = v85;
					break 'b5;
				}
			} else {
				v54 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v54 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v54;
}

/// `po_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74944e976210862d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v24: R<2>;
	let mut v282: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v277: u64;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<1>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v278: u64;
	let mut v124: R<2>;
	let mut v279: u64;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<1>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v280: u64;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v215: R<1>;
	let mut v218: R<2>;
	let mut v221: R<1>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v284: u64;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v258: R<1>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	'b5: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v24 = fla((fp as u64).wrapping_add(9472), 4);
		v282 = (fp as u64).wrapping_add(9472);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
		v26 = fla((fp as u64).wrapping_add(9728), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
		v28 = fla((fp as u64).wrapping_add(9984), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
		v30 = fla((fp as u64).wrapping_add(10240), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
		v32 = fla((fp as u64).wrapping_add(10496), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
		v34 = fla((fp as u64).wrapping_add(10752), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v36 = fla((fp as u64).wrapping_add(10880), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v38 = i06a9f006513ed901(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v39 = fla((fp as u64).wrapping_add(11264), 4);
		v277 = (fp as u64).wrapping_add(11264);
		v40 = i66905f74ae1b0d38(cx, fp.wrapping_add(15872), v2, a0, a1, a2, a3, v277);
		v41 = add64(a1, splat64(16u64 as u64));
		v42 = lda_u64(v41, v2);
		v43 = add64(a1, splat64(56u64 as u64));
		v44 = lda_u32(v43, v2);
		v45 = add_r(v44, splat(1448u32 as u32));
		v50 = lda_u32_o(add64(v42, cat_w(add_r(v45, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v2);
		v51 = ceq_r(v50, v40);
		v52 = lda_u64(v41, v2);
		v53 = lda_u32(v43, v2);
		v54 = add_r(v53, splat(936u32 as u32));
		v59 = lda_u64_o(add64(v52, cat_w(add_r(v54, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v2);
		v60 = ib04126b42dc68dba(cx, fp.wrapping_add(15872), v2, a0, a1, a2);
		v61 = ceq_r(v60, R([vdupq_n_u32(0); 1]));
		v62 = v61;
		v63 = and_r(v2, v62);
		v64 = any(&v63);
		if v64 {
			'b6: {
				v66 = lda_u64(a1, v63);
				v68 = lda_u32(add64(a0, splat64(180u64 as u64)), v63);
				v70 = lda_u64(add64(a1, splat64(24u64 as u64)), v63);
				v72 = lda_u64(add64(a1, splat64(32u64 as u64)), v63);
				v73 = ida16c581713c7529(cx, fp.wrapping_add(25600), v63, a0, v70, v72, a2);
				v74 = iff9d6ef898d97130(cx, fp.wrapping_add(35328), v63, a0, v68, v73);
				v75 = fla((fp as u64).wrapping_add(32000), 80);
				v76 = (l64(a0)[first(&v63) & 15] as u64);
				v78 = eq64(a0, splat64(v76 as u64));
				v79 = bic_r(v63, v78);
				v80 = any(&v79);
				if v80 {
					i1d472cdadba40591(cx, fp.wrapping_add(35328), v63, a0, v74);
					v89 = fla((fp as u64).wrapping_add(44032), 80);
					cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v63, 80);
					break 'b6;
				} else {
					i2396c7b44d56350e(cx, fp.wrapping_add(35328), v63, v76, v74);
					v93 = fla((fp as u64).wrapping_add(44032), 80);
					cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v63, 80);
					break 'b6;
				}
			}
			v96 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(35328), v63, v75, v73, splat(4u32 as u32));
			v97 = i1d1a5b84ddac1185(cx, fp.wrapping_add(15872), v63, v66, v96);
			v98 = bsl_r(v63, v97, v61);
			v83 = v98;
			break 'b5;
		} else {
			v83 = v61;
			break 'b5;
		}
	}
	'b9: {
		v84 = v83;
		v85 = and_r(v2, v84);
		v86 = any(&v85);
		if v86 {
			{ let v = splat(1u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v85, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v101 = v51;
			v102 = and_r(v85, v101);
			v103 = bic_r(v85, v101);
			v105 = lt64(v59, splat64(65536u64 as u64));
			v106 = bic_r(v102, v105);
			{ let v: R<2> = bsl_w(v103, splat64(65536u64 as u64), bsl_w(v106, splat64(65536u64 as u64), v59)); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v85, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v85, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			{ let v = orr_r(bsl_r(v103, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v85, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v113 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
			{ let v: R<2> = v113; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v85, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v85, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			v115 = fla((fp as u64).wrapping_add(14336), 4);
			cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v85, 48);
			v119 = v85;
			break 'b9;
		} else {
			v119 = v14;
			break 'b9;
		}
	}
	v120 = bic_r(v2, v119);
	v121 = any(&v120);
	if v121 {
		'b16: {
			v123 = fla((fp as u64).wrapping_add(12544), 4);
			v278 = (fp as u64).wrapping_add(12544);
			v124 = fla((fp as u64).wrapping_add(12800), 4);
			v279 = (fp as u64).wrapping_add(12800);
			v125 = ief3ee2e80d78214b(cx, fp.wrapping_add(15872), v120, a0, a1, a2, v278, v279);
			v126 = ceq_r(v125, splat(4294967295u32 as u32));
			v127 = v126;
			v128 = and_r(v120, v127);
			v129 = any(&v128);
			if v129 {
				'b17: {
					v132 = lda_u64(a1, v128);
					v134 = lda_u32(add64(a0, splat64(180u64 as u64)), v128);
					v136 = lda_u64(add64(a1, splat64(24u64 as u64)), v128);
					v138 = lda_u64(add64(a1, splat64(32u64 as u64)), v128);
					v139 = ida16c581713c7529(cx, fp.wrapping_add(25600), v128, a0, v136, v138, a2);
					v140 = iff9d6ef898d97130(cx, fp.wrapping_add(35328), v128, a0, v134, v139);
					v141 = fla((fp as u64).wrapping_add(32000), 80);
					v142 = (l64(a0)[first(&v128) & 15] as u64);
					v144 = eq64(a0, splat64(v142 as u64));
					v145 = bic_r(v128, v144);
					v146 = any(&v145);
					if v146 {
						i1d472cdadba40591(cx, fp.wrapping_add(35328), v128, a0, v140);
						v159 = fla((fp as u64).wrapping_add(44032), 80);
						cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v128, 80);
						break 'b17;
					} else {
						i2396c7b44d56350e(cx, fp.wrapping_add(35328), v128, v142, v140);
						v163 = fla((fp as u64).wrapping_add(44032), 80);
						cpyb((fp as u64).wrapping_add(32000), (fp as u64).wrapping_add(44032), &v128, 80);
						break 'b17;
					}
				}
				v166 = ifc0ea028c11e2d3a(cx, fp.wrapping_add(35328), v128, v141, v139, splat(5u32 as u32));
				v167 = i06a9f006513ed901(cx, fp.wrapping_add(15872), v128, a0, a1, a2);
				v168 = i29559b32999e11db(cx, fp.wrapping_add(15872), v128, v132, v166, v167);
				v170 = bsl_r(v128, cne_r(v168, splat(4294967295u32 as u32)), v126);
				v149 = v170;
				break 'b16;
			} else {
				v149 = v126;
				break 'b16;
			}
		}
		v150 = v149;
		v151 = and_r(v120, v150);
		v152 = fla((fp as u64).wrapping_add(14336), 4);
		cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v151, 48);
		v154 = orr_r(v119, v151);
		v155 = bic_r(v120, v154);
		v156 = any(&v155);
		if v156 {
			'b24: {
				v172 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v174 = cne_r(v172, splat(4294967295u32 as u32));
				v175 = and_r(v155, v174);
				v176 = bic_r(v155, v174);
				v177 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v178 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v179 = bsl_r(v176, v178, v177);
				v180 = fla((fp as u64).wrapping_add(11520), 4);
				v280 = (fp as u64).wrapping_add(11520);
				v181 = id1b2d13a1b29dc8e(cx, fp.wrapping_add(15872), v155, v38, v40, v280);
				{ let v = splat(1u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v155, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10880)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v183 = i0b373826b7a8720a(cx, fp.wrapping_add(15872), v155, a0, v179, splat64(0u64 as u64), splat(0u32 as u32));
				{ let v: R<2> = v183; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v155, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v155, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
				v185 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v186 = add64(v24, splat64(1024u64 as u64));
				v187 = ie7443dfb2ddf13a9(cx, fp.wrapping_add(15872), v155, a0, v179, v181, v185, v282.wrapping_add(1024u64));
				{ let v: R<2> = v187; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v155, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v155, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
				v189 = ib04126b42dc68dba(cx, fp.wrapping_add(15872), v155, a0, a1, a2);
				v191 = ceq_r(v189, R([vdupq_n_u32(0); 1]));
				v192 = and_r(v155, v191);
				v193 = any(&v192);
				if v193 {
					'b25: {
						{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v192, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v192, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						{ let v = splat(5u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v192, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v198 = v51;
						v199 = and_r(v192, v198);
						v200 = any(&v199);
						if v200 {
							v208 = lt64(v59, splat64(65536u64 as u64));
							v209 = bic_r(v199, v208);
							{ let v: R<2> = bsl_w(v209, splat64(65536u64 as u64), v59); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v199, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v199, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
							{ let v = splat(7u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v199, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							break 'b25;
						} else {
							break 'b25;
						}
					}
					v215 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					{ let v = orr_r(v215, splat(128u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v192, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v218 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
					{ let v: R<2> = v218; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v192, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v192, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v192, 48);
					v221 = orr_r(v154, v192);
					v203 = v221;
					break 'b24;
				} else {
					v203 = v154;
					break 'b24;
				}
			}
			v204 = bic_r(v155, v203);
			v205 = any(&v204);
			if v205 {
				'b32: {
					v223 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
					v224 = fla((fp as u64).wrapping_add(13568), 4);
					v284 = (fp as u64).wrapping_add(13568);
					v225 = i67a644c16a53e5ee(cx, fp.wrapping_add(15872), v204, a0, a1, a2, v179, v40, v223, v284);
					v226 = v51;
					v227 = bic_r(v204, v226);
					{ let v: R<2> = bsl_w(v227, v225, v59); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v204, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v204, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v230 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					{ let v = bsl_r(v227, v230, splat(7u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v204, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v233 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v235 = cne_r(v233, splat(0u32 as u32));
					v236 = and_r(v204, v235);
					v237 = any(&v236);
					if v237 {
						'b33: {
							v240 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v242 = lt64(splat64(65536u64 as u64), v240);
							v243 = and_r(v236, v242);
							v244 = any(&v243);
							if v244 {
								{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v243, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v243, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v258 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]);
						{ let v = orr_r(v258, splat(128u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v236, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						break 'b32;
					} else {
						break 'b32;
					}
				}
				'b36: {
					v247 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
					{ let v: R<2> = v247; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v204, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v204, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v249 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v251 = cne_r(v249, splat(0u32 as u32));
					v252 = bic_r(v204, v251);
					v253 = any(&v252);
					if v253 {
						v262 = if48067d3be76cce2(cx, fp.wrapping_add(15872), v252, a0, a1, a2, a3, v225);
						v263 = bsl_w(v252, v262, splat64(18446744073709551615u64 as u64));
						v266 = v263;
						break 'b36;
					} else {
						v266 = splat64(18446744073709551615u64 as u64);
						break 'b36;
					}
				}
				'b39: {
					v268 = ne64(v266, splat64(18446744073709551615u64 as u64));
					v269 = and_r(v204, v268);
					v270 = any(&v269);
					if v270 {
						{ let v: R<2> = v266; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v269, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v269, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						break 'b39;
					} else {
						break 'b39;
					}
				}
				cpyw((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(9472), &v204, 48);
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

/// `consolidate_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74a46501fa135b90(cx: Cx) {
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
	i2c433253ba0a6f13(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74cc143bd087a332(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: u64) -> R<1> {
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
					v44 = orr_r(splat(192u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v44, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }])))[last(&v37)] as u32));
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
						v66 = orr_r(splat(224u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]));
						v71 = orr_r(v66, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
						(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v71, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])))[last(&v61)] as u32));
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
					v87 = orr_r(splat(240u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))) }]));
					v92 = orr_r(v87, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
					v97 = orr_r(v92, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v97, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])))[last(&v83)] as u32));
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

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75147776b7ae9912(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v2: R<1>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	v2 = k;
	v29 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v31 = fla((fp as u64).wrapping_add(17920), 368);
	v32 = add64(v31, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add(0u64), iota(0), 368), [(v29.wrapping_add(0u64) as u64); 16], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(176u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(264u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(272u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(280u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(288u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(296u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(300u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(304u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(308u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(312u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(316u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(320u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(324u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(328u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(332u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(336u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(340u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(344u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(352u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(360u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	return ;
}

