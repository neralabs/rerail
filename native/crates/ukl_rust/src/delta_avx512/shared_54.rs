//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab75a739d9d8d17d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v9: u32;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v63: u32;
	let mut v65: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<1>;
	let mut v83: u32;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	let mut v188: u32;
	let mut v190: R<2>;
	let mut v193: u32;
	let mut v195: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v225: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<1>;
	let mut v257: u32;
	let mut v259: R<2>;
	let mut v262: u32;
	let mut v264: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v19 = (l64(a0)[first(&v1) & 15] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = (l64(a3)[first(&v1) & 15] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b8: {
				sta_u64(a3, v1, splat64((0i64 as i64) as u64));
				v31 = add64(a0, splat64(188u64 as u64));
				v32 = lda_u32(v31, v1);
				v34 = ceq_r(v32, splat(4294967295u32 as u32));
				v35 = and_r(v1, v34);
				v36 = bic_r(v1, v35);
				v37 = any(&v36);
				if v37 {
					'b9: {
						v43 = fla((cx.fp as u64).wrapping_add(15104), 368);
						v44 = fla((cx.fp as u64).wrapping_add(26880), 368);
						v45 = (l64(a0)[first(&v36) & 15] as u64);
						v47 = eq64(a0, splat64(v45 as u64));
						v48 = bic_r(v36, v47);
						v49 = any(&v48);
						if v49 {
							v58 = (words1(v32)[first(&v36) & 15] as u32);
							i9acd90ab7b90e434(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v36, a0, v58, 0u32, a1, 1u32, a2);
							v60 = fla((cx.fp as u64).wrapping_add(70144), 368);
							cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v36, 368);
							break 'b9;
						} else {
							v63 = (words1(v32)[first(&v36) & 15] as u32);
							iaf571f9640d162a4(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v36, v45, v63, 0u32, a1, 1u32, a2);
							v65 = fla((cx.fp as u64).wrapping_add(70144), 368);
							cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v36, 368);
							break 'b9;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(26880), &v36, 368);
					v69 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v36, v43);
					v70 = bsl_r(v36, v69, splat(4294967295u32 as u32));
					v52 = v70;
					break 'b8;
				} else {
					v52 = splat(4294967295u32 as u32);
					break 'b8;
				}
			}
			'b14: {
				v54 = cne_r(v52, splat(4294967295u32 as u32));
				v55 = and_r(v1, v54);
				v56 = any(&v55);
				if v56 {
					'b15: {
						v72 = lda_u32(v31, v55);
						v73 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v55, a0, v72, v52);
						v74 = fla((cx.fp as u64).wrapping_add(15104), 80);
						v75 = (l64(a0)[first(&v55) & 15] as u64);
						v77 = eq64(a0, splat64(v75 as u64));
						v78 = bic_r(v55, v77);
						v79 = any(&v78);
						if v79 {
							i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v55, a0, v73);
							v88 = fla((cx.fp as u64).wrapping_add(27136), 80);
							cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v55, 80);
							break 'b15;
						} else {
							ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v55, v75, v73);
							v92 = fla((cx.fp as u64).wrapping_add(27136), 80);
							cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v55, 80);
							break 'b15;
						}
					}
					v95 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v55, v74, v52, splat(2u32 as u32));
					sta_u64(a3, v55, v95);
					(v82, v83) = (v55, 1u32);
					break 'b14;
				} else {
					(v82, v83) = (v6, v9);
					break 'b14;
				}
			}
			v84 = bic_r(v1, v82);
			v85 = any(&v84);
			if v85 {
				'b22: {
					v98 = add64(a0, splat64(192u64 as u64));
					v99 = lda_u32(v98, v84);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v84, v101);
					v103 = bic_r(v84, v102);
					v104 = any(&v103);
					if v104 {
						'b23: {
							v107 = fla((cx.fp as u64).wrapping_add(15104), 368);
							v108 = fla((cx.fp as u64).wrapping_add(26880), 368);
							v109 = (l64(a0)[first(&v103) & 15] as u64);
							v111 = eq64(a0, splat64(v109 as u64));
							v112 = bic_r(v103, v111);
							v113 = any(&v112);
							if v113 {
								v122 = (words1(v99)[first(&v103) & 15] as u32);
								i9acd90ab7b90e434(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v103, a0, v122, 0u32, a1, 1u32, a2);
								v124 = fla((cx.fp as u64).wrapping_add(70144), 368);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v103, 368);
								break 'b23;
							} else {
								v127 = (words1(v99)[first(&v103) & 15] as u32);
								iaf571f9640d162a4(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v103, v109, v127, 0u32, a1, 1u32, a2);
								v129 = fla((cx.fp as u64).wrapping_add(70144), 368);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v103, 368);
								break 'b23;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(26880), &v103, 368);
						v133 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v103, v107);
						v134 = bsl_r(v103, v133, splat(4294967295u32 as u32));
						v116 = v134;
						break 'b22;
					} else {
						v116 = splat(4294967295u32 as u32);
						break 'b22;
					}
				}
				'b28: {
					v118 = cne_r(v116, splat(4294967295u32 as u32));
					v119 = and_r(v84, v118);
					v120 = any(&v119);
					if v120 {
						'b29: {
							v136 = lda_u32(v98, v119);
							v137 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v119, a0, v136, v116);
							v138 = fla((cx.fp as u64).wrapping_add(15104), 80);
							v139 = (l64(a0)[first(&v119) & 15] as u64);
							v141 = eq64(a0, splat64(v139 as u64));
							v142 = bic_r(v119, v141);
							v143 = any(&v142);
							if v143 {
								i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v119, a0, v137);
								v152 = fla((cx.fp as u64).wrapping_add(27136), 80);
								cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v119, 80);
								break 'b29;
							} else {
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v119, v139, v137);
								v156 = fla((cx.fp as u64).wrapping_add(27136), 80);
								cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v119, 80);
								break 'b29;
							}
						}
						v159 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v119, v138, v116, splat(2u32 as u32));
						sta_u64(a3, v119, v159);
						v161 = bsl_r(v119, splat(4u32 as u32), splat(v83 as u32));
						v162 = orr_r(v82, v119);
						(v146, v147) = (v162, v161);
						break 'b28;
					} else {
						(v146, v147) = (v82, splat(v83 as u32));
						break 'b28;
					}
				}
				v148 = bic_r(v84, v146);
				v149 = any(&v148);
				if v149 {
					'b36: {
						v164 = add64(a0, splat64(196u64 as u64));
						v165 = lda_u32(v164, v148);
						v167 = ceq_r(v165, splat(4294967295u32 as u32));
						v168 = and_r(v148, v167);
						v169 = bic_r(v148, v168);
						v170 = any(&v169);
						if v170 {
							'b37: {
								v173 = fla((cx.fp as u64).wrapping_add(15104), 368);
								v174 = fla((cx.fp as u64).wrapping_add(26880), 368);
								v175 = (l64(a0)[first(&v169) & 15] as u64);
								v177 = eq64(a0, splat64(v175 as u64));
								v178 = bic_r(v169, v177);
								v179 = any(&v178);
								if v179 {
									v188 = (words1(v165)[first(&v169) & 15] as u32);
									i9acd90ab7b90e434(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v169, a0, v188, 0u32, a1, 1u32, a2);
									v190 = fla((cx.fp as u64).wrapping_add(70144), 368);
									cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v169, 368);
									break 'b37;
								} else {
									v193 = (words1(v165)[first(&v169) & 15] as u32);
									iaf571f9640d162a4(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v169, v175, v193, 0u32, a1, 1u32, a2);
									v195 = fla((cx.fp as u64).wrapping_add(70144), 368);
									cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v169, 368);
									break 'b37;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(26880), &v169, 368);
							v199 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v169, v173);
							v200 = bsl_r(v169, v199, splat(4294967295u32 as u32));
							v182 = v200;
							break 'b36;
						} else {
							v182 = splat(4294967295u32 as u32);
							break 'b36;
						}
					}
					'b42: {
						v184 = cne_r(v182, splat(4294967295u32 as u32));
						v185 = and_r(v148, v184);
						v186 = any(&v185);
						if v186 {
							'b43: {
								v202 = lda_u32(v164, v185);
								v203 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v185, a0, v202, v182);
								v204 = fla((cx.fp as u64).wrapping_add(15104), 80);
								v205 = (l64(a0)[first(&v185) & 15] as u64);
								v207 = eq64(a0, splat64(v205 as u64));
								v208 = bic_r(v185, v207);
								v209 = any(&v208);
								if v209 {
									i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v185, a0, v203);
									v218 = fla((cx.fp as u64).wrapping_add(27136), 80);
									cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v185, 80);
									break 'b43;
								} else {
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v185, v205, v203);
									v222 = fla((cx.fp as u64).wrapping_add(27136), 80);
									cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(27136), &v185, 80);
									break 'b43;
								}
							}
							v225 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v185, v204, v182, splat(2u32 as u32));
							sta_u64(a3, v185, v225);
							v227 = bsl_r(v185, splat(5u32 as u32), v147);
							v228 = orr_r(v146, v185);
							(v212, v213) = (v228, v227);
							break 'b42;
						} else {
							(v212, v213) = (v146, v147);
							break 'b42;
						}
					}
					v214 = bic_r(v148, v212);
					v215 = any(&v214);
					if v215 {
						'b50: {
							v231 = lda_u32(add64(a0, splat64(200u64 as u64)), v214);
							v233 = ceq_r(v231, splat(4294967295u32 as u32));
							v234 = and_r(v214, v233);
							v235 = bic_r(v214, v234);
							v236 = any(&v235);
							if v236 {
								'b51: {
									v239 = fla((cx.fp as u64).wrapping_add(15104), 368);
									v240 = fla((cx.fp as u64).wrapping_add(26880), 368);
									v241 = (l64(a0)[first(&v235) & 15] as u64);
									v243 = eq64(a0, splat64(v241 as u64));
									v244 = bic_r(v235, v243);
									v245 = any(&v244);
									if v245 {
										v257 = (words1(v231)[first(&v235) & 15] as u32);
										i9acd90ab7b90e434(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v235, a0, v257, 0u32, a1, 1u32, a2);
										v259 = fla((cx.fp as u64).wrapping_add(70144), 368);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v235, 368);
										break 'b51;
									} else {
										v262 = (words1(v231)[first(&v235) & 15] as u32);
										iaf571f9640d162a4(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v235, v241, v262, 0u32, a1, 1u32, a2);
										v264 = fla((cx.fp as u64).wrapping_add(70144), 368);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(70144), &v235, 368);
										break 'b51;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(26880), &v235, 368);
								v268 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v235, v239);
								v269 = bsl_r(v235, v268, splat(4294967295u32 as u32));
								v248 = v269;
								break 'b50;
							} else {
								v248 = splat(4294967295u32 as u32);
								break 'b50;
							}
						}
						v250 = cne_r(v248, splat(4294967295u32 as u32));
						v251 = and_r(v214, v250);
						v252 = bsl_r(v251, splat(6u32 as u32), v213);
						v253 = orr_r(v212, v251);
						v254 = bic_r(v214, v253);
						v255 = bsl_r(v254, splat(0u32 as u32), v252);
						v41 = v255;
						break 'b5;
					} else {
						v41 = v213;
						break 'b5;
					}
				} else {
					v41 = v147;
					break 'b5;
				}
			} else {
				v41 = splat(v83 as u32);
				break 'b5;
			}
		} else {
			v39 = ib3150ed5dcdcb22f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v19, a1, a2, v23);
			v41 = v39;
			break 'b5;
		}
	}
	return v41;
}

