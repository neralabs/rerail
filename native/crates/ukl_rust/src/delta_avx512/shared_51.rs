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
pub(super) unsafe fn ic201add96c18e3cc(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v48: u32;
	let mut v50: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v175: u32;
	let mut v177: R<2>;
	let mut v180: u32;
	let mut v182: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: u64;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<1>;
	let mut v244: u32;
	let mut v246: R<2>;
	let mut v249: u32;
	let mut v251: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	'b5: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		sta_u64(a3, v1, splat64((0i64 as i64) as u64));
		v20 = add64(a0, splat64(188u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla((cx.fp as u64).wrapping_add(14592), 352);
				v29 = fla((cx.fp as u64).wrapping_add(25856), 352);
				v30 = (l64(a0)[first(&v25) & 15] as u64);
				v32 = eq64(a0, splat64(v30 as u64));
				v33 = bic_r(v25, v32);
				v34 = any(&v33);
				if v34 {
					v43 = (words1(v21)[first(&v25) & 15] as u32);
					ida8639cf908cad58(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v25, a0, v43, 0u32, a1, 1u32, a2);
					v45 = fla((cx.fp as u64).wrapping_add(67584), 352);
					cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v25, 352);
					break 'b6;
				} else {
					v48 = (words1(v21)[first(&v25) & 15] as u32);
					i37ec507b748b6fd4(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v25, v30, v48, 0u32, a1, 1u32, a2);
					v50 = fla((cx.fp as u64).wrapping_add(67584), 352);
					cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v25, 352);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v25, 352);
			v54 = i70fcd1165d2c2244(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v25, v28);
			v55 = bsl_r(v25, v54, splat(4294967295u32 as u32));
			v37 = v55;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	'b11: {
		v39 = cne_r(v37, splat(4294967295u32 as u32));
		v40 = and_r(v1, v39);
		v41 = any(&v40);
		if v41 {
			'b12: {
				v57 = lda_u32(v20, v40);
				v58 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, a0, v57, v37);
				v59 = fla((cx.fp as u64).wrapping_add(14592), 80);
				v60 = (l64(a0)[first(&v40) & 15] as u64);
				v62 = eq64(a0, splat64(v60 as u64));
				v63 = bic_r(v40, v62);
				v64 = any(&v63);
				if v64 {
					i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, a0, v58);
					v73 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v40, 80);
					break 'b12;
				} else {
					idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, v60, v58);
					v77 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v40, 80);
					break 'b12;
				}
			}
			v80 = i9fd181472bd6be7b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v40, v59, v37, splat(2u32 as u32));
			sta_u64(a3, v40, v80);
			(v67, v68) = (v40, 1u32);
			break 'b11;
		} else {
			(v67, v68) = (v7, v9);
			break 'b11;
		}
	}
	'b17: {
		v69 = bic_r(v1, v67);
		v70 = any(&v69);
		if v70 {
			'b20: {
				v83 = add64(a0, splat64(192u64 as u64));
				v84 = lda_u32(v83, v69);
				v86 = ceq_r(v84, splat(4294967295u32 as u32));
				v87 = and_r(v69, v86);
				v88 = bic_r(v69, v87);
				v89 = any(&v88);
				if v89 {
					'b21: {
						v94 = fla((cx.fp as u64).wrapping_add(14592), 352);
						v95 = fla((cx.fp as u64).wrapping_add(25856), 352);
						v96 = (l64(a0)[first(&v88) & 15] as u64);
						v98 = eq64(a0, splat64(v96 as u64));
						v99 = bic_r(v88, v98);
						v100 = any(&v99);
						if v100 {
							v109 = (words1(v84)[first(&v88) & 15] as u32);
							ida8639cf908cad58(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v88, a0, v109, 0u32, a1, 1u32, a2);
							v111 = fla((cx.fp as u64).wrapping_add(67584), 352);
							cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v88, 352);
							break 'b21;
						} else {
							v114 = (words1(v84)[first(&v88) & 15] as u32);
							i37ec507b748b6fd4(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v88, v96, v114, 0u32, a1, 1u32, a2);
							v116 = fla((cx.fp as u64).wrapping_add(67584), 352);
							cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v88, 352);
							break 'b21;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v88, 352);
					v120 = i70fcd1165d2c2244(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v88, v94);
					v121 = bsl_r(v88, v120, splat(4294967295u32 as u32));
					v103 = v121;
					break 'b20;
				} else {
					v103 = splat(4294967295u32 as u32);
					break 'b20;
				}
			}
			'b26: {
				v105 = cne_r(v103, splat(4294967295u32 as u32));
				v106 = and_r(v69, v105);
				v107 = any(&v106);
				if v107 {
					'b27: {
						v123 = lda_u32(v83, v106);
						v124 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, a0, v123, v103);
						v125 = fla((cx.fp as u64).wrapping_add(14592), 80);
						v126 = (l64(a0)[first(&v106) & 15] as u64);
						v128 = eq64(a0, splat64(v126 as u64));
						v129 = bic_r(v106, v128);
						v130 = any(&v129);
						if v130 {
							i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, a0, v124);
							v139 = fla((cx.fp as u64).wrapping_add(26624), 80);
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v106, 80);
							break 'b27;
						} else {
							idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, v126, v124);
							v143 = fla((cx.fp as u64).wrapping_add(26624), 80);
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v106, 80);
							break 'b27;
						}
					}
					v146 = i9fd181472bd6be7b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v106, v125, v103, splat(2u32 as u32));
					sta_u64(a3, v106, v146);
					v148 = bsl_r(v106, splat(4u32 as u32), splat(v68 as u32));
					v149 = orr_r(v67, v106);
					(v133, v134) = (v149, v148);
					break 'b26;
				} else {
					(v133, v134) = (v67, splat(v68 as u32));
					break 'b26;
				}
			}
			v135 = bic_r(v69, v133);
			v136 = any(&v135);
			if v136 {
				'b34: {
					v151 = add64(a0, splat64(196u64 as u64));
					v152 = lda_u32(v151, v135);
					v154 = ceq_r(v152, splat(4294967295u32 as u32));
					v155 = and_r(v135, v154);
					v156 = bic_r(v135, v155);
					v157 = any(&v156);
					if v157 {
						'b35: {
							v160 = fla((cx.fp as u64).wrapping_add(14592), 352);
							v161 = fla((cx.fp as u64).wrapping_add(25856), 352);
							v162 = (l64(a0)[first(&v156) & 15] as u64);
							v164 = eq64(a0, splat64(v162 as u64));
							v165 = bic_r(v156, v164);
							v166 = any(&v165);
							if v166 {
								v175 = (words1(v152)[first(&v156) & 15] as u32);
								ida8639cf908cad58(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v156, a0, v175, 0u32, a1, 1u32, a2);
								v177 = fla((cx.fp as u64).wrapping_add(67584), 352);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v156, 352);
								break 'b35;
							} else {
								v180 = (words1(v152)[first(&v156) & 15] as u32);
								i37ec507b748b6fd4(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v156, v162, v180, 0u32, a1, 1u32, a2);
								v182 = fla((cx.fp as u64).wrapping_add(67584), 352);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v156, 352);
								break 'b35;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v156, 352);
						v186 = i70fcd1165d2c2244(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v156, v160);
						v187 = bsl_r(v156, v186, splat(4294967295u32 as u32));
						v169 = v187;
						break 'b34;
					} else {
						v169 = splat(4294967295u32 as u32);
						break 'b34;
					}
				}
				'b40: {
					v171 = cne_r(v169, splat(4294967295u32 as u32));
					v172 = and_r(v135, v171);
					v173 = any(&v172);
					if v173 {
						'b41: {
							v189 = lda_u32(v151, v172);
							v190 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, a0, v189, v169);
							v191 = fla((cx.fp as u64).wrapping_add(14592), 80);
							v192 = (l64(a0)[first(&v172) & 15] as u64);
							v194 = eq64(a0, splat64(v192 as u64));
							v195 = bic_r(v172, v194);
							v196 = any(&v195);
							if v196 {
								i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, a0, v190);
								v205 = fla((cx.fp as u64).wrapping_add(26624), 80);
								cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v172, 80);
								break 'b41;
							} else {
								idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, v192, v190);
								v209 = fla((cx.fp as u64).wrapping_add(26624), 80);
								cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v172, 80);
								break 'b41;
							}
						}
						v212 = i9fd181472bd6be7b(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v172, v191, v169, splat(2u32 as u32));
						sta_u64(a3, v172, v212);
						v214 = bsl_r(v172, splat(5u32 as u32), v134);
						v215 = orr_r(v133, v172);
						(v199, v200) = (v215, v214);
						break 'b40;
					} else {
						(v199, v200) = (v133, v134);
						break 'b40;
					}
				}
				v201 = bic_r(v135, v199);
				v202 = any(&v201);
				if v202 {
					'b48: {
						v218 = lda_u32(add64(a0, splat64(200u64 as u64)), v201);
						v220 = ceq_r(v218, splat(4294967295u32 as u32));
						v221 = and_r(v201, v220);
						v222 = bic_r(v201, v221);
						v223 = any(&v222);
						if v223 {
							'b49: {
								v226 = fla((cx.fp as u64).wrapping_add(14592), 352);
								v227 = fla((cx.fp as u64).wrapping_add(25856), 352);
								v228 = (l64(a0)[first(&v222) & 15] as u64);
								v230 = eq64(a0, splat64(v228 as u64));
								v231 = bic_r(v222, v230);
								v232 = any(&v231);
								if v232 {
									v244 = (words1(v218)[first(&v222) & 15] as u32);
									ida8639cf908cad58(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v222, a0, v244, 0u32, a1, 1u32, a2);
									v246 = fla((cx.fp as u64).wrapping_add(67584), 352);
									cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v222, 352);
									break 'b49;
								} else {
									v249 = (words1(v218)[first(&v222) & 15] as u32);
									i37ec507b748b6fd4(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v222, v228, v249, 0u32, a1, 1u32, a2);
									v251 = fla((cx.fp as u64).wrapping_add(67584), 352);
									cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(67584), &v222, 352);
									break 'b49;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v222, 352);
							v255 = i70fcd1165d2c2244(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v222, v226);
							v256 = bsl_r(v222, v255, splat(4294967295u32 as u32));
							v235 = v256;
							break 'b48;
						} else {
							v235 = splat(4294967295u32 as u32);
							break 'b48;
						}
					}
					v237 = cne_r(v235, splat(4294967295u32 as u32));
					v238 = and_r(v201, v237);
					v239 = bsl_r(v238, splat(6u32 as u32), v200);
					v240 = orr_r(v199, v238);
					v241 = bic_r(v201, v240);
					v242 = bsl_r(v241, splat(0u32 as u32), v239);
					v92 = v242;
					break 'b17;
				} else {
					v92 = v200;
					break 'b17;
				}
			} else {
				v92 = v134;
				break 'b17;
			}
		} else {
			v92 = splat(v68 as u32);
			break 'b17;
		}
	}
	return v92;
}