/// `row_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaba1a51d328c658d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v21: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v11 = false;
	(v13, v14, v15, v16) = (v1, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = lda_u32(add64(a0, splat64(56u64 as u64)), v13);
				v27 = clt_r(v14, v25);
				v28 = and_r(v13, v27);
				v29 = any(&v28);
				if v29 {
					v33 = lda_u64(add64(a0, splat64(24u64 as u64)), v28);
					v36 = lda_u8(add64(v33, cat_w(v14, R([vdupq_n_u32(0); 1]))), v28);
					v37 = v36;
					v38 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a0, a1, v37);
					v39 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a2, a3, v37);
					v41 = ne64(v38, v39);
					v42 = and_r(v28, v41);
					v44 = bsl_r(v42, lt64s(v38, v39), v15);
					v45 = orr_r(v16, v42);
					v46 = bic_r(v28, v45);
					v47 = any(&v46);
					if v47 {
						v51 = bsl_r(v46, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15, v16) = (v46, v51, v44, v45);
						continue 'l1;
					} else {
						(v19, v20) = (v45, v44);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v1, v19);
		return bsl_r(v21, splat(if false { u32::MAX } else { 0 }), v20);
	}
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaba4c68d656ed8d9(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v30: R<1>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: u64;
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
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v23 = (cx.fp as u64).wrapping_add(19968);
			icd497796896c8c85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = (cx.fp as u64).wrapping_add(63488);
			core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(8192), iota(0), 368), [(v23 as u64); 16], &v0, 368);
			v28 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v18, v33);
								v50 = fla((cx.fp as u64).wrapping_add(39168), 80);
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v49);
								v52 = fla((cx.fp as u64).wrapping_add(51200), 80);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v45, 80);
								v54 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, v50, v33, splat(2u32 as u32));
								v55 = eq64(v54, splat64(a3 as u64));
								v56 = v55;
								v57 = and_r(v45, v56);
								v58 = any(&v57);
								if v58 {
									v61 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v18, v33);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v61);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v57, 80);
									v64 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, v50, v33, splat(3u32 as u32));
									v66 = bsl_r(v57, eq64(v64, splat64(a4 as u64)), v55);
									v69 = v66;
									break 'b12;
								} else {
									v69 = v55;
									break 'b12;
								}
							}
							'b15: {
								v70 = v69;
								v71 = and_r(v45, v70);
								v72 = any(&v71);
								if v72 {
									v74 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v18, v33);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v74);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v71, 80);
									v77 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, v50, v33, splat(4u32 as u32));
									v79 = bsl_r(v71, eq64(v77, a5), v69);
									v82 = v79;
									break 'b15;
								} else {
									v82 = v69;
									break 'b15;
								}
							}
							'b18: {
								v83 = v82;
								v84 = and_r(v45, v83);
								v85 = any(&v84);
								if v85 {
									v87 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v18, v33);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v87);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v84, 80);
									v90 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, v50, v33, splat(5u32 as u32));
									v92 = bsl_r(v84, (lo::<1, 2>(v90)), v34);
									v93 = orr_r(v35, v84);
									(v96, v97) = (v93, v92);
									break 'b18;
								} else {
									(v96, v97) = (v35, v34);
									break 'b18;
								}
							}
							v98 = bic_r(v45, v96);
							v99 = any(&v98);
							if v99 {
								v101 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v98, v22);
								v102 = bsl_r(v98, v101, v33);
								(v32, v33, v34, v35) = (v98, v102, v97, v96);
								continue 'l4;
							} else {
								(v38, v39) = (v96, v97);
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

/// `doc_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabd32472a7aca492(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	v3 = k;
	v9 = (cx.fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v16);
	v18 = (cx.fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (cx.fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(20224), 176);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(v13.wrapping_add(((v14 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20224)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(20232), 176);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(v17.wrapping_add(((v19 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20232)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(20240), 176);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(v24 as u64), |j| (((cx.fp as u64).wrapping_add(20240)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(20248), 176);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(v27 as u64), |j| (((cx.fp as u64).wrapping_add(20248)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(20256), 176);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(20256)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v42 = ld_u64(((cx.fp as u64).wrapping_add(20232)) as *const u8, iota(0), 176);
	i7d96f2c012fbbf37(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v3, v42, splat64(v21 as u64), add64(v28, splat64(40u64 as u64)));
	v45 = fla((cx.fp as u64).wrapping_add(26112), 176);
	cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(20224), &v3, 176);
	v47 = fla((cx.fp as u64).wrapping_add(7168), 176);
	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(26112), &v3, 176);
	v49 = fla((cx.fp as u64).wrapping_add(12800), 176);
	cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(7168), &v3, 176);
	return ;
}

/// `po_joins`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabe4dcdf5ee942e7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v3 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = i7366d6e684054dda(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v3, a0, a1, a2);
		v10 = (((v7.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v12 = ne64(v8, splat64(((v10 as i64)) as u64));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = (((v7.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v21 = bsl_r(v14, ne64(v8, splat64(((v18 as i64)) as u64)), v12);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		v25 = v24;
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v7.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v33 = bsl_r(v26, ne64(v8, splat64(((v30 as i64)) as u64)), v24);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v24;
			break 'b6;
		}
	}
	return v36;
}

/// `stats_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabfe03f727e1c264(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v4: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v41: u64;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v69: u64;
	let mut v70: R<2>;
	let mut v76: R<1>;
	let mut v86: R<1>;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v91: bool;
	let mut v93: u32;
	let mut v73: R<2>;
	'b3: {
		v4 = k;
		v19 = lda_u64(add64(a0, splat64(184u64 as u64)), v4);
		v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v4);
		v22 = fla((cx.fp as u64).wrapping_add(7168), 288);
		v23 = add64(v22, splat64(40u64 as u64));
		v24 = fla((cx.fp as u64).wrapping_add(16640), 248);
		v25 = (l64(a0)[first(&v4) & 15] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = (l64(a1)[first(&v4) & 15] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v4, v31);
		v33 = orr_r(v28, v32);
		v34 = any(&v33);
		if v34 {
			iffd52b7c67c9d701(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, a0, a1);
			v37 = fla((cx.fp as u64).wrapping_add(51712), 248);
			cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(51712), &v4, 248);
			break 'b3;
		} else {
			i1aa5f80be5c2573b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v25, v29);
			v41 = (cx.fp as u64).wrapping_add(51712);
			cpy(at((cx.fp as u64).wrapping_add(16640), iota(0), 248), [(v41 as u64); 16], &v4, 248);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(7168).wrapping_add(40u64), iota(0), 288), at((cx.fp as u64).wrapping_add(16640), iota(0), 248), &v4, 248);
	v46 = lda_u64(add64(a1, splat64(336u64 as u64)), v4);
	{ let i = words1(iota(0)); stj_u32(v4, (lo::<1, 2>(v46)), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(7172), 288);
	v51 = lda_u64(add64(a1, splat64(344u64 as u64)), v4);
	{ let i = words1(iota(0)); stj_u32(v4, (lo::<1, 2>(v51)), |j| (((cx.fp as u64).wrapping_add(7172)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v54 = fla((cx.fp as u64).wrapping_add(7176), 288);
	v56 = lda_u64(add64(a1, splat64(352u64 as u64)), v4);
	{ let i = words1(iota(0)); stj_u32(v4, (lo::<1, 2>(v56)), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v59 = fla((cx.fp as u64).wrapping_add(7180), 288);
	{ let i = words1(iota(0)); stj_u32(v4, v21, |j| (((cx.fp as u64).wrapping_add(7180)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(7184), 288);
	{ let i = words1(iota(0)); stj_u32(v4, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v63 = fla((cx.fp as u64).wrapping_add(7188), 288);
	{ let i = words1(iota(0)); stj_u32(v4, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(7188)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v66 = 0u32;
	'l4: loop {
		'b7: {
			v67 = add64(v22, splat64(24u64 as u64));
			v69 = ((v66 as u64)).wrapping_mul(4u64);
			v70 = add64(v67, splat64(v69 as u64));
			if ((v66 == 0u32)) {
				v76 = i1a2d304dda1d6ead(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v23);
				v86 = v76;
				break 'b7;
			} else {
				v79 = ld_u32(((cx.fp as u64).wrapping_add(7168).wrapping_add((v69 as u64))) as *const u8, iota(0), 288);
				v84 = lda_u32(add64(a1, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v86 = v84;
				break 'b7;
			}
		}
		'b12: {
			{ let i = words1(iota(0)); stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v86, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add(24u64).wrapping_add((v69 as u64))).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
			v91 = any(&v4);
			if v91 {
				v93 = v66.wrapping_add(1u32);
				if v91 {
					if ((v93 < 3u32)) {
						v66 = v93;
						continue 'l4;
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
		v73 = fla((cx.fp as u64).wrapping_add(25088), 288);
		cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(7168), &v4, 288);
		return ;
	}
}

/// `consolidate_passes_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac01cc31f11d96b6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v167: R<1>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v163: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v43 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66) = (v60, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v67 = any(&v65);
				if v67 {
					v71 = clt_r(v66, splat(v45 as u32));
					v72 = and_r(v65, v71);
					v73 = any(&v72);
					if v73 {
						'b13: {
							v79 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v81 = mul64(cat_w(v79, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v82 = add64(splat64(a4 as u64), v81);
							v83 = add64(splat64(a5 as u64), v81);
							v86 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v87 = add64(v82, splat64(v86 as u64));
							v88 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))) as *const u8, ix_on(v72, v79), 4);
							v89 = ceq_r(v88, splat(0u32 as u32));
							v90 = v89;
							v91 = bic_r(v72, v90);
							v92 = any(&v91);
							if v92 {
								v96 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v91, v79), 4);
								v97 = cne_r(v96, splat(0u32 as u32));
								v98 = v97;
								v99 = bic_r(v91, v98);
								v101 = ld_u32(base_on(&v99, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v99, v79), 4);
								v104 = bsl_r(v91, orr_r(v97, cne_r(v101, splat(0u32 as u32))), v89);
								v107 = v104;
								break 'b13;
							} else {
								v107 = v89;
								break 'b13;
							}
						}
						'b16: {
							v108 = v107;
							v109 = and_r(v72, v108);
							v110 = any(&v109);
							if v110 {
								v112 = (l64(v82)[first(&v109) & 15] as u64);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v112, a3, 0u32);
								v116 = v109;
								break 'b16;
							} else {
								v116 = v35;
								break 'b16;
							}
						}
						'b21: {
							v117 = bic_r(v72, v116);
							v118 = bic_r(v117, v59);
							v119 = any(&v118);
							if v119 {
								'b22: {
									v124 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v127 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 1])));
									v128 = (l64(v124)[first(&v118) & 15] as u64);
									v129 = (l64(v127)[first(&v118) & 15] as u64);
									v130 = (l64(v82)[first(&v118) & 15] as u64);
									v131 = (l64(v83)[first(&v118) & 15] as u64);
									v132 = ib00ca7ae73324f47(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v51, v128, v129, a3, v130, v131);
									v133 = v132;
									v134 = bic_r(v118, v133);
									{ let i = words1(v79); stj_u32(v118, bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v137 = and_r(v118, v133);
									v138 = any(&v137);
									if v138 {
										v146 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v147 = add64(v82, splat64(v146 as u64));
										v148 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))) as *const u8, ix_on(v137, v79), 4);
										{ let i = words1(v79); stj_u32(v137, add_r(v148, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v138 {
										v154 = (l64(v124)[first(&v137) & 15] as u64);
										v155 = (l64(v127)[first(&v137) & 15] as u64);
										v156 = (l64(v82)[first(&v137) & 15] as u64);
										v157 = (l64(v83)[first(&v137) & 15] as u64);
										v158 = id00347b5742fb46d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v51, v154, v155, a3, v156, v157);
										v161 = v158;
										break 'b27;
									} else {
										v161 = splat(v43 as u32);
										break 'b27;
									}
								}
								v163 = (words1(bsl_r(v134, splat(0u32 as u32), v161))[first(&v118) & 15] as u32);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v130, a3, v163);
								break 'b21;
							} else {
								break 'b21;
							}
						}
						v141 = bic_r(v72, v59);
						v142 = any(&v141);
						if v142 {
							v167 = bsl_r(v141, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66) = (v141, v167);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			if v61 {
				i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `work_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac65ed64d893059b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: u32;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	v1 = k;
	v8 = fla((cx.fp as u64).wrapping_add(512), 64);
	v9 = (!63u32);
	{ let i = words1(iota(0)); stj_u64(v1, add64(a0, splat64(((((623u32 & v9)) as u64)) as u64)), |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(520), 64);
	{ let i = words1(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v16 = fla((cx.fp as u64).wrapping_add(524), 64);
	{ let i = words1(iota(0)); stj_u32(v1, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(528), 64);
	{ let i = words1(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = mul_r(splat(4u32 as u32), a1);
	v26 = and_r(add_r(add_r(splat(64u32 as u32), v23), splat(63u32 as u32)), splat(v9 as u32));
	v27 = fla((cx.fp as u64).wrapping_add(532), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64).wrapping_add(532)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = and_r(add_r(add_r(v26, v23), splat(63u32 as u32)), splat(v9 as u32));
	v32 = fla((cx.fp as u64).wrapping_add(536), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(536)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = and_r(add_r(add_r(v31, v23), splat(63u32 as u32)), splat(v9 as u32));
	v37 = fla((cx.fp as u64).wrapping_add(540), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64).wrapping_add(540)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = ld_u32(((cx.fp as u64).wrapping_add(524)) as *const u8, iota(0), 64);
	v44 = and_r(add_r(add_r(v36, mul_r(splat(4u32 as u32), add_r(v39, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v45 = fla((cx.fp as u64).wrapping_add(544), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64).wrapping_add(544)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v47 = ld_u32(((cx.fp as u64).wrapping_add(524)) as *const u8, iota(0), 64);
	v52 = and_r(add_r(add_r(v44, mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v53 = fla((cx.fp as u64).wrapping_add(548), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v52, |j| (((cx.fp as u64).wrapping_add(548)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v57 = and_r(add_r(add_r(v52, v23), splat(63u32 as u32)), splat(v9 as u32));
	v58 = fla((cx.fp as u64).wrapping_add(552), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v57, |j| (((cx.fp as u64).wrapping_add(552)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = and_r(add_r(add_r(v57, v23), splat(63u32 as u32)), splat(v9 as u32));
	v63 = fla((cx.fp as u64).wrapping_add(556), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v62, |j| (((cx.fp as u64).wrapping_add(556)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v67 = and_r(add_r(add_r(v62, v23), splat(63u32 as u32)), splat(v9 as u32));
	v68 = fla((cx.fp as u64).wrapping_add(560), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64).wrapping_add(560)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v74 = and_r(add_r(add_r(v67, v71), splat(63u32 as u32)), splat(v9 as u32));
	v75 = fla((cx.fp as u64).wrapping_add(564), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v74, |j| (((cx.fp as u64).wrapping_add(564)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v79 = and_r(add_r(add_r(v74, v23), splat(63u32 as u32)), splat(v9 as u32));
	v80 = fla((cx.fp as u64).wrapping_add(568), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v79, |j| (((cx.fp as u64).wrapping_add(568)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v84 = and_r(add_r(add_r(v79, v71), splat(63u32 as u32)), splat(v9 as u32));
	v85 = fla((cx.fp as u64).wrapping_add(572), 64);
	{ let i = words1(iota(0)); stj_u32(v1, v84, |j| (((cx.fp as u64).wrapping_add(572)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = fla((cx.fp as u64).wrapping_add(3072), 64);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(512), &v1, 64);
	return ;
}

/// `k0_args`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac9773591133e8a6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: R<1>, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v32: R<1>;
	let mut v51: i64;
	let mut v52: i64;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(40u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = i5f337073de601b2c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i034954b7063952bb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							v52 = (a2 as i64);
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							i1bd4e8fce911cd63(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, splat64(v51 as u64), splat64(v52 as u64), v53, splat64(v54 as u64), v57, cat_w(v24, R([vdupq_n_u32(0); 1])));
							v60 = i16b2a99af9f68113(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a0, a1, v24, a5);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = ia26685167d72c7ef(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, a0, a4, v24);
						v75 = bsl_r(v71, v74, v24);
						(v23, v24, v25, v26, v27) = (v71, v75, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `order_rank_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaca33a1be4839212(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	v4 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v4, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v4, v92);
		v94 = bic_r(v4, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v107 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i03e267de8ec0e72b(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v47, v61, v64);
			v109 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v94, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v94, 144);
			v113 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v114 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v47, v113);
			v115 = i4946b475a37ed503(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v106);
			v116 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v118 = (((cx.fp as u64).wrapping_add(20076).wrapping_add(first(&v94) as u64 * 144)) as *const u32).read_unaligned();
			v119 = if8f652ee3f84afa3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v106, v118, v75);
			v121 = add_r(v115, mul_r(splat(4u32 as u32), v119));
			v123 = add64(splat64(v114 as u64), cat_w(v121, R([vdupq_n_u32(0); 1])));
			v124 = fla((cx.fp as u64).wrapping_add(20012), 144);
			v125 = ld_u32(((cx.fp as u64).wrapping_add(20012)) as *const u8, iota(0), 144);
			{ let i = words1(v121); stj_u32(v94, add_r(v125, v75), |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_ranges_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacbe02ee8225bbda(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	'b3: {
		v2 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v11 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, true);
		v13 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v16 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v22 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v27);
		v29 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v31 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v33 = lda_u32(add64(v31, splat64(8u64 as u64)), v2);
		v35 = cne_r(v33, splat(0u32 as u32));
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			v39 = fla((cx.fp as u64).wrapping_add(39936), 216);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(7424), &v36, 216);
			v41 = fla((cx.fp as u64).wrapping_add(40120), 216);
			v42 = ld_u64(((cx.fp as u64).wrapping_add(40120)) as *const u8, iota(0), 216);
			v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v36);
			v45 = add_r(v44, splat(8u32 as u32));
			v46 = fla((cx.fp as u64).wrapping_add(25600), 216);
			ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v36, v10);
			v48 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v36, 216);
			v50 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v51 = fla((cx.fp as u64).wrapping_add(32512), 216);
			ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v36, v10);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v36, 216);
			v55 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v56 = add_r(v50, v55);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v36, 64);
			v58 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v60 = lda_u32(add64(v58, splat64(4u64 as u64)), v36);
			v61 = mul_r(v56, v60);
			v63 = cgt_r(v45, v61);
			v64 = bic_r(v36, v63);
			v66 = bsl_r(v36, bsl_r(v64, v61, v45), splat(0u32 as u32));
			v69 = v66;
			break 'b3;
		} else {
			v69 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v69;
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacd48d77025f19e4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i44159b17c9ab96da(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacd89418600048fe(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<2>;
	v0 = k;
	v10 = (l64(a0)[first(&v0) & 15] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v24 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
			sta_u32(v48, v29, (lo::<1, 2>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		i85083f27229e644e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
		return ;
	}
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacd9ade4c6efd607(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v47: u32;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v94: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<1>;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<2>;
	let mut v166: R<1>;
	let mut v169: u64;
	let mut v176: u64;
	let mut v174: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v38 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, v37, 4u32);
		v39 = lo::<1, 2>(v38);
		v41 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, add_r(v37, splat(4u32 as u32)), 4u32);
		v42 = lo::<1, 2>(v41);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = sub_r(splat(v47.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v37);
		v52 = clt_r(splat(4u32 as u32), v50);
		v53 = bic_r(v5, v52);
		v54 = bsl_r(v53, v50, splat(4u32 as u32));
		v56 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v58 = ceq_r(v56, splat(0u32 as u32));
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			v64 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v66 = clt_r(v64, v42);
			v67 = bic_r(v59, v66);
			v69 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v59, a0, v29, bsl_r(v67, v42, v64), 2u32);
			v71 = bsl_r(v59, (lo::<1, 2>(v69)), splat(0u32 as u32));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v76 = add_r(v39, mul_r(splat(2u32 as u32), v56));
	v78 = clt_r(v76, v42);
	v79 = bic_r(v5, v78);
	v81 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v79, v42, v76), 2u32);
	v82 = lo::<1, 2>(v81);
	v84 = add_r(v39, mul_r(splat(2u32 as u32), v54));
	v87 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
	(v89, v90, v91) = (v5, v74, v74);
	'l4: loop {
		'b9: {
			v92 = any(&v89);
			if v92 {
				v124 = clt_r(v90, v82);
				v125 = and_r(v89, v124);
				v126 = any(&v125);
				if v126 {
					v129 = add_r(v84, v90);
					v131 = clt_r(v129, v42);
					v132 = bic_r(v125, v131);
					v134 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v125, a0, v29, bsl_r(v132, v42, v129), 8u32);
					v135 = orr_r(v134, splat64(9259542123273814144u64 as u64));
					v138 = sub64(v135, and_r(v87, splat64(((!9259542123273814144u64)) as u64)));
					v140 = and_r(mvn_r(v134), v87);
					v142 = mvn_r(eor_r(v134, v87));
					v146 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v140, and_r(v142, mvn_r(v138))));
					v147 = sub_r(v82, v90);
					v149 = cge_r(v147, splat(8u32 as u32));
					v150 = bic_r(v125, v149);
					v158 = bsl_w(v150, and_r(v146, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v147), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v146);
					v159 = { let w0 = l64(v158); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v162 = bsl_r(v125, add_r(v91, (lo::<1, 2>(v159))), v91);
					if v126 {
						v166 = bsl_r(v125, add_r(v90, splat(8u32 as u32)), v90);
						(v89, v90, v91) = (v125, v166, v162);
						continue 'l4;
					} else {
						v94 = v162;
						break 'b9;
					}
				} else {
					v94 = v91;
					break 'b9;
				}
			} else {
				v94 = v91;
				break 'b9;
			}
		}
		'b14: {
			v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v106 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v54, splat(1u32 as u32))));
			v108 = clt_r(v106, v42);
			v109 = bic_r(v5, v108);
			v111 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v109, v42, v106), 2u32);
			v113 = add_r(v84, (lo::<1, 2>(v111)));
			v115 = add_r(v113, mul_r(v94, splat(v103 as u32)));
			v117 = clt_r(v115, v42);
			v118 = bic_r(v5, v117);
			v120 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v118, v42, v115), 8u32);
			if ((v103 >= 8u32)) {
				v169 = (!0u64);
				v176 = v169;
				break 'b14;
			} else {
				v174 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v176 = v174;
				break 'b14;
			}
		}
		return and_r(v120, splat64(v176 as u64));
	}
}