/// `cache_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic282a5f172fb98ad(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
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
	let mut v69: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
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
			v32 = i859a99323afa6342(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v7 as u32), v6);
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
						v55 = i6fb3b6c33747a6ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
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
					v69 = bsl_r(v64, and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32)), v39);
					if v65 {
						(v38, v39, v40, v41) = (v64, v69, v63, v62);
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

/// `delta_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2d52f99a4566328(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v36: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = false;
		v16 = (l64(a0)[first(&v6) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v6, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v6, a1, splat(if v15 { u32::MAX } else { 0 }), splat(0u32 as u32), splat(v11 as u32), v9, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32));
			'l3: loop {
				'b9: {
					v36 = any(&v27);
					if v36 {
						v42 = cne_r(v28, splat(4294967295u32 as u32));
						v43 = and_r(v27, v42);
						v44 = any(&v43);
						if v44 {
							'b12: {
								v47 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a0, v28);
								v49 = lda_u32(add64(v47, splat64(328u64 as u64)), v43);
								v51 = bsl_r(v43, ceq_r(v49, splat(810440018u32 as u32)), v29);
								v53 = ceq_r(v51, R([vdupq_n_u32(0); 1]));
								v54 = and_r(v43, v53);
								v55 = any(&v54);
								if v55 {
									v58 = i2321f89629675331(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v54, v47);
									v60 = bsl_r(v54, add_r(v30, v58), v31);
									v61 = orr_r(v32, v54);
									(v64, v65) = (v61, v60);
									break 'b12;
								} else {
									(v64, v65) = (v32, v31);
									break 'b12;
								}
							}
							v66 = bic_r(v43, v64);
							v67 = any(&v66);
							if v67 {
								v70 = lda_u32(add64(v47, splat64(336u64 as u64)), v66);
								v72 = lda_u32(add64(v47, splat64(332u64 as u64)), v66);
								v74 = clt_r(v70, v72);
								v75 = and_r(v66, v74);
								v76 = bic_r(v66, v74);
								v78 = bsl_r(v76, v72, bsl_r(v75, v70, v33));
								v79 = bsl_r(v66, v78, v34);
								v81 = bsl_r(v66, add_r(v30, v79), v30);
								v83 = lda_u32(add64(v47, splat64(64u64 as u64)), v66);
								v84 = ceq_r(v83, splat(809911634u32 as u32));
								v85 = v84;
								v86 = and_r(v66, v85);
								v88 = lda_u32(add64(v47, splat64(68u64 as u64)), v86);
								v91 = and_r(v84, cgt_r(v88, splat(0u32 as u32)));
								v92 = and_r(v66, v91);
								v93 = bic_r(v66, v91);
								v95 = lda_u32(add64(v47, splat64(72u64 as u64)), v92);
								v97 = bsl_r(v93, splat(4294967295u32 as u32), bsl_r(v92, v95, v35));
								v98 = bsl_r(v66, v97, v28);
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v98, v51, v81, v65, v64, v78, v79, v97);
								continue 'l3;
							} else {
								(v27, v28, v29, v30, v31, v32, v33, v34, v35) = (v66, v28, v51, v30, v65, v64, v33, v34, v35);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v38 = bic_r(v6, v32);
				v39 = bsl_r(v38, v30, v31);
				v25 = v39;
				break 'b4;
			}
		} else {
			v23 = i10bf2097af403e40(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v16, a1);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic34cf7b0b8bb3143(cx: Cx) {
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
	i85883fae50dd36f4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_print`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3578e6e360f1378(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v17: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	v1 = k;
	(v12, v13, v14) = (v1, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(v13, a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v23, v13), 4);
					v31 = i898ecc804f6335ef(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v39 = bsl_r(v23, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14) = (v23, v39, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<1, 2>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3923794d587c138(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v5: R<1>;
	let mut v13: u32;
	let mut v24: u32;
	let mut v30: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v67: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v80: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u64;
	let mut v90: u32;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v116: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: u32;
	let mut v121: u32;
	let mut v125: u32;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v155: R<2>;
	let mut v153: R<2>;
	let mut v171: u64;
	let mut v178: u64;
	let mut v176: u64;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: u32;
	'b3: {
		v5 = k;
		v13 = 0u32;
		v24 = 4u32.wrapping_mul(a3);
		v30 = (((a1.wrapping_add((((44u32.wrapping_add(v24).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v36 = (((a1.wrapping_add((((60u32.wrapping_add(v24).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v38 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v39 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v36, v38, 4u32);
		v40 = (v39 as u32);
		v42 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v36, v38.wrapping_add(4u32), 4u32);
		v43 = (v42 as u32);
		v48 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v51 = v48.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v38);
		if ((4u32 < v51)) {
			v56 = 4u32;
			break 'b3;
		} else {
			v56 = v51;
			break 'b3;
		}
	}
	'b6: {
		v58 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v58 == 0u32)) {
			v67 = 0u32;
			break 'b6;
		} else {
			'b11: {
				v64 = v40.wrapping_add(2u32.wrapping_mul(v58.wrapping_sub(1u32)));
				if ((v64 < v43)) {
					v74 = v64;
					break 'b11;
				} else {
					v74 = v43;
					break 'b11;
				}
			}
			v75 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v30, v74, 2u32);
			v76 = (v75 as u32);
			v67 = v76;
			break 'b6;
		}
	}
	'b12: {
		v69 = v40.wrapping_add(2u32.wrapping_mul(v58));
		if ((v69 < v43)) {
			v80 = v69;
			break 'b12;
		} else {
			v80 = v43;
			break 'b12;
		}
	}
	'b16: {
		v81 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v30, v80, 2u32);
		v82 = (v81 as u32);
		v84 = v40.wrapping_add(2u32.wrapping_mul(v56));
		v87 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v67 < v82)) {
			(v90, v91, v92) = (v67, v13, splat(v67 as u32));
			'l15: loop {
				'b21: {
					v93 = v84.wrapping_add(v90);
					v95 = splat(if ((v93 < v43)) { u32::MAX } else { 0 });
					v96 = and_r(v5, v95);
					v97 = bic_r(v5, v95);
					v99 = if any(&v97) { v43 } else { (if any(&v96) { v93 } else { v91 }) };
					v100 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, splat64(a0 as u64), splat(v30 as u32), splat(v99 as u32), 8u32);
					v101 = orr_r(v100, splat64(9259542123273814144u64 as u64));
					v104 = sub64(v101, splat64(((v87 & ((!9259542123273814144u64)))) as u64));
					v106 = and_r(mvn_r(v100), splat64(v87 as u64));
					v108 = mvn_r(eor_r(v100, splat64(v87 as u64)));
					v112 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v106, and_r(v108, mvn_r(v104))));
					v113 = v82.wrapping_sub(v90);
					if ((v113 >= 8u32)) {
						v155 = v112;
						break 'b21;
					} else {
						v153 = and_r(v112, splat64(1u64.wrapping_shl(((8u32.wrapping_mul(v113) as u64)) as u32).wrapping_sub(1u64) as u64));
						v155 = v153;
						break 'b21;
					}
				}
				v157 = v155;
				v158 = { let w0 = l64(v157); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
				v160 = add_r(v92, (lo::<1, 2>(v158)));
				v161 = any(&v5);
				if v161 {
					v163 = v90.wrapping_add(8u32);
					if v161 {
						if ((v163 < v82)) {
							(v90, v91, v92) = (v163, v99, v160);
							continue 'l15;
						} else {
							v116 = v160;
							break 'b16;
						}
					} else {
						v116 = v160;
						break 'b16;
					}
				} else {
					v116 = v160;
					break 'b16;
				}
			}
		} else {
			v116 = splat(v67 as u32);
			break 'b16;
		}
	}
	'b22: {
		v121 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v125 = (v121.wrapping_shr(((v24.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v128 = v40.wrapping_add(2u32.wrapping_mul(v56.wrapping_sub(1u32)));
		v130 = splat(if ((v128 < v43)) { u32::MAX } else { 0 });
		v131 = bic_r(v5, v130);
		v133 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v30, (if any(&v131) { v43 } else { v128 }), 2u32);
		v135 = v84.wrapping_add(((v133 as u32)));
		v137 = add_r(splat(v135 as u32), mul_r(v116, splat(v125 as u32)));
		v139 = clt_r(v137, splat(v43 as u32));
		v140 = bic_r(v5, v139);
		v142 = (words1(bsl_r(v140, splat(v43 as u32), v137))[first(&v5) & 15] as u32);
		v143 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v30, v142, 8u32);
		if ((v125 >= 8u32)) {
			v171 = (!0u64);
			v178 = v171;
			break 'b22;
		} else {
			v176 = 1u64.wrapping_shl(((v125.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v178 = v176;
			break 'b22;
		}
	}
	return ((v143 & v178));
}

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic39cc996ab698312(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v17: R<1>;
	let mut v50: u32;
	let mut v52: R<1>;
	let mut v66: i64;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<1>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: u32;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v142: R<1>;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v225: R<1>;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v172: u64;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v228: bool;
	let mut v182: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v230: R<1>;
	let mut v209: R<1>;
	let mut v211: R<2>;
	let mut v212: u64;
	let mut v213: u64;
	let mut v244: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v254: u32;
	let mut v257: u64;
	let mut v259: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v264: u32;
	let mut v269: u32;
	let mut v272: R<1>;
	let mut v273: u32;
	let mut v274: R<2>;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v222: R<1>;
	let mut v277: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v279: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v299: R<1>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: u32;
	let mut v320: u32;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v332: u32;
	let mut v325: u32;
	let mut v335: u32;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v345: u32;
	let mut v347: u32;
	let mut v349: u64;
	let mut v350: u32;
	let mut v359: u32;
	let mut v357: u32;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v365: u32;
	let mut v366: u64;
	let mut v367: u64;
	let mut v368: u64;
	let mut v370: u64;
	let mut v371: u32;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v379: u32;
	let mut v385: u32;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v400: u64;
	let mut v402: u32;
	let mut v404: R<1>;
	let mut v405: u32;
	let mut v406: R<2>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v433: R<1>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<2>;
	let mut v643: u64;
	let mut v644: u64;
	let mut v456: R<1>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<2>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v506: u64;
	let mut v507: u64;
	let mut v508: u32;
	let mut v509: R<1>;
	let mut v517: u32;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v574: bool;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v564: R<2>;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v525: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v640: u32;
	let mut v595: R<2>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v581: R<1>;
	let mut v585: bool;
	let mut v605: R<1>;
	let mut v608: u32;
	let mut v609: R<1>;
	let mut v610: u32;
	let mut v611: R<1>;
	let mut v613: R<2>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v628: u32;
	v17 = k;
	v50 = 0u32;
	v52 = R([vdupq_n_u32(0); 1]);
	v66 = 0i64;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(8704);
	v77 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v17, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words1(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 15] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v118 = a27.wrapping_add(0u64);
		v119 = (((v118 as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v146 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v146);
			v149 = (((v147.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v149 != 18446744073709551615u64)) {
				return ;
			} else {
				'b19: {
					v154 = (((v90.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v155 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v154);
					v157 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v157);
					if v106 {
						(v164, v165, v166, v167, v168) = (v105, splat(0u32 as u32), splat(v50 as u32), splat64(v66 as u64), splat(v50 as u32));
						'l18: loop {
							v169 = any(&v164);
							if v169 {
								v172 = (((v158.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v174 = bsl_r(v164, splat(((v172 as u32)) as u32), v166);
								v176 = clt_r(v165, v174);
								v177 = and_r(v164, v176);
								v178 = any(&v177);
								if v178 {
									'b32: {
										v182 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v165));
										v185 = ld_u64((0u64.wrapping_add((v158 as u64))) as *const u8, ix_on(v177, v182), 1);
										v186 = bsl_w(v177, v185, v167);
										v187 = lo::<1, 2>(v186);
										v188 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v177, 16);
										{ let i = words1(iota(0)); stj_u32(v177, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v191 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words1(iota(0)); stj_u32(v177, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v193 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words1(iota(0)); stj_u32(v177, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v195 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words1(iota(0)); stj_u32(v177, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v197 = ic282a5f172fb98ad(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v177, v155, v187, 0u32, v188);
										v198 = bsl_r(v177, v197, v168);
										v200 = ceq_r(v198, splat(4294967295u32 as u32));
										v201 = and_r(v177, v200);
										v202 = bic_r(v177, v201);
										v203 = any(&v202);
										if v203 {
											{ let i = words1(v198); stj_u32(v202, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v209 = add_r(v198, splat(8u32 as u32));
											v211 = add64(splat64(v155 as u64), cat_w(v209, R([vdupq_n_u32(0); 1])));
											v212 = v155.wrapping_add(376u64);
											v213 = (((v212 as u64)) as *const u64).read_unaligned();
											{ let i = words1(v209); stj_u32(v202, splat(((v213 as u32)) as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(((v212 as u64)) as *mut u64).write_unaligned((l64(cat_w(v198, R([vdupq_n_u32(0); 1])))[last(&v202)] as u64));
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v178 {
										v222 = bsl_r(v177, add_r(v165, splat(1u32 as u32)), v165);
										(v164, v165, v166, v167, v168) = (v177, v222, v174, v186, v198);
										continue 'l18;
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						}
					} else {
						break 'b19;
					}
				}
				(v225, v226, v227) = (v17, 0u32, v52);
				'l22: loop {
					'b31: {
						v228 = any(&v225);
						if v228 {
							v235 = splat(if ((v226 < 8u32)) { u32::MAX } else { 0 });
							v236 = and_r(v225, v235);
							v237 = any(&v236);
							if v237 {
								v244 = (((v147.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v226)) as u64))) as u64)) as *const u32).read_unaligned();
								v246 = splat(if ((v244 == 4294967295u32)) { u32::MAX } else { 0 });
								v247 = and_r(v236, v246);
								v248 = orr_r(v227, v247);
								v249 = bic_r(v236, v248);
								v250 = any(&v249);
								if v250 {
									v254 = if any(&v249) { v226.wrapping_add(1u32) } else { v226 };
									(v225, v226, v227) = (v249, v254, v248);
									continue 'l22;
								} else {
									v230 = v248;
									break 'b31;
								}
							} else {
								v230 = v227;
								break 'b31;
							}
						} else {
							v230 = v227;
							break 'b31;
						}
					}
					v231 = bic_r(v17, v230);
					v232 = any(&v231);
					if v232 {
						v257 = (cx.fp as u64).wrapping_add(29696);
						core::ptr::copy((v76 as u64) as *const u8, (v257 as u64) as *mut u8, 176);
						v259 = (((v93 as u64)) as *const u64).read_unaligned();
						v261 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v231, v257, ((v259 as u32)));
						v263 = (((v261.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
						v264 = (v263 as u32);
						v269 = (((v147.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v264)) as u64))) as u64)) as *const u32).read_unaligned();
						(v272, v273, v274, v275, v276) = (v231, 0u32, splat64(v66 as u64), splat(v50 as u32), 0u32);
						'l39: loop {
							'b44: {
								v277 = any(&v272);
								if v277 {
									v284 = splat(if ((v273 < v264)) { u32::MAX } else { 0 });
									v285 = and_r(v272, v284);
									v286 = any(&v285);
									if v286 {
										'b49: {
											v289 = add_r(splat(v273 as u32), a30);
											v290 = clt_r(v289, splat(v264 as u32));
											v291 = v290;
											v292 = and_r(v285, v291);
											v293 = any(&v292);
											if v293 {
												v299 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v289), splat(0u32 as u32))));
												v302 = ld_u64((0u64.wrapping_add((v261 as u64))) as *const u8, ix_on(v292, v299), 1);
												v304 = bsl_w(v292, v302, v274);
												v306 = if32afbb1726170ba(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v292, v155, (lo::<1, 2>(v304)));
												v308 = bsl_r(v292, ceq_r(v306, splat(4294967295u32 as u32)), v290);
												(v311, v312) = (v308, v304);
												break 'b49;
											} else {
												(v311, v312) = (v290, v274);
												break 'b49;
											}
										}
										v313 = v311;
										v314 = and_r(v285, v313);
										v315 = bic_r(v285, v313);
										v317 = bsl_r(v315, splat(0u32 as u32), bsl_r(v314, splat(1u32 as u32), v275));
										v318 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v285, v317, a30, a31, a27);
										v320 = if any(&v285) { v276.wrapping_add(v318) } else { v276 };
										v321 = bic_r(v285, v230);
										v322 = any(&v321);
										if v322 {
											v325 = if any(&v321) { v273.wrapping_add(a31) } else { v273 };
											(v272, v273, v274, v275, v276) = (v321, v325, v312, v317, v320);
											continue 'l39;
										} else {
											v279 = v320;
											break 'b44;
										}
									} else {
										v279 = v276;
										break 'b44;
									}
								} else {
									v279 = v276;
									break 'b44;
								}
							}
							'b50: {
								v280 = and_r(v231, v104);
								v281 = any(&v280);
								if v281 {
									(((v118 as u64)) as *mut u32).write_unaligned(v279);
									break 'b50;
								} else {
									break 'b50;
								}
							}
							'b55: {
								v332 = (((v118 as u64)) as *const u32).read_unaligned();
								if v281 {
									v335 = i43897a8d6c32ca87(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v280, v155, v332);
									v336 = bsl_r(v280, splat(v335 as u32), splat(0u32 as u32));
									v339 = v336;
									break 'b55;
								} else {
									v339 = splat(0u32 as u32);
									break 'b55;
								}
							}
							'b58: {
								if v281 {
									(((v118 as u64)) as *mut u32).write_unaligned((words1(v339)[last(&v280)] as u32));
									break 'b58;
								} else {
									break 'b58;
								}
							}
							'b61: {
								v345 = (((v118 as u64)) as *const u32).read_unaligned();
								v347 = i2518f02a26a37d22(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v155, v332);
								v349 = (((v155.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
								v350 = (v349 as u32);
								if ((v350 == 0u32)) {
									v359 = 0u32;
									break 'b61;
								} else {
									v357 = (((v155.wrapping_add(((v350.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
									v359 = v357;
									break 'b61;
								}
							}
							'b64: {
								v361 = splat(if ((v347 != v359)) { u32::MAX } else { 0 });
								v362 = bic_r(v231, v361);
								v365 = if any(&v362) { 0u32 } else { 32u32.wrapping_add(4u32.wrapping_mul(v347)) };
								v366 = v155.wrapping_add(352u64);
								v367 = (((v366 as u64)) as *const u64).read_unaligned();
								v368 = 384u64.wrapping_add(v367);
								v370 = v368.wrapping_add(((v365 as u64)));
								v371 = v332.wrapping_sub(v345);
								v375 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, v101, 12u32, splat64(v370.wrapping_add((((v371 as u64)).wrapping_mul(64u64))) as u64));
								v376 = v375;
								v377 = bic_r(v231, v376);
								v379 = i62caff7bb7d0bb39(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v231, bsl_r(v377, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
								if v281 {
									(((v118 as u64)) as *mut u32).write_unaligned(v379);
									break 'b64;
								} else {
									break 'b64;
								}
							}
							v385 = (((v118 as u64)) as *const u32).read_unaligned();
							if ((v385 == 0u32)) {
								return ;
							} else {
								if v232 {
									'b71: {
										v392 = splat(if ((v365 != 0u32)) { u32::MAX } else { 0 });
										v393 = and_r(v231, v392);
										v394 = any(&v393);
										if v394 {
											id3920f4b940034bd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v393, v155, v347, a30, a31);
											break 'b71;
										} else {
											break 'b71;
										}
									}
									v400 = (((v366 as u64)) as *const u64).read_unaligned();
									v402 = 384u32.wrapping_add(((v400 as u32)));
									(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v231, 0u32, splat64(v66 as u64), splat(v50 as u32), splat(0u32 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(0u32 as u32));
									'l72: loop {
										'b77: {
											v414 = any(&v404);
											if v414 {
												v418 = splat(if ((v405 < v264)) { u32::MAX } else { 0 });
												v419 = and_r(v404, v418);
												v420 = any(&v419);
												if v420 {
													'b82: {
														v423 = add_r(splat(v405 as u32), a30);
														v424 = clt_r(v423, splat(v264 as u32));
														v425 = v424;
														v426 = and_r(v419, v425);
														v427 = any(&v426);
														if v427 {
															v433 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v423), splat(0u32 as u32))));
															v436 = ld_u64((0u64.wrapping_add((v261 as u64))) as *const u8, ix_on(v426, v433), 1);
															v438 = bsl_w(v426, v436, v406);
															v440 = bsl_r(v426, (lo::<1, 2>(v438)), splat(0u32 as u32));
															v441 = if32afbb1726170ba(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v426, v155, v440);
															v442 = bsl_r(v426, v441, splat(4294967295u32 as u32));
															v444 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v423));
															v447 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v426, v444), 1);
															v448 = bsl_r(v426, v447, splat(0u32 as u32));
															(v451, v452, v453, v454) = (v442, v448, v440, v438);
															break 'b82;
														} else {
															(v451, v452, v453, v454) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v406);
															break 'b82;
														}
													}
													'b88: {
														v456 = and_r(v424, ceq_r(v451, splat(4294967295u32 as u32)));
														v457 = fla((cx.fp as u64).wrapping_add(26624), 8);
														v458 = v456;
														v459 = and_r(v419, v458);
														v460 = bic_r(v419, v458);
														v462 = bsl_r(v460, splat(0u32 as u32), bsl_r(v459, splat(1u32 as u32), v407));
														v463 = fla((cx.fp as u64).wrapping_add(26880), 8);
														iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v419, v462, a30, a31, a27);
														v465 = fla((cx.fp as u64).wrapping_add(32768), 8);
														cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v419, 8);
														cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v419, 8);
														v468 = fla((cx.fp as u64).wrapping_add(27136), 8);
														v469 = fla((cx.fp as u64).wrapping_add(27392), 8);
														iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v419, v452, a30, a31, a27);
														cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v419, 8);
														cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v419, 8);
														v474 = clt_r(v408, splat(v345 as u32));
														v475 = and_r(v419, v474);
														v476 = bic_r(v419, v474);
														v477 = sub_r(splat(v345 as u32), v408);
														v478 = fla((cx.fp as u64).wrapping_add(26628), 8);
														v479 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v481 = clt_r(v477, v479);
														v482 = and_r(v475, v481);
														v483 = bic_r(v475, v481);
														v484 = bsl_r(v482, v477, v409);
														v485 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v486 = bsl_r(v483, v485, v484);
														v488 = bsl_r(v476, splat(0u32 as u32), bsl_r(v475, v486, v410));
														v489 = and_r(v419, v104);
														v490 = any(&v489);
														if v490 {
															(v496, v497) = (v489, splat(0u32 as u32));
															'l87: loop {
																v498 = any(&v496);
																if v498 {
																	v501 = clt_r(v497, v488);
																	v502 = and_r(v496, v501);
																	v503 = any(&v502);
																	if v503 {
																		v506 = v155.wrapping_add(376u64);
																		v507 = (((v506 as u64)) as *const u64).read_unaligned();
																		v508 = (v507 as u32);
																		v509 = add_r(splat(1u32 as u32), v497);
																		{ let i = words1(v509); stj_u32(v502, splat(v508 as u32), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		v517 = (((v155.wrapping_add(((v508.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																		(((v506 as u64)) as *mut u64).write_unaligned(((v517 as u64)));
																		v520 = bic_r(v502, v230);
																		v521 = any(&v520);
																		if v521 {
																			v525 = bsl_r(v520, add_r(v497, splat(1u32 as u32)), v497);
																			(v496, v497) = (v520, v525);
																			continue 'l87;
																		} else {
																			break 'b88;
																		}
																	} else {
																		break 'b88;
																	}
																} else {
																	break 'b88;
																}
															}
														} else {
															break 'b88;
														}
													}
													'b96: {
														if v427 {
															v528 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v529 = add_r(v408, v528);
															v531 = cne_r(v451, splat(4294967295u32 as u32));
															v532 = and_r(v426, v531);
															v533 = bic_r(v426, v531);
															v534 = bsl_r(v532, v451, v411);
															v536 = clt_r(v529, splat(v345 as u32));
															v537 = and_r(v533, v536);
															v538 = bic_r(v533, v536);
															v539 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v540 = add_r(splat(1u32 as u32), v539);
															v544 = ld_u32(base_on(&v537, 0u64.wrapping_add((a28 as u64))), ix_on(v537, v540), 4);
															v545 = bsl_r(v537, v544, v412);
															v549 = bsl_r(v538, add_r(splat(v402 as u32), mul_r(sub_r(v529, splat(v345 as u32)), splat(64u32 as u32))), v545);
															v550 = bsl_r(v533, v549, v534);
															v551 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v552 = add_r(v413, v551);
															v553 = add_r(v550, splat(4u32 as u32));
															{ let i = words1(v553); stj_u32(v426, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v572, v573) = (v426, splat(0u32 as u32));
															'l95: loop {
																'b105: {
																	v574 = any(&v572);
																	if v574 {
																		v588 = clt_r(v573, splat(4u32 as u32));
																		v589 = and_r(v572, v588);
																		v590 = any(&v589);
																		if v590 {
																			v595 = add64(add64(splat64(v155 as u64), cat_w(v550, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																			sta_u16(add64(v595, cat_w(mul_r(splat(2u32 as u32), v573), R([vdupq_n_u32(0); 1]))), v589, splat(0u16 as u32));
																			v600 = bic_r(v589, v230);
																			v601 = any(&v600);
																			if v601 {
																				v605 = bsl_r(v600, add_r(v573, splat(1u32 as u32)), v573);
																				(v572, v573) = (v600, v605);
																				continue 'l95;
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
																'b111: {
																	v576 = bic_r(v426, v230);
																	v577 = add_r(v550, splat(24u32 as u32));
																	{ let i = words1(v577); stj_u32(v576, splat(8u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v581 = add_r(v550, splat(28u32 as u32));
																	{ let i = words1(v581); stj_u32(v576, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v585 = any(&v576);
																	if v585 {
																		v608 = 0u32;
																		'l110: loop {
																			v609 = add_r(v550, splat(32u32 as u32));
																			v610 = 4u32.wrapping_mul(v608);
																			v611 = add_r(v609, splat(v610 as u32));
																			v613 = add64(splat64(v155 as u64), cat_w(v611, R([vdupq_n_u32(0); 1])));
																			v615 = i6061c1cb429bb71e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v576, v147, v264, v269, add_r(v552, v452), v608);
																			v616 = i6061c1cb429bb71e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v576, v147, v264, v269, v552, v608);
																			{ let i = words1(v611); stj_u32(v576, sub_r(v615, v616), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			if v585 {
																				v628 = v608.wrapping_add(1u32);
																				if v585 {
																					if ((v628 < 8u32)) {
																						v608 = v628;
																						continue 'l110;
																					} else {
																						break 'b111;
																					}
																				} else {
																					break 'b111;
																				}
																			} else {
																				break 'b111;
																			}
																		}
																	} else {
																		break 'b111;
																	}
																}
																{ let i = words1(v550); stj_u32(v576, v453, |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v623 = and_r(v576, v458);
																v624 = any(&v623);
																if v624 {
																	ibb2886a2e9552024(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v623, v155, v550);
																	(v559, v560) = (v550, v549);
																	break 'b96;
																} else {
																	(v559, v560) = (v550, v549);
																	break 'b96;
																}
															}
														} else {
															(v559, v560) = (v411, v412);
															break 'b96;
														}
													}
													v561 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v563 = bsl_r(v419, add_r(v408, v561), v408);
													v564 = fla((cx.fp as u64).wrapping_add(27140), 8);
													v565 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
													v567 = bsl_r(v419, add_r(v413, v565), v413);
													v569 = bic_r(v419, v230);
													v570 = any(&v569);
													if v570 {
														v640 = if any(&v569) { v405.wrapping_add(a31) } else { v405 };
														(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v569, v640, v454, v462, v563, v486, v488, v559, v560, v567);
														continue 'l72;
													} else {
														break 'b77;
													}
												} else {
													break 'b77;
												}
											} else {
												break 'b77;
											}
										}
										if v281 {
											v643 = v155.wrapping_add(368u64);
											v644 = (((v643 as u64)) as *const u64).read_unaligned();
											(((v643 as u64)) as *mut u64).write_unaligned(v644.wrapping_add(((v332 as u64))));
											if ((v332 > v345)) {
												(((v366 as u64)) as *mut u64).write_unaligned(((v402.wrapping_add(v371.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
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
							}
						}
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ad4cab15aa2f66(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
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

/// `room_of_room_of_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3c09ccc25a74228(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 15] as u32);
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

/// `rr_leaf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ec7e927cb9dead(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v8 = i2db9bc256314591a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = a0.wrapping_add(8u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = a0.wrapping_add(32u64);
			v19 = (((v16 as u64)) as *const u64).read_unaligned();
			v20 = ifd21fc8c58a01b44(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `ic_runs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4488d9f2a93ea91(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `phase_ixoffs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic453c5d77ce64fca(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v45: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	v2 = k;
	v17 = add64(a2, splat64(228u64 as u64));
	v18 = lda_u32(v17, v2);
	v19 = add_r(v18, splat(1u32 as u32));
	v20 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v19); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v21 = lda_u32(v17, v2);
	v22 = add_r(v21, splat(1u32 as u32));
	v23 = bsl_r(v2, { let w0 = words1(a4); let w1 = words1(v22); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v24 = i704a1b447abd2258(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v2, a0, a2, v20);
	v25 = i704a1b447abd2258(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v2, a0, a2, v20);
	v29 = lda_u32(add64(a0, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
	v31 = cne_r(v29, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = add64(a2, splat64(220u64 as u64));
		v37 = lda_u32(v36, v33);
		(v40, v41, v42) = (v33, splat(0u32 as u32), v37);
		'l3: loop {
			'b8: {
				v43 = any(&v40);
				if v43 {
					v63 = clt_r(v41, v42);
					v64 = and_r(v40, v63);
					v65 = any(&v64);
					if v65 {
						v69 = R(core::array::from_fn(|r| vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1))));
						v70 = lda_u64(a1, v64);
						v71 = lda_u32(v36, v64);
						v78 = lda_u32(add64(v70, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(mul_r(v20, v71), v69))), R([vdupq_n_u32(0); 1]))), v64);
						v79 = lda_u64(a1, v64);
						v81 = lda_u32(add64(a1, splat64(20u64 as u64)), v64);
						v86 = lda_u64(add64(v79, cat_w(add_r(v81, mul_r(splat(8u32 as u32), v78)), R([vdupq_n_u32(0); 1]))), v64);
						v87 = lo::<1, 2>(v86);
						v88 = lda_u32(v17, v64);
						v92 = clt_r(and_r(v87, sub_r(v88, splat(1u32 as u32))), v23);
						v93 = and_r(v64, v92);
						v94 = bic_r(v64, v92);
						v96 = bsl_r(v93, add_r(v69, splat(1u32 as u32)), v41);
						v97 = bsl_r(v94, v69, v42);
						v98 = bic_r(v64, v32);
						(v40, v41, v42) = (v98, v96, v97);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add_r(v24, splat(32u32 as u32));
			v48 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v51 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 1]))), v33);
			v55 = lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))));
			sta_u32(add64(a0, cat_w(add_r(v55, mul_r(splat(4u32 as u32), v23)), R([vdupq_n_u32(0); 1]))), v33, v41);
			return ;
		}
	} else {
		return ;
	}
}

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4b5be3abc0a98c4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 15] as u32);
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