/// `sort_items`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad9bb33e176f96e4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64) -> R<1> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	'b3: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v18 = iebcd26d8aa7bea1f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
		v20 = ceq_r(v18, R([vdupq_n_u32(0); 1]));
		v21 = and_r(v8, v20);
		v22 = any(&v21);
		if v22 {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			(v28, v29) = (v21, 0u32);
			break 'b3;
		} else {
			(v28, v29) = (v12, v15);
			break 'b3;
		}
	}
	'b6: {
		v30 = bic_r(v8, v28);
		v31 = any(&v30);
		if v31 {
			v33 = lda_u64(a1, v30);
			sta_u32(add64(v33, splat64(8u64 as u64)), v30, splat(0u32 as u32));
			v36 = lda_u64(a1, v30);
			sta_u32(add64(v36, splat64(12u64 as u64)), v30, splat(64u32 as u32));
			sta_u32(add64(v36, splat64(16u64 as u64)), v30, splat(0u32 as u32));
			v41 = lda_u64(a1, v30);
			sta_u32(add64(v41, splat64(24u64 as u64)), v30, splat(64u32 as u32));
			sta_u32(add64(v41, splat64(28u64 as u64)), v30, splat(0u32 as u32));
			v46 = lda_u64(a1, v30);
			sta_u32(add64(v46, splat64(32u64 as u64)), v30, splat(64u32 as u32));
			sta_u32(add64(v46, splat64(36u64 as u64)), v30, splat(0u32 as u32));
			v52 = lda_u32(add64(a0, splat64(212u64 as u64)), v30);
			v53 = bsl_r(v30, v52, splat(v29 as u32));
			v56 = v53;
			break 'b6;
		} else {
			v56 = splat(v29 as u32);
			break 'b6;
		}
	}
	return v56;
}

/// `named_blocks_named_blocks_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadbb761cb165dc11(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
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
	let mut v80: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v106: R<1>;
	let mut v103: u32;
	let mut v104: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: u32;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v123: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v120: R<1>;
	let mut v139: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v208: u32;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: u64;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v239: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: u64;
	let mut v252: u32;
	let mut v253: R<2>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v262: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v241: u32;
	let mut v278: R<1>;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(8704);
	v55 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a5, a3, a29);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v80 = a29.wrapping_sub(v64);
			v82 = ceq_r(a30, splat(0u32 as u32));
			v83 = and_r(v6, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v86 = a27.wrapping_add(0u64);
					v91 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v80 >= v91);
					if v92 {
						v106 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v103 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v104 = (v103 != 0u32);
							if v104 {
								v119 = splat(if v104 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v115 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v117 = bsl_r(v83, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
								v119 = v117;
								break 'b13;
							}
						}
						v120 = bsl_r(v83, v119, splat(if v92 { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b8;
					}
				}
				v107 = v106;
				v108 = bic_r(v83, v107);
				v110 = (words1(bsl_r(v108, splat(0u32 as u32), splat(1u32 as u32)))[first(&v83) & 15] as u32);
				(((v86 as u64)) as *mut u32).write_unaligned(v110);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v97 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v98 = (v97 != 0u32);
		if v98 {
			return ;
		} else {
			v123 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v71 as u64) as *const u8, (v123 as u64) as *mut u8, 40);
			v126 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v127 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v54, v126);
			v129 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v54, v129);
			v131 = (((v123 as u64)) as *const u64).read_unaligned();
			v132 = (v131 as u32);
			v133 = i6f9f077f8e7d8dc7(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v54, v132);
			(v135, v136, v137, v138) = (v6, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v139 = any(&v135);
					if v139 {
						v150 = clt_r(v136, v133);
						v151 = and_r(v135, v150);
						v152 = any(&v151);
						if v152 {
							'b22: {
								v155 = add_r(v136, a30);
								v156 = fla((cx.fp as u64).wrapping_add(24320), 12);
								zrob((cx.fp as u64).wrapping_add(24320), &v151, 12);
								{ let i = words1(iota(0)); stj_u32(v151, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24320)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
								v159 = fla((cx.fp as u64).wrapping_add(24324), 12);
								{ let i = words1(iota(0)); stj_u32(v151, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24324)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
								v161 = fla((cx.fp as u64).wrapping_add(24328), 12);
								{ let i = words1(iota(0)); stj_u32(v151, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(24328)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
								v163 = clt_r(v155, v133);
								v164 = v163;
								v165 = and_r(v151, v164);
								v166 = any(&v165);
								if v166 {
									v169 = i7df670743dcc904d(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v165, v54, v132, v155);
									v170 = bsl_r(v165, v169, v163);
									v173 = v170;
									break 'b22;
								} else {
									v173 = v163;
									break 'b22;
								}
							}
							'b25: {
								v174 = v173;
								v175 = and_r(v151, v174);
								v176 = any(&v175);
								if v176 {
									v178 = i3c46b19e26643acb(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v175, splat64(v54 as u64), splat64(v123 as u64), v155, v156);
									v179 = bsl_r(v175, v178, splat(0u32 as u32));
									v182 = v179;
									break 'b25;
								} else {
									v182 = splat(0u32 as u32);
									break 'b25;
								}
							}
							'b29: {
								v183 = and_r(v182, splat(1u32 as u32));
								v186 = add_r(v183, and_r(R(core::array::from_fn(|r| vshlq_u32(v182.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
								v189 = add_r(v186, and_r(R(core::array::from_fn(|r| vshlq_u32(v182.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
								v192 = and_r(v173, cne_r(and_r(v182, splat(3u32 as u32)), splat(3u32 as u32)));
								v193 = fla((cx.fp as u64).wrapping_add(25856), 8);
								v194 = fla((cx.fp as u64).wrapping_add(26112), 8);
								i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v151, v189, a30, a31, a27);
								v196 = fla((cx.fp as u64).wrapping_add(31232), 8);
								cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(31232), &v151, 8);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(26112), &v151, 8);
								v199 = fla((cx.fp as u64).wrapping_add(26368), 8);
								v200 = v192;
								v201 = bic_r(v151, v200);
								v202 = bsl_r(v201, splat(0u32 as u32), splat(1u32 as u32));
								v203 = fla((cx.fp as u64).wrapping_add(26624), 8);
								i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v151, v202, a30, a31, a27);
								cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(31232), &v151, 8);
								cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(26624), &v151, 8);
								if v152 {
									(v208, v209) = (0u32, splat(0u32 as u32));
									'l28: loop {
										'b34: {
											v213 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v182.0[r], vdupq_n_s32(-(((v208 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
											v214 = and_r(v151, v213);
											v215 = any(&v214);
											if v215 {
												v222 = ld_u32(((cx.fp as u64).wrapping_add(25856)) as *const u8, iota(0), 8);
												v223 = add_r(v137, v222);
												v225 = bsl_r(v214, add_r(v209, splat(1u32 as u32)), v209);
												v226 = add_r(v223, v209);
												v228 = ((v208 as u64)).wrapping_mul(4u64);
												v230 = ld_u32(((cx.fp as u64).wrapping_add(24320).wrapping_add((v228 as u64))) as *const u8, iota(0), 12);
												v231 = cat_w(v230, R([vdupq_n_u32(0); 1]));
												v233 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v226));
												{ let i = words1(v233); stj_u64(v214, v231, |j| ((0u64.wrapping_add((v127 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v239 = v225;
												break 'b34;
											} else {
												v239 = v209;
												break 'b34;
											}
										}
										if v152 {
											v241 = v208.wrapping_add(1u32);
											if v152 {
												if ((v241 < 3u32)) {
													(v208, v209) = (v241, v239);
													continue 'l28;
												} else {
													break 'b29;
												}
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
								} else {
									break 'b29;
								}
							}
							'b35: {
								v217 = and_r(v151, v200);
								v218 = any(&v217);
								if v218 {
									v249 = ld_u32(((cx.fp as u64).wrapping_add(26368)) as *const u8, iota(0), 8);
									v250 = add_r(v138, v249);
									v251 = (cx.fp as u64).wrapping_add(21012);
									v252 = (((v251 as u64)) as *const u32).read_unaligned();
									v253 = fla((cx.fp as u64).wrapping_add(28160), 176);
									cpy(at((cx.fp as u64).wrapping_add(28160), iota(0), 176), [(v54 as u64); 16], &v217, 176);
									v255 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v217, v253, splat(v132 as u32), v155);
									v256 = fla((cx.fp as u64).wrapping_add(34560), 80);
									i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v217, v253, v255);
									v258 = fla((cx.fp as u64).wrapping_add(46592), 80);
									cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v217, 80);
									v260 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v217, v256, v155, splat(v252 as u32));
									v262 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v250));
									{ let i = words1(v262); stj_u64(v217, v260, |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b35;
								} else {
									break 'b35;
								}
							}
							v268 = fla((cx.fp as u64).wrapping_add(25860), 8);
							v269 = ld_u32(((cx.fp as u64).wrapping_add(25860)) as *const u8, iota(0), 8);
							v271 = bsl_r(v151, add_r(v137, v269), v137);
							v272 = fla((cx.fp as u64).wrapping_add(26372), 8);
							v273 = ld_u32(((cx.fp as u64).wrapping_add(26372)) as *const u8, iota(0), 8);
							v275 = bsl_r(v151, add_r(v138, v273), v138);
							if v152 {
								v278 = bsl_r(v151, add_r(v136, splat(a31 as u32)), v136);
								(v135, v136, v137, v138) = (v151, v278, v271, v275);
								continue 'l14;
							} else {
								(v141, v142) = (v271, v275);
								break 'b19;
							}
						} else {
							(v141, v142) = (v137, v138);
							break 'b19;
						}
					} else {
						(v141, v142) = (v137, v138);
						break 'b19;
					}
				}
				v144 = (words1(v141)[first(&v6) & 15] as u32);
				v145 = ic4e945a6c6f96531(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v127, v144, a30, a31, a27);
				v146 = (words1(v142)[first(&v6) & 15] as u32);
				v147 = ic4e945a6c6f96531(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v6, v130, v146, a30, a31, a27);
				return ;
			}
		}
	}
}

/// `ch_fn_swap`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadff19ac506ca056(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v13: R<1>;
	v0 = k;
	v10 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32));
	v13 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	return cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae2a99fcdb021095(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v56: R<2>;
	'b5: {
		v1 = k;
		v7 = 0i64;
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(176u64 as u64));
				v17 = lda_u64(v16, v1);
				v20 = lda_u32(add64(v17, cat_w(a1, R([vdupq_n_u32(0); 1]))), v1);
				v22 = ceq_r(v20, splat(2u32 as u32));
				v23 = and_r(v1, v22);
				v24 = bic_r(v1, v22);
				v25 = any(&v23);
				if v25 {
					v31 = lda_u64(v16, v23);
					v35 = lda_u32(add64(v31, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v23);
					v36 = ieb315366e6982525(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v23, a0, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v40 = any(&v24);
			if v40 {
				v42 = lda_u64(v16, v24);
				v46 = lda_u32(add64(v42, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
				v51 = lda_u32(add64(v42, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v56 = bsl_w(v24, orr_r(v47, shl64(cat_w(v51, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v39);
				v29 = v56;
				break 'b5;
			} else {
				v29 = v39;
				break 'b5;
			}
		} else {
			v27 = i75e373fcdd7eaa11(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `cache_index_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae679312cf617f60(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v55: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: bool;
	let mut v81: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v90: u32;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v4 = k;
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
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v55 = v34.wrapping_add(1u32);
				if v48 {
					if ((v55 < 4u32)) {
						v34 = v55;
						continue 'l4;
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
		v50 = (((v40 as u64)) as *const u32).read_unaligned();
		v51 = i9a88bce65e9e1bb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
		v52 = v25.wrapping_sub(1u32);
		v53 = (v51 & v52);
		(v63, v64) = (v4, v53);
		'l12: loop {
			'b17: {
				v65 = any(&v63);
				if v65 {
					v81 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
					v83 = splat(if ((v81 != 0u32)) { u32::MAX } else { 0 });
					v84 = and_r(v63, v83);
					v85 = any(&v84);
					if v85 {
						v90 = if any(&v84) { ((v64.wrapping_add(1u32) & v52)) } else { v64 };
						(v63, v64) = (v84, v90);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
			v72 = a0.wrapping_add(368u64);
			v73 = (((v72 as u64)) as *const u64).read_unaligned();
			(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_add(1u64));
			return ;
		}
	}
}

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaea0dad964e8fb96(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: u32;
	let mut v143: u32;
	let mut v151: u32;
	let mut v146: u32;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v164: u32;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v174: u64;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: u32;
	let mut v197: u32;
	let mut v179: u32;
	let mut v205: u32;
	let mut v200: u32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v218: u32;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u64;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v247: u32;
	let mut v251: u32;
	let mut v233: u32;
	let mut v259: u32;
	let mut v254: u32;
	let mut v261: u32;
	let mut v262: u64;
	let mut v263: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v272: u32;
	let mut v275: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v278: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u64;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v299: u32;
	let mut v301: u32;
	let mut v305: u32;
	let mut v287: u32;
	let mut v313: u32;
	let mut v308: u32;
	let mut v315: u32;
	let mut v316: u64;
	let mut v317: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v326: u32;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v332: u64;
	let mut v333: u32;
	let mut v334: u64;
	let mut v336: u64;
	let mut v349: u64;
	let mut v350: u32;
	let mut v351: u64;
	let mut v353: u32;
	let mut v355: u32;
	let mut v359: u32;
	let mut v341: u32;
	let mut v367: u32;
	let mut v362: u32;
	let mut v369: u32;
	let mut v370: u64;
	let mut v371: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v380: u32;
	let mut v383: u64;
	let mut v384: u32;
	let mut v385: u64;
	let mut v386: u64;
	let mut v387: u32;
	let mut v388: u64;
	let mut v390: u64;
	let mut v403: u64;
	let mut v404: u32;
	let mut v405: u64;
	let mut v407: u32;
	let mut v409: u32;
	let mut v413: u32;
	let mut v395: u32;
	let mut v421: u32;
	let mut v416: u32;
	let mut v423: u32;
	let mut v424: u64;
	let mut v425: u32;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v434: u32;
	let mut v437: u64;
	let mut v438: u32;
	let mut v439: u64;
	let mut v440: u64;
	let mut v441: u32;
	let mut v442: u64;
	let mut v444: u64;
	let mut v457: u64;
	let mut v458: u32;
	let mut v459: u64;
	let mut v461: u32;
	let mut v463: u32;
	let mut v467: u32;
	let mut v449: u32;
	let mut v475: u32;
	let mut v470: u32;
	let mut v477: u32;
	let mut v478: u64;
	let mut v479: u32;
	let mut v482: u64;
	let mut v483: u32;
	let mut v484: u64;
	let mut v488: u32;
	let mut v491: u64;
	let mut v492: u32;
	let mut v493: u64;
	let mut v494: u64;
	let mut v495: u32;
	let mut v496: u64;
	let mut v498: u64;
	let mut v511: u64;
	let mut v512: u32;
	let mut v513: u64;
	let mut v515: u32;
	let mut v517: u32;
	let mut v521: u32;
	let mut v503: u32;
	let mut v524: u32;
	let mut v526: u32;
	let mut v527: u64;
	let mut v528: u32;
	let mut v531: u64;
	let mut v532: u32;
	let mut v533: u64;
	let mut v537: u32;
	let mut v540: u64;
	let mut v541: u32;
	let mut v542: u64;
	let mut v543: u64;
	let mut v544: u32;
	let mut v545: u64;
	let mut v547: u64;
	let mut v552: u32;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(16u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v13, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v107 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v108 = (v107 != 0u32);
					if v108 {
						v123 = splat(if v108 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v121 = bsl_r(v103, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
						v123 = v121;
						break 'b8;
					}
				}
				v124 = bsl_r(v103, v123, v101);
				v111 = v124;
				break 'b7;
			} else {
				v111 = v101;
				break 'b7;
			}
		}
		v112 = v111;
		v113 = and_r(v13, v112);
		v114 = bic_r(v13, v113);
		v115 = any(&v114);
		if v115 {
			'b15: {
				v126 = v84.wrapping_add(16u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v127.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v133 = v81.wrapping_add(52u64);
						v134 = (((v133 as u64)) as *const u32).read_unaligned();
						v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v134);
						v137 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v139 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v143 = v137.wrapping_add(128u32.wrapping_mul(v139.wrapping_mul(8u32).wrapping_add(0u32)));
						if v115 {
							v151 = 0u32;
							'l16: loop {
								v153 = (((v81.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v153);
								v155 = 4u32.wrapping_mul(v151);
								v158 = v154.wrapping_add(((344u32.wrapping_add(v155) as u64)));
								v159 = (((v133 as u64)) as *const u32).read_unaligned();
								v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v159);
								v164 = (((v160.wrapping_add(((v143.wrapping_add(v155) as u64))) as u64)) as *const u32).read_unaligned();
								(((v158 as u64)) as *mut u32).write_unaligned(v164);
								if v115 {
									v179 = v151.wrapping_add(1u32);
									if v115 {
										if ((v179 < 32u32)) {
											v151 = v179;
											continue 'l16;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					}
					v167 = v81.wrapping_add(20u64);
					v168 = (((v167 as u64)) as *const u32).read_unaligned();
					v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v168);
					v170 = (((v67 as u64)) as *const u64).read_unaligned();
					v171 = (((v167 as u64)) as *const u32).read_unaligned();
					v172 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v170, v171);
					v174 = (((v172.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v169, v174);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v146 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v146.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v187 = v81.wrapping_add(52u64);
						v188 = (((v187 as u64)) as *const u32).read_unaligned();
						v189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v188);
						v191 = (((v189.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v193 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v197 = v191.wrapping_add(128u32.wrapping_mul(v193.wrapping_mul(8u32).wrapping_add(1u32)));
						if v115 {
							v205 = 0u32;
							'l27: loop {
								v207 = (((v81.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v208 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v207);
								v209 = 4u32.wrapping_mul(v205);
								v212 = v208.wrapping_add(((344u32.wrapping_add(v209) as u64)));
								v213 = (((v187 as u64)) as *const u32).read_unaligned();
								v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v213);
								v218 = (((v214.wrapping_add(((v197.wrapping_add(v209) as u64))) as u64)) as *const u32).read_unaligned();
								(((v212 as u64)) as *mut u32).write_unaligned(v218);
								if v115 {
									v233 = v205.wrapping_add(1u32);
									if v115 {
										if ((v233 < 32u32)) {
											v205 = v233;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					v221 = v81.wrapping_add(24u64);
					v222 = (((v221 as u64)) as *const u32).read_unaligned();
					v223 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v222);
					v224 = (((v67 as u64)) as *const u64).read_unaligned();
					v225 = (((v221 as u64)) as *const u32).read_unaligned();
					v226 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v224, v225);
					v228 = (((v226.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v223, v228);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v200 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v200.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v241 = v81.wrapping_add(52u64);
						v242 = (((v241 as u64)) as *const u32).read_unaligned();
						v243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v242);
						v245 = (((v243.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v247 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v251 = v245.wrapping_add(128u32.wrapping_mul(v247.wrapping_mul(8u32).wrapping_add(2u32)));
						if v115 {
							v259 = 0u32;
							'l40: loop {
								v261 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v262 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v261);
								v263 = 4u32.wrapping_mul(v259);
								v266 = v262.wrapping_add(((344u32.wrapping_add(v263) as u64)));
								v267 = (((v241 as u64)) as *const u32).read_unaligned();
								v268 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v267);
								v272 = (((v268.wrapping_add(((v251.wrapping_add(v263) as u64))) as u64)) as *const u32).read_unaligned();
								(((v266 as u64)) as *mut u32).write_unaligned(v272);
								if v115 {
									v287 = v259.wrapping_add(1u32);
									if v115 {
										if ((v287 < 32u32)) {
											v259 = v287;
											continue 'l40;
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
						} else {
							break 'b41;
						}
					}
					v275 = v81.wrapping_add(28u64);
					v276 = (((v275 as u64)) as *const u32).read_unaligned();
					v277 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v276);
					v278 = (((v67 as u64)) as *const u64).read_unaligned();
					v279 = (((v275 as u64)) as *const u32).read_unaligned();
					v280 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v278, v279);
					v282 = (((v280.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v277, v282);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v254 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v254.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v295 = v81.wrapping_add(52u64);
						v296 = (((v295 as u64)) as *const u32).read_unaligned();
						v297 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v296);
						v299 = (((v297.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v301 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v305 = v299.wrapping_add(128u32.wrapping_mul(v301.wrapping_mul(8u32).wrapping_add(3u32)));
						if v115 {
							v313 = 0u32;
							'l53: loop {
								v315 = (((v81.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v316 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v315);
								v317 = 4u32.wrapping_mul(v313);
								v320 = v316.wrapping_add(((344u32.wrapping_add(v317) as u64)));
								v321 = (((v295 as u64)) as *const u32).read_unaligned();
								v322 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v321);
								v326 = (((v322.wrapping_add(((v305.wrapping_add(v317) as u64))) as u64)) as *const u32).read_unaligned();
								(((v320 as u64)) as *mut u32).write_unaligned(v326);
								if v115 {
									v341 = v313.wrapping_add(1u32);
									if v115 {
										if ((v341 < 32u32)) {
											v313 = v341;
											continue 'l53;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					}
					v329 = v81.wrapping_add(32u64);
					v330 = (((v329 as u64)) as *const u32).read_unaligned();
					v331 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v330);
					v332 = (((v67 as u64)) as *const u64).read_unaligned();
					v333 = (((v329 as u64)) as *const u32).read_unaligned();
					v334 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v332, v333);
					v336 = (((v334.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v331, v336);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v308 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v308.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v349 = v81.wrapping_add(52u64);
						v350 = (((v349 as u64)) as *const u32).read_unaligned();
						v351 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v350);
						v353 = (((v351.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v355 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v359 = v353.wrapping_add(128u32.wrapping_mul(v355.wrapping_mul(8u32).wrapping_add(4u32)));
						if v115 {
							v367 = 0u32;
							'l66: loop {
								v369 = (((v81.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v370 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v369);
								v371 = 4u32.wrapping_mul(v367);
								v374 = v370.wrapping_add(((344u32.wrapping_add(v371) as u64)));
								v375 = (((v349 as u64)) as *const u32).read_unaligned();
								v376 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v375);
								v380 = (((v376.wrapping_add(((v359.wrapping_add(v371) as u64))) as u64)) as *const u32).read_unaligned();
								(((v374 as u64)) as *mut u32).write_unaligned(v380);
								if v115 {
									v395 = v367.wrapping_add(1u32);
									if v115 {
										if ((v395 < 32u32)) {
											v367 = v395;
											continue 'l66;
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
						} else {
							break 'b67;
						}
					}
					v383 = v81.wrapping_add(36u64);
					v384 = (((v383 as u64)) as *const u32).read_unaligned();
					v385 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v384);
					v386 = (((v67 as u64)) as *const u64).read_unaligned();
					v387 = (((v383 as u64)) as *const u32).read_unaligned();
					v388 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v386, v387);
					v390 = (((v388.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v385, v390);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v362 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v362.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v403 = v81.wrapping_add(52u64);
						v404 = (((v403 as u64)) as *const u32).read_unaligned();
						v405 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v404);
						v407 = (((v405.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v409 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v413 = v407.wrapping_add(128u32.wrapping_mul(v409.wrapping_mul(8u32).wrapping_add(5u32)));
						if v115 {
							v421 = 0u32;
							'l79: loop {
								v423 = (((v81.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v424 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v423);
								v425 = 4u32.wrapping_mul(v421);
								v428 = v424.wrapping_add(((344u32.wrapping_add(v425) as u64)));
								v429 = (((v403 as u64)) as *const u32).read_unaligned();
								v430 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v429);
								v434 = (((v430.wrapping_add(((v413.wrapping_add(v425) as u64))) as u64)) as *const u32).read_unaligned();
								(((v428 as u64)) as *mut u32).write_unaligned(v434);
								if v115 {
									v449 = v421.wrapping_add(1u32);
									if v115 {
										if ((v449 < 32u32)) {
											v421 = v449;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v437 = v81.wrapping_add(40u64);
					v438 = (((v437 as u64)) as *const u32).read_unaligned();
					v439 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v438);
					v440 = (((v67 as u64)) as *const u64).read_unaligned();
					v441 = (((v437 as u64)) as *const u32).read_unaligned();
					v442 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v440, v441);
					v444 = (((v442.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v439, v444);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v416 = (((v126 as u64)) as *const u32).read_unaligned();
				if ((((v416.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v457 = v81.wrapping_add(52u64);
						v458 = (((v457 as u64)) as *const u32).read_unaligned();
						v459 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v458);
						v461 = (((v459.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v463 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v467 = v461.wrapping_add(128u32.wrapping_mul(v463.wrapping_mul(8u32).wrapping_add(6u32)));
						if v115 {
							v475 = 0u32;
							'l92: loop {
								v477 = (((v81.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v478 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v477);
								v479 = 4u32.wrapping_mul(v475);
								v482 = v478.wrapping_add(((344u32.wrapping_add(v479) as u64)));
								v483 = (((v457 as u64)) as *const u32).read_unaligned();
								v484 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v483);
								v488 = (((v484.wrapping_add(((v467.wrapping_add(v479) as u64))) as u64)) as *const u32).read_unaligned();
								(((v482 as u64)) as *mut u32).write_unaligned(v488);
								if v115 {
									v503 = v475.wrapping_add(1u32);
									if v115 {
										if ((v503 < 32u32)) {
											v475 = v503;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v491 = v81.wrapping_add(44u64);
					v492 = (((v491 as u64)) as *const u32).read_unaligned();
					v493 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v492);
					v494 = (((v67 as u64)) as *const u64).read_unaligned();
					v495 = (((v491 as u64)) as *const u32).read_unaligned();
					v496 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v494, v495);
					v498 = (((v496.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v493, v498);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v470 = (((v126 as u64)) as *const u32).read_unaligned();
			if ((((v470.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v511 = v81.wrapping_add(52u64);
					v512 = (((v511 as u64)) as *const u32).read_unaligned();
					v513 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v512);
					v515 = (((v513.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v517 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v521 = v515.wrapping_add(128u32.wrapping_mul(v517.wrapping_mul(8u32).wrapping_add(7u32)));
					if v115 {
						v524 = 0u32;
						'l104: loop {
							v526 = (((v81.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v527 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v526);
							v528 = 4u32.wrapping_mul(v524);
							v531 = v527.wrapping_add(((344u32.wrapping_add(v528) as u64)));
							v532 = (((v511 as u64)) as *const u32).read_unaligned();
							v533 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v532);
							v537 = (((v533.wrapping_add(((v521.wrapping_add(v528) as u64))) as u64)) as *const u32).read_unaligned();
							(((v531 as u64)) as *mut u32).write_unaligned(v537);
							if v115 {
								v552 = v524.wrapping_add(1u32);
								if v115 {
									if ((v552 < 32u32)) {
										v524 = v552;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v540 = v81.wrapping_add(48u64);
				v541 = (((v540 as u64)) as *const u32).read_unaligned();
				v542 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v67, v541);
				v543 = (((v67 as u64)) as *const u64).read_unaligned();
				v544 = (((v540 as u64)) as *const u32).read_unaligned();
				v545 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v543, v544);
				v547 = (((v545.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id4509e6adb82c5c8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v114, v542, v547);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