/// `chains_finish_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4c449c3b51454bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 15] as u32);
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

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4ce09ef4e4ca123(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
		v15 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
		v20 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v13 as u32)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return and_r(v20, splat64(v30 as u64));
}

/// `sk_end_few`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4d3c3d702a2503a(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v8: R<1>;
	let mut v14: u32;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: i64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: i64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v72: i64;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v77: bool;
	let mut v99: u32;
	let mut v97: bool;
	let mut v85: R<1>;
	let mut v87: u32;
	let mut v100: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v115: u32;
	let mut v123: u32;
	let mut v124: R<1>;
	let mut v133: R<1>;
	let mut v188: bool;
	let mut v125: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: i64;
	let mut v190: u32;
	let mut v202: R<1>;
	let mut v216: i64;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v144: R<1>;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: i64;
	let mut v198: i64;
	let mut v219: u32;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v151: u64;
	let mut v153: i64;
	let mut v155: R<1>;
	let mut v158: R<2>;
	let mut v159: i64;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: i64;
	let mut v166: u64;
	let mut v167: u64;
	let mut v208: u32;
	let mut v221: u64;
	let mut v171: u32;
	let mut v230: u32;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u64;
	let mut v244: i64;
	let mut v246: i64;
	let mut v264: u32;
	let mut v256: u32;
	let mut v265: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u8;
	let mut v272: u64;
	let mut v280: u32;
	'b4: {
		v8 = k;
		v14 = 0u32;
		v30 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v31 = a0.wrapping_add(16u64);
		v32 = (((v31 as u64)) as *const u64).read_unaligned();
		v33 = (v32 as u32);
		v34 = ge64s(a1, splat64((0i64 as i64) as u64));
		v37 = and_r(v34, lt64(a1, splat64(4294967296u64 as u64)));
		v38 = (0u32 < v33);
		if v38 {
			(v40, v41, v42) = (v37, 0u32, v37);
			'l3: loop {
				'b11: {
					v43 = v40;
					v44 = and_r(v8, v43);
					v45 = a0.wrapping_add(1360u64);
					v49 = v45.wrapping_add((((v41 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v50 = (((base_on(&v44, (v49 as u64)) as u64)) as *const i64).read_unaligned();
					v52 = and_r(v40, ge64s(splat64(v50 as u64), v30));
					v53 = v52;
					v54 = and_r(v8, v53);
					v55 = (((base_on(&v54, (v49 as u64)) as u64)) as *const i64).read_unaligned();
					v58 = and_r(v52, lt64s(sub64(splat64(v55 as u64), v30), splat64((4096i64 as i64) as u64)));
					v59 = v42;
					v60 = and_r(v8, v59);
					v61 = any(&v60);
					if v61 {
						'b15: {
							v72 = (((v49 as u64)) as *const i64).read_unaligned();
							v73 = (v72 >= (0i64 as i64));
							if v73 {
								v81 = bsl_r(v60, splat(if ((((v72 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v73 { u32::MAX } else { 0 }));
								v84 = v81;
								break 'b15;
							} else {
								v84 = splat(if v73 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v85 = bsl_r(v60, v84, v42);
						v76 = v85;
						break 'b11;
					} else {
						v76 = v42;
						break 'b11;
					}
				}
				v77 = any(&v8);
				if v77 {
					v87 = v41.wrapping_add(1u32);
					if v77 {
						if ((v87 < v33)) {
							(v40, v41, v42) = (v58, v87, v76);
							continue 'l3;
						} else {
							(v63, v64) = (v58, v76);
							break 'b4;
						}
					} else {
						(v63, v64) = (v58, v76);
						break 'b4;
					}
				} else {
					(v63, v64) = (v58, v76);
					break 'b4;
				}
			}
		} else {
			(v63, v64) = (v37, v37);
			break 'b4;
		}
	}
	'b14: {
		v65 = v63;
		v66 = and_r(v8, v65);
		v67 = bic_r(v8, v65);
		v68 = any(&v66);
		if v68 {
			'b19: {
				if v68 {
					v99 = 0u32;
					'l18: loop {
						v100 = a0.wrapping_add(2384u64);
						(((v100.wrapping_add((((v99 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v68 {
							v115 = v99.wrapping_add(1u32);
							if v68 {
								if ((v115 < 4096u32)) {
									v99 = v115;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v30)[last(&v66)] as i64));
				v108 = a0.wrapping_add(32u64);
				(((v108 as u64)) as *mut u64).write_unaligned(0u64);
				v110 = a0.wrapping_add(40u64);
				(((v110 as u64)) as *mut u64).write_unaligned(0u64);
				if v68 {
					if v38 {
						(v123, v124) = (0u32, splat(v14 as u32));
						'l42: loop {
							'b53: {
								v125 = a0.wrapping_add(1360u64);
								v128 = v125.wrapping_add((((v123 as u64)).wrapping_mul(16u64)));
								v129 = v128.wrapping_add(8u64);
								v130 = (((v129 as u64)) as *const i64).read_unaligned();
								if ((v130 > (0i64 as i64))) {
									v142 = bsl_r(v66, splat(1u32 as u32), v124);
									v146 = v142;
									break 'b53;
								} else {
									v144 = bsl_r(v66, splat(0u32 as u32), v124);
									v146 = v144;
									break 'b53;
								}
							}
							v147 = cat_w(v146, R([vdupq_n_u32(0); 1]));
							v148 = (((v108 as u64)) as *const u64).read_unaligned();
							(((v108 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v148 as u64), v147))[last(&v66)] as u64));
							v151 = a0.wrapping_add(2384u64);
							v153 = (((v128.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v155 = lo::<1, 2>(sub64(splat64(v153 as u64), v30));
							v158 = add64(splat64(v151 as u64), mul64(cat_w(v155, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v159 = (((v129 as u64)) as *const i64).read_unaligned();
							{ let i = words1(v155); stj_u32(v66, splat(((v159 as u32)) as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v162 = (((v129 as u64)) as *const i64).read_unaligned();
							v163 = (v162 as u64);
							v164 = (((v129 as u64)) as *const i64).read_unaligned();
							v166 = v163.wrapping_mul(((v164 as u64)));
							v167 = (((v110 as u64)) as *const u64).read_unaligned();
							(((v110 as u64)) as *mut u64).write_unaligned(v167.wrapping_add(v166));
							if v68 {
								v171 = v123.wrapping_add(1u32);
								if v68 {
									if ((v171 < v33)) {
										(v123, v124) = (v171, v146);
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v133 = i03434eea15c775fb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v66, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v31 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v97 = any(&v67);
	if v97 {
		'b39: {
			v179 = v64;
			v180 = and_r(v67, v179);
			v181 = bic_r(v67, v179);
			v182 = any(&v180);
			if v182 {
				'b45: {
					ib9eb7e5df3c8910b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0);
					if v182 {
						if v38 {
							v190 = 0u32;
							'l50: loop {
								v191 = a0.wrapping_add(1360u64);
								v194 = v191.wrapping_add((((v190 as u64)).wrapping_mul(16u64)));
								v196 = (((v194.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v198 = (((v194.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								i90dd40ddba607d7e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0, v196, ((v198 as u64)));
								if v182 {
									v208 = v190.wrapping_add(1u32);
									if v182 {
										if ((v208 < v33)) {
											v190 = v208;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v202 = i0f16019d46483f3a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v188 = any(&v181);
		if v188 {
			'b57: {
				v216 = (a0 as i64);
				if v188 {
					v219 = 0u32;
					'l56: loop {
						v221 = ((v216 as u64)).wrapping_add(51536u64);
						(((v221.wrapping_add((((v219 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v188 {
							v230 = v219.wrapping_add(1u32);
							if v188 {
								if ((v230 < 8192u32)) {
									v219 = v230;
									continue 'l56;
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
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v188 {
					if v38 {
						v238 = 0u32;
						'l79: loop {
							v239 = a0.wrapping_add(1360u64);
							v242 = v239.wrapping_add((((v238 as u64)).wrapping_mul(16u64)));
							v244 = (((v242.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v246 = (((v242.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							i7a3f49b9df624ce5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v181, a0, v244, ((v246 as u64)));
							if v188 {
								v256 = v238.wrapping_add(1u32);
								if v188 {
									if ((v256 < v33)) {
										v238 = v256;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i99aa1d748aae770f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v181, a0, a1, a2);
				if v188 {
					v264 = 0u32;
					'l84: loop {
						v265 = (v216 as u64);
						v266 = v265.wrapping_add(80u64);
						v268 = v266.wrapping_add(((v264 as u64)));
						v269 = id159069fb927d55b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v181, v265, v264);
						(((v268 as u64)) as *mut u8).write_unaligned(v269);
						if v188 {
							v280 = v264.wrapping_add(1u32);
							if v188 {
								if ((v280 < 256u32)) {
									v264 = v280;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			v272 = (v216 as u64);
			(((v272.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v272.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `semi_change_semi_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4d6b02165d10824(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v118: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 15] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v122 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v122);
			v125 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v125);
			v128 = (((v66.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v128);
			i344e7372a47bd641(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v69, true, v123, v126, v129, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `cache_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4f9ac3af44c27c8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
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
	let mut v69: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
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
			v32 = id95f822006b66a4e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v7 as u32), v6);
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
						v55 = i6fb3b6c33747a6ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, splat64(a3 as u64));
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
					v69 = bsl_r(v64, and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32)), v39);
					if v65 {
						(v38, v39, v40, v41) = (v64, v69, v63, v62);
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

/// `state_layers`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5060e0bfb38e204(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v16: R<1>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(a1 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = cne_r(v12, splat(4294967295u32 as u32));
				v21 = and_r(v18, clt_r(v13, splat(65u32 as u32)));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v27 = bsl_r(v22, add_r(v13, splat(1u32 as u32)), v13);
						v30 = add64(a2, mul64(cat_w(v13, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
						v31 = fla((cx.fp as u64).wrapping_add(6656), 80);
						v32 = (l64(a0)[first(&v22) & 15] as u64);
						v34 = eq64(a0, splat64(v32 as u64));
						v35 = bic_r(v22, v34);
						v36 = any(&v35);
						if v36 {
							i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v22, a0, v12);
							v40 = fla((cx.fp as u64).wrapping_add(18432), 80);
							cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v22, 80);
							break 'b9;
						} else {
							idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v22, v32, v12);
							v44 = fla((cx.fp as u64).wrapping_add(18432), 80);
							cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v22, 80);
							break 'b9;
						}
					}
					cpy(l64(v30), at((cx.fp as u64).wrapping_add(6656), iota(0), 80), &v22, 80);
					if v23 {
						v54 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v27, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), splat64(52u64 as u64)), v22);
						v55 = bsl_r(v22, v54, v12);
						(v11, v12, v13) = (v22, v55, v27);
						continue 'l1;
					} else {
						v16 = v27;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic50cf6fff38b9668(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	'b5: {
		v6 = k;
		v15 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v16 = fla((cx.fp as u64).wrapping_add(14080), 208);
		i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a1, a2, false);
		v18 = fla((cx.fp as u64).wrapping_add(59392), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(59392), &v6, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v6, 208);
		v21 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, v23);
		v25 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v26 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v27 = fla((cx.fp as u64).wrapping_add(22784), 64);
		i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v24, v26);
		v29 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(43008), &v6, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v6, 64);
		v32 = (((v22 as u64)) as *const u32).read_unaligned();
		v33 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, v32);
		v34 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(20736), &v6, 64);
		v36 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v38 = lda_u32(add64(v36, splat64(8u64 as u64)), v6);
		v40 = cne_r(v38, splat(0u32 as u32));
		v41 = and_r(v6, v40);
		v42 = bic_r(v6, v41);
		v43 = any(&v42);
		if v43 {
			'b6: {
				v45 = ld_u64(((cx.fp as u64).wrapping_add(20736)) as *const u8, iota(0), 64);
				cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(20736), &v42, 64);
				v47 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
				v49 = lda_u32(add64(v47, splat64(0u64 as u64)), v42);
				v50 = add64(v45, splat64(24u64 as u64));
				v51 = lda_u32(v50, v42);
				v53 = cge_r(v51, v49);
				v54 = and_r(v42, v53);
				v55 = bic_r(v42, v54);
				v56 = any(&v55);
				if v56 {
					v61 = mul_r(splat(16u32 as u32), v51);
					sta_u32(v50, v55, v61);
					v63 = add64(v45, splat64(28u64 as u64));
					v64 = lda_u32(v63, v55);
					sta_u32(v63, v55, eor_r(v64, splat(1u32 as u32)));
					v68 = bsl_r(v55, clt_r(v61, v49), splat(if false { u32::MAX } else { 0 }));
					v71 = v68;
					break 'b6;
				} else {
					v71 = splat(if false { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			'b9: {
				v72 = ld_u64(((cx.fp as u64).wrapping_add(20736)) as *const u8, iota(0), 64);
				v73 = fla((cx.fp as u64).wrapping_add(25600), 216);
				i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v42, v15);
				v75 = fla((cx.fp as u64).wrapping_add(55296), 216);
				cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55296), &v42, 216);
				v77 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
				v78 = fla((cx.fp as u64).wrapping_add(32512), 216);
				i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v42, v15);
				cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55296), &v42, 216);
				v82 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v83 = add_r(v77, v82);
				cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(20736), &v42, 64);
				v85 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
				v87 = lda_u32(add64(v85, splat64(4u64 as u64)), v42);
				v88 = mul_r(v83, v87);
				v89 = add64(v72, splat64(32u64 as u64));
				v90 = lda_u32(v89, v42);
				v92 = cge_r(v90, v88);
				v93 = and_r(v42, v92);
				v94 = bic_r(v42, v93);
				v95 = any(&v94);
				if v95 {
					v97 = mul_r(splat(16u32 as u32), v90);
					sta_u32(v89, v94, v97);
					v99 = add64(v72, splat64(36u64 as u64));
					v100 = lda_u32(v99, v94);
					sta_u32(v99, v94, eor_r(v100, splat(1u32 as u32)));
					v104 = bsl_r(v94, clt_r(v97, v88), splat(if false { u32::MAX } else { 0 }));
					v107 = v104;
					break 'b9;
				} else {
					v107 = splat(if false { u32::MAX } else { 0 });
					break 'b9;
				}
			}
			v109 = bsl_r(v42, orr_r(v71, v107), splat(if false { u32::MAX } else { 0 }));
			v59 = v109;
			break 'b5;
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v59;
}

/// `wave_head_claim`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic52a6530e1fcb1c3(cx: Cx) {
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
	ie92cedcf686b2726(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

