//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `names_of`, called.
pub(super) unsafe fn if8a5ae53b6baef81(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v47: R<2>;
	'b5: {
		v0 = k;
		v8 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((cx.fp as u64).wrapping_add(768), 56);
		v11 = fla((cx.fp as u64).wrapping_add(2560), 24);
		ib27e6225865f0a65(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla((cx.fp as u64).wrapping_add(7168), 24);
		cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v0, 24);
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v16 = fla((cx.fp as u64).wrapping_add(817), 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words2(iota(0)); stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v21 = fla((cx.fp as u64).wrapping_add(816), 56);
		v22 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = i91dad9e8d75221c5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	{ let i = words2(iota(0)); stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(818), 56);
	v37 = i1bfa9519fc91a070(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words2(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `delta_group_scan`, called.
pub(super) unsafe fn if91e1384070b6891(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v32: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: bool;
	let mut v36: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v13 = add_r(splat(v11 as u32), a3);
					v15 = clt_r(v13, splat(a2 as u32));
					v16 = and_r(v0, v15);
					v17 = bic_r(v0, v15);
					v19 = add_r(splat(a1 as u32), mul_r(splat(4u32 as u32), v13));
					v21 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
					v22 = ld_u32(base_on(&v16, 0u64.wrapping_add((a0 as u64))), ix_on(v16, v19), 1);
					v23 = bsl_r(v17, splat(0u32 as u32), v22);
					v24 = fla((cx.fp as u64).wrapping_add(2560), 8);
					v25 = fla((cx.fp as u64).wrapping_add(2816), 8);
					ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, v23, a3, a4, a5);
					v27 = fla((cx.fp as u64).wrapping_add(6656), 8);
					cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(6656), &v0, 8);
					cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(2816), &v0, 8);
					v30 = any(&v16);
					if v30 {
						v36 = ld_u32(((cx.fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
						{ let i = words2(v19); stj_u32(v16, add_r(v12, v36), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v41 = fla((cx.fp as u64).wrapping_add(2564), 8);
				v42 = ld_u32(((cx.fp as u64).wrapping_add(2564)) as *const u8, iota(0), 8);
				v43 = add_r(v12, v42);
				v44 = any(&v0);
				if v44 {
					v46 = v11.wrapping_add(a4);
					if v44 {
						if ((v46 < a2)) {
							(v11, v12) = (v46, v43);
							continue 'l3;
						} else {
							v32 = v43;
							break 'b4;
						}
					} else {
						v32 = v43;
						break 'b4;
					}
				} else {
					v32 = v43;
					break 'b4;
				}
			}
		} else {
			v32 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v32;
}

/// `k0_relation`, called.
pub(super) unsafe fn if96f7d494b5d6864(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a3)[first(&v0) & 7] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = icf11ac93084fbc87(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
				v28 = ceq_r(v26, splat(4294967295u32 as u32));
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					sta_u32(a3, v29, a1);
					(v39, v40) = (v29, 3u32);
					break 'b6;
				} else {
					(v39, v40) = (v5, v9);
					break 'b6;
				}
			}
			v41 = bic_r(v0, v39);
			v42 = any(&v41);
			if v42 {
				v44 = ie8a566d047beaa04(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v41, a0, v26);
				sta_u64(a2, v41, v44);
				v46 = bsl_r(v41, splat(4294967295u32 as u32), splat(v40 as u32));
				v34 = v46;
				break 'b5;
			} else {
				v34 = splat(v40 as u32);
				break 'b5;
			}
		} else {
			v32 = ie8426316093c9222(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, v14, v19);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `phase_ixopen`, called.
pub(super) unsafe fn ifa0ce45146a8f669(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v17: u32;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v73: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v254: R<2>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v233: R<4>;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v17 = 0u32;
	v26 = fla((cx.fp as u64).wrapping_add(256), 480);
	cpy(at((cx.fp as u64).wrapping_add(256), iota(0), 480), l64(a1), &v2, 480);
	(v29, v30, v31) = (v2, splat(0u32 as u32), v7);
	'l1: loop {
		v32 = any(&v29);
		if v32 {
			v34 = ld_u32(((cx.fp as u64).wrapping_add(256)) as *const u8, iota(0), 480);
			v36 = clt_r(v30, v34);
			v37 = and_r(v29, v36);
			v38 = any(&v37);
			if v38 {
				v41 = ia7500de9eb9d10a7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, splat64(a0 as u64), v26, v30);
				v42 = add64(v26, splat64(16u64 as u64));
				v43 = cat_w(v30, R([vdupq_n_u32(0); 2]));
				v44 = mul64(v43, splat64(4u64 as u64));
				v46 = lda_u32(add64(v42, v44), v37);
				v47 = add_r(v41, splat(0u32 as u32));
				{ let i = words2(v47); stj_u32(v37, v46, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v53, v54) = (v37, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v55 = any(&v53);
						if v55 {
							v66 = clt_r(v54, v46);
							v67 = and_r(v53, v66);
							v68 = any(&v67);
							if v68 {
								v73 = add64(add64(splat64(a0 as u64), cat_w(v41, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
								v76 = add64(v73, cat_w(mul_r(splat(2u32 as u32), v54), R([vdupq_n_u32(0); 2])));
								v77 = add64(v26, splat64(56u64 as u64));
								v79 = add64(v77, mul64(v43, splat64(32u64 as u64)));
								v83 = lda_u32(add64(v79, mul64(cat_w(v54, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v67);
								sta_u16(v76, v67, and_r(v83, splat(0xffff)));
								v86 = bic_r(v67, v31);
								v87 = any(&v86);
								if v87 {
									v91 = bsl_r(v86, add_r(v54, splat(1u32 as u32)), v54);
									(v53, v54) = (v86, v91);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v57 = bic_r(v37, v31);
						v58 = fla((cx.fp as u64).wrapping_add(260), 480);
						v59 = ld_u32(((cx.fp as u64).wrapping_add(260)) as *const u8, iota(0), 480);
						v61 = cge_r(v30, v59);
						v62 = and_r(v57, v61);
						v63 = any(&v62);
						if v63 {
							'b19: {
								v96 = lda_u32(add64(add64(v26, splat64(36u64 as u64)), v44), v62);
								v99 = cne_r(and_r(v96, splat(2u32 as u32)), splat(0u32 as u32));
								v100 = and_r(v62, v99);
								v101 = bic_r(v62, v99);
								v102 = any(&v100);
								if v102 {
									v111 = fla((cx.fp as u64).wrapping_add(476), 480);
									v112 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v115 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v112, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
									v118 = v115;
									break 'b19;
								} else {
									v118 = splat(v17 as u32);
									break 'b19;
								}
							}
							v119 = bsl_r(v101, splat(0u32 as u32), v118);
							v122 = cne_r(and_r(v96, splat(4u32 as u32)), splat(0u32 as u32));
							v123 = and_r(v62, v122);
							v124 = bic_r(v62, v122);
							v125 = fla((cx.fp as u64).wrapping_add(476), 480);
							v126 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v127 = bsl_r(v124, splat(0u32 as u32), v126);
							v128 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v130 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, mul_r(splat(4u32 as u32), v128), 8u32);
							v132 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, mul_r(splat(8u32 as u32), v119), 8u32);
							v133 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, v127, 8u32);
							v134 = ceq_r(v130, splat(4294967295u32 as u32));
							v136 = orr_r(v134, ceq_r(v132, splat(4294967295u32 as u32)));
							v139 = orr_r(v136, ceq_r(v133, splat(4294967295u32 as u32)));
							v140 = and_r(v62, v139);
							v141 = orr_r(v31, v140);
							v142 = bic_r(v62, v141);
							v143 = any(&v142);
							if v143 {
								v145 = add_r(v41, splat(4u32 as u32));
								{ let i = words2(v145); stj_u32(v142, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v149 = add_r(v41, splat(40u32 as u32));
								v150 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v142, a0, v149, v130, v150, 4u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v142, a0, add_r(v41, splat(56u32 as u32)), v132, v119, 8u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v142, a0, add_r(v41, splat(72u32 as u32)), v133, v127, 1u32);
								(v105, v106) = (v142, v141);
								break 'b18;
							} else {
								(v105, v106) = (v7, v141);
								break 'b18;
							}
						} else {
							(v105, v106) = (v7, v31);
							break 'b18;
						}
					}
					'b26: {
						v107 = bic_r(v57, v105);
						v108 = bic_r(v107, v106);
						v109 = any(&v108);
						if v109 {
							'b27: {
								v158 = ceq_r(v46, splat(1u32 as u32));
								v159 = v158;
								v160 = and_r(v108, v159);
								v161 = fla((cx.fp as u64).wrapping_add(472), 480);
								v162 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v163 = add_r(v162, splat(32u32 as u32));
								v166 = ld_u32(base_on(&v160, 0u64.wrapping_add((a0 as u64))), ix_on(v160, v163), 1);
								v168 = and_r(v158, ceq_r(v166, splat(1u32 as u32)));
								v169 = v168;
								v170 = and_r(v108, v169);
								v171 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v175 = ld_u16(base_on(&v170, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v170, v171), 1);
								v176 = v175;
								v177 = add64(v26, splat64(56u64 as u64));
								v181 = lda_u32(add64(add64(v177, mul64(v43, splat64(32u64 as u64))), splat64(0u64 as u64)), v170);
								v184 = and_r(v168, ceq_r(v176, v181));
								v185 = and_r(v108, v184);
								v186 = any(&v185);
								if v186 {
									v193 = add_r(v41, splat(4u32 as u32));
									{ let i = words2(v193); stj_u32(v185, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v197 = orr_r(v105, v185);
									v200 = v197;
									break 'b27;
								} else {
									v200 = v105;
									break 'b27;
								}
							}
							v201 = bic_r(v108, v200);
							v202 = bic_r(v201, v106);
							v203 = any(&v202);
							if v203 {
								v205 = fla((cx.fp as u64).wrapping_add(484), 480);
								v206 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
								v209 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v202, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v206, splat(1u32 as u32))), 8u32);
								v210 = fla((cx.fp as u64).wrapping_add(476), 480);
								v211 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v213 = cgt_r(v211, splat(1u32 as u32));
								v214 = and_r(v202, v213);
								v215 = bic_r(v202, v213);
								v216 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v219 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v202, a2, 1u32, mul_r(splat(8u32 as u32), bsl_r(v215, splat(1u32 as u32), v216)), 8u32);
								v220 = ceq_r(v209, splat(4294967295u32 as u32));
								v223 = orr_r(v220, ceq_r(v219, splat(4294967295u32 as u32)));
								v224 = and_r(v202, v223);
								v225 = orr_r(v106, v224);
								v226 = bic_r(v202, v200);
								v227 = bic_r(v226, v225);
								v228 = any(&v227);
								if v228 {
									v231 = add_r(v41, splat(24u32 as u32));
									v233 = add64(splat64(a0 as u64), cat_w(v231, R([vdupq_n_u32(0); 2])));
									v234 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									{ let i = words2(v231); stj_u64(v227, cat_w(sub_r(v234, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v238 = add_r(v41, splat(32u32 as u32));
									v239 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v227, a0, v238, v209, add_r(v239, splat(1u32 as u32)), 4u32);
									v242 = add_r(v41, splat(40u32 as u32));
									v243 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v227, a0, v242, v219, v243, 4u32);
									v245 = add_r(v41, splat(48u32 as u32));
									v246 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v248 = add_r(v219, mul_r(splat(4u32 as u32), v246));
									v249 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v227, a0, v245, v248, v249, 4u32);
									v189 = v225;
									break 'b26;
								} else {
									v189 = v225;
									break 'b26;
								}
							} else {
								v189 = v106;
								break 'b26;
							}
						} else {
							v189 = v106;
							break 'b26;
						}
					}
					v190 = bic_r(v37, v189);
					v191 = any(&v190);
					if v191 {
						v254 = bsl_r(v190, add_r(v30, splat(1u32 as u32)), v30);
						(v29, v30, v31) = (v190, v254, v189);
						continue 'l1;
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

/// `probe_past`, called.
pub(super) unsafe fn ifa0fea372ac19155(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v9: bool;
	let mut v11: u32;
	let mut v12: R<4>;
	let mut v14: i64;
	let mut v15: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(352u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		v9 = (v8 != 4294967295u32);
		if v9 {
			v11 = (((v7 as u64)) as *const u32).read_unaligned();
			v12 = i5a8f789c98200417(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a1, a2, v11);
			v14 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
			v15 = ge64s(v12, splat64(v14 as u64));
			v18 = v15;
			break 'b3;
		} else {
			v18 = splat(if v9 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v18;
}

/// `consolidate_enckeys`'s chunk of every lane.
pub(super) unsafe fn ifac825a0bee92b20(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i3ca566eb41c1b6f4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xany`, called.
pub(super) unsafe fn ifadc54e7332d1301(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	'b5: {
		v3 = k;
		v15 = (l64(a0)[first(&v3) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v24 = lda_u64(add64(a0, splat64(176u64 as u64)), v3);
			v28 = lda_u32(add64(v24, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v29 = i1cd38c58c7b913f5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v3, v22, v28);
			v31 = ceq_r(v29, splat(4294967295u32 as u32));
			v32 = and_r(v3, v31);
			v33 = bic_r(v3, v32);
			v34 = any(&v33);
			if v34 {
				v40 = add64(a0, splat64(192u64 as u64));
				v41 = lda_u64(v40, v33);
				v42 = lda_u64(v40, v33);
				v44 = lda_u32(add64(a0, splat64(200u64 as u64)), v33);
				v46 = lda_u32(add64(v42, splat64(324u64 as u64)), v33);
				v53 = lda_u32(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, v44), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v33);
				v55 = i85e66bd2296e7fa7(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v33, a0, v29, splat(a2 as u32), v53);
				v57 = ceq_r(v55, splat(4294967295u32 as u32));
				v58 = and_r(v33, v57);
				v59 = orr_r(v32, v58);
				v60 = bic_r(v33, v59);
				v61 = any(&v60);
				if v61 {
					'b10: {
						v64 = fla((cx.fp as u64).wrapping_add(10240), 368);
						v65 = fla((cx.fp as u64).wrapping_add(22016), 368);
						v66 = (l64(a0)[first(&v60) & 7] as u64);
						v68 = eq64(a0, splat64(v66 as u64));
						v69 = bic_r(v60, v68);
						v70 = any(&v69);
						if v70 {
							ic62c1389a5429b64(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v60, a0, a1, v29, v55);
							v74 = fla((cx.fp as u64).wrapping_add(69632), 368);
							cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(69632), &v60, 368);
							break 'b10;
						} else {
							i9e2d2ee1afa77603(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v60, v66, a1, v29, v55);
							v78 = fla((cx.fp as u64).wrapping_add(69632), 368);
							cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(69632), &v60, 368);
							break 'b10;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22016), &v60, 368);
					v82 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v60, v64);
					(v84, v85, v86, v87) = (v60, v82, splat(if false { u32::MAX } else { 0 }), v59);
					'l11: loop {
						'b16: {
							v88 = any(&v84);
							if v88 {
								v96 = cne_r(v85, splat(4294967295u32 as u32));
								v97 = and_r(v84, v96);
								v98 = any(&v97);
								if v98 {
									v101 = i4308f7c2d2be04e6(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v97, a0, a1, v29, v55, v85);
									v102 = v101;
									v103 = and_r(v97, v102);
									v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v86);
									v105 = orr_r(v87, v103);
									v106 = bic_r(v97, v105);
									v107 = any(&v106);
									if v107 {
										v110 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v106, v64);
										v111 = bsl_r(v106, v110, v85);
										(v84, v85, v86, v87) = (v106, v111, v104, v105);
										continue 'l11;
									} else {
										(v90, v91) = (v105, v104);
										break 'b16;
									}
								} else {
									(v90, v91) = (v87, v86);
									break 'b16;
								}
							} else {
								(v90, v91) = (v87, v86);
								break 'b16;
							}
						}
						v92 = bic_r(v60, v90);
						v93 = bsl_r(v92, splat(if false { u32::MAX } else { 0 }), v91);
						v38 = v93;
						break 'b5;
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = i9fea403a7c86e9a8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v15, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `delta_guard_inner`, called.
pub(super) unsafe fn ifb0cdf3505d95760(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: R<2>) {
	let mut v5: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v108: R<2>;
	let mut v123: u64;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v147: R<2>;
	let mut v152: u32;
	let mut v160: u32;
	let mut v174: u32;
	let mut v182: u32;
	v5 = k;
	v48 = (((a1 as u64)) as *const u32).read_unaligned();
	v50 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = cne_r(a24, splat(0u32 as u32));
	v73 = and_r(v5, v72);
	v74 = bic_r(v5, v73);
	v75 = any(&v74);
	if v75 {
		v77 = (cx.fp as u64).wrapping_add(7680);
		v78 = (cx.fp as u64).wrapping_add(13312);
		ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v74, a0, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23);
		v80 = (cx.fp as u64).wrapping_add(38400);
		core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
		core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
		v83 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v74, v77, v48);
		v84 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v84 as u64) as *mut u8, 0, 32);
		(((v84 as u64)) as *mut u32).write_unaligned(v50);
		v87 = (cx.fp as u64).wrapping_add(19204);
		(((v87 as u64)) as *mut u32).write_unaligned(v52);
		v89 = (cx.fp as u64).wrapping_add(19208);
		(((v89 as u64)) as *mut u32).write_unaligned(v54);
		v91 = (cx.fp as u64).wrapping_add(19212);
		(((v91 as u64)) as *mut u32).write_unaligned(v56);
		v93 = (cx.fp as u64).wrapping_add(19216);
		(((v93 as u64)) as *mut u32).write_unaligned(v58);
		v95 = (cx.fp as u64).wrapping_add(19220);
		(((v95 as u64)) as *mut u32).write_unaligned(v60);
		v97 = (cx.fp as u64).wrapping_add(19224);
		(((v97 as u64)) as *mut u32).write_unaligned(v62);
		v99 = (cx.fp as u64).wrapping_add(19228);
		(((v99 as u64)) as *mut u32).write_unaligned(v64);
		(v103, v104, v105) = (v74, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v106 = any(&v103);
				if v106 {
					v115 = clt_r(v104, splat(v66 as u32));
					v118 = and_r(v115, clt_r(v104, splat(8u32 as u32)));
					v119 = and_r(v103, v118);
					v120 = any(&v119);
					if v120 {
						v123 = v83.wrapping_add(320u64);
						v127 = ld_u32((0u64.wrapping_add((v84 as u64))) as *const u8, ix_on(v119, v104), 4);
						v128 = mul_r(splat(4u32 as u32), v127);
						v131 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v119, v128), 1);
						v133 = and_r(cne_r(v131, splat(0u32 as u32)), splat(1));
						v139 = ceq_r(v133, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(splat(v68 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v104.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
						v140 = and_r(v119, v139);
						v141 = bsl_r(v140, splat(if false { u32::MAX } else { 0 }), v105);
						v142 = bic_r(v119, v73);
						v143 = any(&v142);
						if v143 {
							v147 = bsl_r(v142, add_r(v104, splat(1u32 as u32)), v104);
							(v103, v104, v105) = (v142, v147, v141);
							continue 'l3;
						} else {
							v108 = v141;
							break 'b8;
						}
					} else {
						v108 = v105;
						break 'b8;
					}
				} else {
					v108 = v105;
					break 'b8;
				}
			}
			v109 = v108;
			v110 = and_r(v74, v109);
			v111 = orr_r(v73, v110);
			v112 = bic_r(v74, v111);
			v113 = any(&v112);
			if v113 {
				if v113 {
					if ((0u32 < v70)) {
						v152 = 0u32;
						'l17: loop {
							'b21: {
								if v113 {
									v160 = 0u32;
									'l20: loop {
										(((a2.wrapping_add((((v152.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))).wrapping_add(32u32).wrapping_add(v160) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v113 {
											v174 = v160.wrapping_add(1u32);
											if v113 {
												if ((v174 < 32u32)) {
													v160 = v174;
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
							if v113 {
								v182 = v152.wrapping_add(1u32);
								if v113 {
									if ((v182 < v70)) {
										v152 = v182;
										continue 'l17;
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
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `wv_px_code`, called.
pub(super) unsafe fn ifb0ea354471bf9a1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v1: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v30: bool;
	let mut v28: bool;
	let mut v60: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v47: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v78: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v93: u32;
	'b3: {
		v1 = k;
		v20 = i7af7547b0a3ef9cb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a3);
		v21 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v20, a4);
		v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
		v25 = (v24 == 6u32);
		if v25 {
			v30 = v25;
			break 'b3;
		} else {
			v28 = (v24 == 8u32);
			v30 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v30 {
			v60 = 0u32;
			break 'b6;
		} else {
			v35 = a0.wrapping_add(((v21.wrapping_add(12u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((((v36 & 255u32)) != 255u32)) {
				v60 = 0u32;
				break 'b6;
			} else {
				if ((v24 == 7u32)) {
					v60 = 0u32;
					break 'b6;
				} else {
					if ((v24 == 5u32)) {
						v60 = 0u32;
						break 'b6;
					} else {
						v47 = (((v35 as u64)) as *const u32).read_unaligned();
						if ((((v47.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v60 = 0u32;
							break 'b6;
						} else {
							v56 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v57 = i434e77a1a391f423(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a1, v56);
							if ((v57 == 4294967295u32)) {
								v60 = 0u32;
								break 'b6;
							} else {
								v69 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v57).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v69 == 4294967295u32)) {
									v60 = 0u32;
									break 'b6;
								} else {
									if ((v69.checked_div(8u32).unwrap_or(0) != a2)) {
										v60 = 0u32;
										break 'b6;
									} else {
										v78 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v84 = (((a1.wrapping_add(((v78.wrapping_add(128u32.wrapping_mul(v69)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v84 != 0u32)))) {
											v60 = 0u32;
											break 'b6;
										} else {
											v89 = v69.checked_rem(8u32).unwrap_or(0);
											v90 = i876484710c5a5a4c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v21);
											v93 = ((v89 | v90.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v60 = v93;
											break 'b6;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v60;
}

/// `po_walk`, called.
pub(super) unsafe fn ifb6db2057e1920a2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<4>, a7: bool, a8: R<4>) -> R<2> {
	let mut v7: R<2>;
	let mut v21: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: R<4>;
	let mut v50: u32;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v56: R<2>;
	let mut v62: bool;
	let mut v81: bool;
	let mut v64: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v102: bool;
	let mut v636: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v120: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v645: u32;
	let mut v646: R<2>;
	let mut v643: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v647: u64;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: bool;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v275: R<4>;
	let mut v277: R<4>;
	let mut v279: R<4>;
	let mut v281: R<4>;
	let mut v283: R<4>;
	let mut v285: R<4>;
	let mut v287: R<4>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v273: R<2>;
	let mut v660: R<4>;
	let mut v664: R<2>;
	let mut v667: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v255: R<2>;
	let mut v294: bool;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v164: u64;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v296: R<2>;
	let mut v669: u32;
	let mut v177: R<4>;
	let mut v181: R<4>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v185: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v346: bool;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v222: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<4>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v223: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v337: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<4>;
	let mut v570: R<4>;
	let mut v571: R<4>;
	let mut v572: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v578: R<4>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: bool;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<4>;
	let mut v588: R<4>;
	let mut v590: R<4>;
	let mut v591: R<4>;
	let mut v594: R<4>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v595: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v551: R<2>;
	let mut v600: R<4>;
	let mut v601: R<2>;
	let mut v604: R<2>;
	let mut v608: R<4>;
	let mut v609: R<4>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<4>;
	let mut v620: R<4>;
	let mut v423: R<4>;
	let mut v424: R<4>;
	let mut v425: u64;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: u64;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v626: R<4>;
	let mut v628: R<4>;
	let mut v630: R<4>;
	let mut v632: R<2>;
	let mut v438: R<4>;
	let mut v442: R<4>;
	let mut v446: R<4>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v473: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v486: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v496: R<2>;
	let mut v487: R<2>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v530: R<4>;
	let mut v531: R<4>;
	let mut v533: R<4>;
	let mut v534: R<4>;
	let mut v536: R<4>;
	let mut v537: R<4>;
	let mut v539: R<4>;
	let mut v540: R<4>;
	let mut v542: R<4>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v500: R<4>;
	let mut v502: R<4>;
	let mut v503: R<4>;
	let mut v504: R<4>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<4>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v515: R<4>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v521: R<2>;
	let mut v524: R<2>;
	let mut v498: R<2>;
	let mut v525: R<2>;
	'b4: {
		v7 = k;
		v21 = R([vdupq_n_u32(0); 2]);
		v34 = false;
		v36 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v37 = add64(a1, splat64(52u64 as u64));
		v38 = lda_u32(v37, v7);
		v40 = ceq_r(v38, splat(64u32 as u32));
		v41 = bic_r(v7, v40);
		v42 = lda_u32(v37, v41);
		v46 = bsl_w(v41, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v42, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v50 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), splat(v50 as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u8 as u32));
				v56 = add_r(v36, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v56, splat(4u32.wrapping_mul(v50) as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u32 as u32));
				v62 = any(&v7);
				if v62 {
					v64 = v50.wrapping_add(1u32);
					if v62 {
						if ((v64 < 64u32)) {
							v50 = v64;
							continue 'l3;
						} else {
							(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v81 = any(&v72);
			if v81 {
				v87 = ne64(v73, v46);
				v88 = and_r(v72, v87);
				v89 = any(&v88);
				if v89 {
					(v94, v95, v96, v97, v98, v99, v100, v101) = (v88, splat(0u32 as u32), v73, v74, v75, v76, v77, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v102 = any(&v94);
							if v102 {
								v113 = lda_u32(v37, v94);
								v115 = clt_r(v95, v113);
								v116 = and_r(v94, v115);
								v117 = any(&v116);
								if v117 {
									'b37: {
										v120 = cat_w(v95, R([vdupq_n_u32(0); 2]));
										v124 = ne64(and_r(shrv64(v96, and_r(lo::<2, 4>(v120), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
										v125 = and_r(v116, v124);
										v126 = bic_r(v116, v125);
										v127 = bic_r(v126, v97);
										v128 = any(&v127);
										if v128 {
											'b43: {
												v131 = fla((cx.fp as u64).wrapping_add(13056), 4);
												v132 = i2a3003e455589146(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v127, a0, a1, v95, v96, v131);
												v133 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13056)) as *const u32).add(4 * r))));
												v134 = ceq_r(v133, splat(0u32 as u32));
												v135 = v134;
												v136 = bic_r(v127, v135);
												v137 = any(&v136);
												if v137 {
													v149 = i2198958f9d58f6b8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v136, a0, a1, v95, v96);
													v151 = bsl_r(v136, ceq_r(v149, R([vdupq_n_u32(0); 2])), v134);
													v154 = v151;
													break 'b43;
												} else {
													v154 = v134;
													break 'b43;
												}
											}
											v155 = v154;
											v156 = and_r(v127, v155);
											v157 = orr_r(v125, v156);
											v158 = bic_r(v127, v157);
											v159 = bic_r(v158, v97);
											v160 = any(&v159);
											if v160 {
												'b61: {
													v162 = fla((cx.fp as u64).wrapping_add(13312), 48);
													v163 = fla((cx.fp as u64).wrapping_add(14848), 48);
													v164 = (l64(a0)[first(&v159) & 7] as u64);
													v166 = eq64(a0, splat64(v164 as u64));
													v167 = bic_r(v159, v166);
													v168 = (l64(a1)[first(&v159) & 7] as u64);
													v170 = eq64(a1, splat64(v168 as u64));
													v171 = bic_r(v159, v170);
													v172 = orr_r(v167, v171);
													v173 = any(&v172);
													if v173 {
														iefe3c9e592e06351(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v159, a0, a1, v95, v96);
														v177 = fla((cx.fp as u64).wrapping_add(34304), 48);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(34304), &v159, 48);
														break 'b61;
													} else {
														ie11ff14e6c1e4f64(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v159, v164, v168, v95, v96);
														v181 = fla((cx.fp as u64).wrapping_add(34304), 48);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(34304), &v159, 48);
														break 'b61;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(14848), &v159, 48);
												v185 = fla((cx.fp as u64).wrapping_add(13356), 48);
												v186 = ld_u32(((cx.fp as u64).wrapping_add(13356)) as *const u8, iota(0), 48);
												v188 = ceq_r(v186, splat(0u32 as u32));
												v189 = and_r(v159, v188);
												v190 = bsl_r(v189, splat(if false { u32::MAX } else { 0 }), v98);
												v191 = orr_r(v97, v189);
												v192 = bic_r(v159, v157);
												v193 = bic_r(v192, v191);
												v194 = any(&v193);
												if v194 {
													'b79: {
														v196 = i6b8bee3882f7dff8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v193, v162, v99, v100);
														v197 = bsl_w(v193, v196, v99);
														v198 = fla((cx.fp as u64).wrapping_add(13320), 48);
														v199 = ld_u64(((cx.fp as u64).wrapping_add(13320)) as *const u8, iota(0), 48);
														v200 = ge64(splat64(4294967295u64 as u64), v100);
														v203 = and_r(v200, ge64(splat64(4294967295u64 as u64), v199));
														v204 = and_r(v193, v203);
														v206 = shr64(mul64(v100, v199), (16u64 as u32) % 64);
														v207 = bic_r(v193, v157);
														v208 = bic_r(v207, v204);
														v209 = any(&v208);
														if v209 {
															v213 = ge64(v100, v199);
															v214 = bic_r(v208, v213);
															v215 = bsl_w(v214, v199, v100);
															v216 = bsl_w(v214, v100, v199);
															v218 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v208, shr64(v215, (16u64 as u32) % 64), v216);
															v219 = bsl_w(v208, v218, v206);
															v222 = v219;
															break 'b79;
														} else {
															v222 = v206;
															break 'b79;
														}
													}
													'b92: {
														v223 = bsl_w(v193, v222, v100);
														if a7 {
															v228 = add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), v95), R([vdupq_n_u32(0); 2])));
															v229 = fla((cx.fp as u64).wrapping_add(13352), 48);
															v230 = ld_u32(((cx.fp as u64).wrapping_add(13352)) as *const u8, iota(0), 48);
															sta_u8(v228, v193, and_r(v230, splat(0xff)));
															v233 = add_r(v36, splat(152u32 as u32));
															v237 = add64(a6, cat_w(add_r(v233, mul_r(splat(4u32 as u32), v95)), R([vdupq_n_u32(0); 2])));
															v238 = fla((cx.fp as u64).wrapping_add(13336), 48);
															v239 = ld_u64(((cx.fp as u64).wrapping_add(13336)) as *const u8, iota(0), 48);
															v241 = lt64(splat64(4294967295u64 as u64), v239);
															v242 = bic_r(v193, v241);
															v243 = ld_u64(((cx.fp as u64).wrapping_add(13336)) as *const u8, iota(0), 48);
															sta_u32(v237, v193, bsl_r(v242, (lo::<2, 4>(v243)), splat(4294967295u32 as u32)));
															break 'b92;
														} else {
															break 'b92;
														}
													}
													v251 = bsl_w(v193, orr_r(v96, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v120), splat(63)))), v96);
													v252 = bsl_r(v193, splat(if true { u32::MAX } else { 0 }), v101);
													(v140, v141, v142, v143, v144, v145) = (v191, v251, v190, v197, v223, v252);
													break 'b37;
												} else {
													(v140, v141, v142, v143, v144, v145) = (v191, v96, v190, v99, v100, v101);
													break 'b37;
												}
											} else {
												(v140, v141, v142, v143, v144, v145) = (v97, v96, v98, v99, v100, v101);
												break 'b37;
											}
										} else {
											(v140, v141, v142, v143, v144, v145) = (v97, v96, v98, v99, v100, v101);
											break 'b37;
										}
									}
									v146 = bic_r(v116, v140);
									v147 = any(&v146);
									if v147 {
										v255 = bsl_r(v146, add_r(v95, splat(1u32 as u32)), v95);
										(v94, v95, v96, v97, v98, v99, v100, v101) = (v146, v255, v141, v140, v142, v143, v144, v145);
										continue 'l16;
									} else {
										(v104, v105, v106, v107, v108, v109) = (v140, v145, v141, v142, v143, v144);
										break 'b26;
									}
								} else {
									(v104, v105, v106, v107, v108, v109) = (v97, v101, v96, v98, v99, v100);
									break 'b26;
								}
							} else {
								(v104, v105, v106, v107, v108, v109) = (v97, v101, v96, v98, v99, v100);
								break 'b26;
							}
						}
						'b40: {
							v110 = bic_r(v88, v104);
							v111 = any(&v110);
							if v111 {
								v258 = v105;
								v259 = and_r(v110, v258);
								v260 = bic_r(v110, v259);
								v261 = bic_r(v260, v104);
								v262 = any(&v261);
								if v262 {
									v275 = fla((cx.fp as u64).wrapping_add(13056), 48);
									{ let i = words2(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v277 = fla((cx.fp as u64).wrapping_add(13064), 48);
									{ let i = words2(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v279 = fla((cx.fp as u64).wrapping_add(13072), 48);
									{ let i = words2(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v281 = fla((cx.fp as u64).wrapping_add(13080), 48);
									{ let i = words2(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v283 = fla((cx.fp as u64).wrapping_add(13088), 48);
									{ let i = words2(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v285 = fla((cx.fp as u64).wrapping_add(13096), 48);
									{ let i = words2(iota(0)); stj_u32(v261, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v287 = fla((cx.fp as u64).wrapping_add(13100), 48);
									{ let i = words2(iota(0)); stj_u32(v261, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									(v291, v292, v293) = (v261, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
									'l46: loop {
										'b58: {
											v294 = any(&v291);
											if v294 {
												v298 = lda_u32(v37, v291);
												v299 = clt_r(v292, v298);
												v302 = and_r(v299, ceq_r(v293, R([vdupq_n_u32(0); 2])));
												v303 = and_r(v291, v302);
												v304 = any(&v303);
												if v304 {
													'b69: {
														v310 = eq64(and_r(shrv64(v106, and_r(lo::<2, 4>(cat_w(v292, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
														v311 = v310;
														v312 = and_r(v303, v311);
														v313 = any(&v312);
														if v313 {
															v316 = i1746351365a1ba5c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v312, a0, a1, v292);
															v317 = bsl_r(v312, v316, v310);
															v320 = v317;
															break 'b69;
														} else {
															v320 = v310;
															break 'b69;
														}
													}
													'b80: {
														v321 = v320;
														v322 = and_r(v303, v321);
														v323 = any(&v322);
														if v323 {
															v325 = i2198958f9d58f6b8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v322, a0, a1, v292, v106);
															v326 = bsl_r(v322, v325, v320);
															v329 = v326;
															break 'b80;
														} else {
															v329 = v320;
															break 'b80;
														}
													}
													v330 = v329;
													v331 = and_r(v303, v330);
													v332 = bsl_r(v331, splat(if true { u32::MAX } else { 0 }), v293);
													v333 = bic_r(v303, v104);
													v334 = any(&v333);
													if v334 {
														v337 = bsl_r(v333, add_r(v292, splat(1u32 as u32)), v292);
														(v291, v292, v293) = (v333, v337, v332);
														continue 'l46;
													} else {
														v296 = v332;
														break 'b58;
													}
												} else {
													v296 = v293;
													break 'b58;
												}
											} else {
												v296 = v293;
												break 'b58;
											}
										}
										(v340, v341, v342, v343, v344, v345) = (v261, splat(0u32 as u32), v104, v107, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }));
										'l64: loop {
											'b78: {
												v346 = any(&v340);
												if v346 {
													v356 = clt_r(v341, splat(64u32 as u32));
													v357 = and_r(v340, v356);
													v358 = any(&v357);
													if v358 {
														'b89: {
															v362 = ceq_r(a3, splat(2u32 as u32));
															v363 = and_r(v357, v362);
															v364 = bic_r(v357, v362);
															v366 = lda_u64(add64(a1, splat64(16u64 as u64)), v363);
															v371 = lda_u8(add64(v366, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v341), R([vdupq_n_u32(0); 2]))), v363);
															v373 = bsl_r(v364, v341, v371);
															v374 = lda_u32(v37, v357);
															v375 = cge_r(v373, v374);
															v380 = orr_r(v375, ne64(and_r(shrv64(v106, and_r(lo::<2, 4>(cat_w(v373, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
															v381 = v380;
															v382 = bic_r(v357, v381);
															v383 = any(&v382);
															if v383 {
																v386 = i1746351365a1ba5c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v382, a0, a1, v373);
																v388 = bsl_r(v382, ceq_r(v386, R([vdupq_n_u32(0); 2])), v380);
																v391 = v388;
																break 'b89;
															} else {
																v391 = v380;
																break 'b89;
															}
														}
														'b99: {
															v392 = v391;
															v393 = and_r(v357, v392);
															v394 = bic_r(v357, v393);
															v395 = bic_r(v394, v342);
															v396 = any(&v395);
															if v396 {
																'b101: {
																	v398 = v296;
																	v399 = and_r(v395, v398);
																	v400 = any(&v399);
																	if v400 {
																		v410 = i2198958f9d58f6b8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v399, a0, a1, v373, v106);
																		v412 = bsl_r(v399, ceq_r(v410, R([vdupq_n_u32(0); 2])), v296);
																		v415 = v412;
																		break 'b101;
																	} else {
																		v415 = v296;
																		break 'b101;
																	}
																}
																v416 = v415;
																v417 = and_r(v395, v416);
																v418 = orr_r(v393, v417);
																v419 = bic_r(v395, v418);
																v420 = bic_r(v419, v342);
																v421 = any(&v420);
																if v421 {
																	'b111: {
																		v423 = fla((cx.fp as u64).wrapping_add(15616), 48);
																		v424 = fla((cx.fp as u64).wrapping_add(17152), 48);
																		v425 = (l64(a0)[first(&v420) & 7] as u64);
																		v427 = eq64(a0, splat64(v425 as u64));
																		v428 = bic_r(v420, v427);
																		v429 = (l64(a1)[first(&v420) & 7] as u64);
																		v431 = eq64(a1, splat64(v429 as u64));
																		v432 = bic_r(v420, v431);
																		v433 = orr_r(v428, v432);
																		v434 = any(&v433);
																		if v434 {
																			iefe3c9e592e06351(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v420, a0, a1, v373, v106);
																			v438 = fla((cx.fp as u64).wrapping_add(34304), 48);
																			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(34304), &v420, 48);
																			break 'b111;
																		} else {
																			ie11ff14e6c1e4f64(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v420, v425, v429, v373, v106);
																			v442 = fla((cx.fp as u64).wrapping_add(34304), 48);
																			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(34304), &v420, 48);
																			break 'b111;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(17152), &v420, 48);
																	v446 = fla((cx.fp as u64).wrapping_add(15660), 48);
																	v447 = ld_u32(((cx.fp as u64).wrapping_add(15660)) as *const u8, iota(0), 48);
																	v449 = ceq_r(v447, splat(0u32 as u32));
																	v450 = and_r(v420, v449);
																	v451 = bsl_r(v450, splat(if false { u32::MAX } else { 0 }), v343);
																	v452 = orr_r(v342, v450);
																	v453 = bic_r(v420, v418);
																	v454 = bic_r(v453, v452);
																	v455 = any(&v454);
																	if v455 {
																		'b118: {
																			v457 = fla((cx.fp as u64).wrapping_add(18688), 4);
																			v458 = i2a3003e455589146(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v454, a0, a1, v373, v106, v457);
																			v459 = cne_r(v458, splat(0u32 as u32));
																			v460 = and_r(v459, splat(1));
																			v462 = ceq_r(v344, splat(4294967295u32 as u32));
																			v463 = bic_r(v454, v462);
																			v464 = any(&v463);
																			if v464 {
																				'b121: {
																					v468 = cne_r(a3, splat(1u32 as u32));
																					v469 = bic_r(v463, v468);
																					v470 = any(&v469);
																					if v470 {
																						'b126: {
																							v480 = and_r(v459, ceq_r(v345, R([vdupq_n_u32(0); 2])));
																							v481 = v480;
																							v482 = bic_r(v469, v481);
																							v483 = any(&v482);
																							if v483 {
																								'b127: {
																									v490 = ceq_r(v460, and_r(v345, splat(1)));
																									v491 = v490;
																									v492 = and_r(v482, v491);
																									v493 = any(&v492);
																									if v493 {
																										v500 = fla((cx.fp as u64).wrapping_add(19968), 48);
																										cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(15616), &v492, 48);
																										v502 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																										v503 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v492, v502, 65536u64);
																										v504 = fla((cx.fp as u64).wrapping_add(19976), 48);
																										v505 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																										v506 = add64(v503, v505);
																										v508 = lt64(v506, v503);
																										v509 = bic_r(v492, v508);
																										v510 = bsl_w(v509, v506, splat64(18446744073709551615u64 as u64));
																										cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(13056), &v492, 48);
																										v512 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																										v513 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v492, v512, 65536u64);
																										v514 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																										v515 = add64(v513, v514);
																										v517 = lt64(v515, v513);
																										v518 = bic_r(v492, v517);
																										v521 = bsl_r(v492, lt64(v510, bsl_w(v518, v515, splat64(18446744073709551615u64 as u64))), v490);
																										v524 = v521;
																										break 'b127;
																									} else {
																										v524 = v490;
																										break 'b127;
																									}
																								}
																								v525 = bsl_r(v482, v524, v480);
																								v496 = v525;
																								break 'b126;
																							} else {
																								v496 = v480;
																								break 'b126;
																							}
																						}
																						v498 = bsl_r(v469, and_r(v496, splat(1)), splat((0i64 as i32) as u32));
																						v486 = v498;
																						break 'b121;
																					} else {
																						v486 = splat((0i64 as i32) as u32);
																						break 'b121;
																					}
																				}
																				v487 = bsl_r(v463, v486, splat((1i64 as i32) as u32));
																				v473 = v487;
																				break 'b118;
																			} else {
																				v473 = splat((1i64 as i32) as u32);
																				break 'b118;
																			}
																		}
																		v475 = cne_r(v473, R([vdupq_n_u32(0); 2]));
																		v476 = and_r(v454, v475);
																		v477 = any(&v476);
																		if v477 {
																			v527 = bsl_r(v476, v373, v344);
																			v528 = ld_u64(((cx.fp as u64).wrapping_add(15616)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v476, v528, |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v530 = fla((cx.fp as u64).wrapping_add(15624), 48);
																			v531 = ld_u64(((cx.fp as u64).wrapping_add(15624)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v476, v531, |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v533 = fla((cx.fp as u64).wrapping_add(15632), 48);
																			v534 = ld_u64(((cx.fp as u64).wrapping_add(15632)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v476, v534, |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v536 = fla((cx.fp as u64).wrapping_add(15640), 48);
																			v537 = ld_u64(((cx.fp as u64).wrapping_add(15640)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v476, v537, |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v539 = fla((cx.fp as u64).wrapping_add(15648), 48);
																			v540 = ld_u64(((cx.fp as u64).wrapping_add(15648)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u64(v476, v540, |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v542 = fla((cx.fp as u64).wrapping_add(15656), 48);
																			v543 = ld_u32(((cx.fp as u64).wrapping_add(15656)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u32(v476, v543, |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v545 = ld_u32(((cx.fp as u64).wrapping_add(15660)) as *const u8, iota(0), 48);
																			{ let i = words2(iota(0)); stj_u32(v476, v545, |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v547 = bsl_r(v476, v459, v345);
																			(v403, v404, v405, v406) = (v452, v451, v527, v547);
																			break 'b99;
																		} else {
																			(v403, v404, v405, v406) = (v452, v451, v344, v345);
																			break 'b99;
																		}
																	} else {
																		(v403, v404, v405, v406) = (v452, v451, v344, v345);
																		break 'b99;
																	}
																} else {
																	(v403, v404, v405, v406) = (v342, v343, v344, v345);
																	break 'b99;
																}
															} else {
																(v403, v404, v405, v406) = (v342, v343, v344, v345);
																break 'b99;
															}
														}
														v407 = bic_r(v357, v403);
														v408 = any(&v407);
														if v408 {
															v551 = bsl_r(v407, add_r(v341, splat(1u32 as u32)), v341);
															(v340, v341, v342, v343, v344, v345) = (v407, v551, v403, v404, v405, v406);
															continue 'l64;
														} else {
															(v348, v349, v350, v351) = (v403, v405, v404, v406);
															break 'b78;
														}
													} else {
														(v348, v349, v350, v351) = (v342, v344, v343, v345);
														break 'b78;
													}
												} else {
													(v348, v349, v350, v351) = (v342, v344, v343, v345);
													break 'b78;
												}
											}
											v352 = bic_r(v261, v348);
											v353 = any(&v352);
											if v353 {
												v555 = ceq_r(v349, splat(4294967295u32 as u32));
												v556 = and_r(v352, v555);
												v557 = bsl_r(v556, splat(if false { u32::MAX } else { 0 }), v350);
												v558 = orr_r(v348, v556);
												v559 = bic_r(v352, v259);
												v560 = bic_r(v559, v558);
												v561 = any(&v560);
												if v561 {
													'b100: {
														v565 = ceq_r(v351, R([vdupq_n_u32(0); 2]));
														v566 = and_r(v560, v565);
														v568 = bsl_r(v566, add_r(v78, splat(1u32 as u32)), v78);
														v569 = i6b8bee3882f7dff8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v560, v275, v108, v109);
														v570 = bsl_w(v560, v569, v108);
														v571 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 48);
														v572 = ge64(splat64(4294967295u64 as u64), v109);
														v575 = and_r(v572, ge64(splat64(4294967295u64 as u64), v571));
														v576 = and_r(v560, v575);
														v578 = shr64(mul64(v109, v571), (16u64 as u32) % 64);
														v579 = bic_r(v560, v259);
														v580 = bic_r(v579, v576);
														v581 = any(&v580);
														if v581 {
															v585 = ge64(v109, v571);
															v586 = bic_r(v580, v585);
															v587 = bsl_w(v586, v571, v109);
															v588 = bsl_w(v586, v109, v571);
															v590 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v580, shr64(v587, (16u64 as u32) % 64), v588);
															v591 = bsl_w(v580, v590, v578);
															v594 = v591;
															break 'b100;
														} else {
															v594 = v578;
															break 'b100;
														}
													}
													'b108: {
														v595 = bsl_w(v560, v594, v109);
														if a7 {
															v600 = add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), v349), R([vdupq_n_u32(0); 2])));
															v601 = ld_u32(((cx.fp as u64).wrapping_add(13096)) as *const u8, iota(0), 48);
															sta_u8(v600, v560, and_r(v601, splat(0xff)));
															v604 = add_r(v36, splat(152u32 as u32));
															v608 = add64(a6, cat_w(add_r(v604, mul_r(splat(4u32 as u32), v349)), R([vdupq_n_u32(0); 2])));
															v609 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 48);
															v611 = lt64(splat64(4294967295u64 as u64), v609);
															v612 = bic_r(v560, v611);
															v613 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 48);
															sta_u32(v608, v560, bsl_r(v612, (lo::<2, 4>(v613)), splat(4294967295u32 as u32)));
															v620 = add64(a6, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v79), R([vdupq_n_u32(0); 2])));
															sta_u8(v620, v560, and_r(v349, splat(0xff)));
															break 'b108;
														} else {
															break 'b108;
														}
													}
													v626 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v349, R([vdupq_n_u32(0); 2]))), splat(63)));
													v628 = bsl_w(v560, orr_r(v80, v626), v80);
													v630 = bsl_w(v560, orr_r(v106, v626), v106);
													v632 = bsl_r(v560, add_r(v79, splat(1u32 as u32)), v79);
													(v265, v266, v267, v268, v269, v270, v271, v272) = (v558, v630, v557, v570, v595, v568, v632, v628);
													break 'b40;
												} else {
													(v265, v266, v267, v268, v269, v270, v271, v272) = (v558, v106, v557, v108, v109, v78, v79, v80);
													break 'b40;
												}
											} else {
												(v265, v266, v267, v268, v269, v270, v271, v272) = (v348, v106, v350, v108, v109, v78, v79, v80);
												break 'b40;
											}
										}
									}
								} else {
									(v265, v266, v267, v268, v269, v270, v271, v272) = (v104, v106, v107, v108, v109, v78, v79, v80);
									break 'b40;
								}
							} else {
								(v265, v266, v267, v268, v269, v270, v271, v272) = (v104, v106, v107, v108, v109, v78, v79, v80);
								break 'b40;
							}
						}
						v273 = bic_r(v88, v265);
						(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v273, v266, v265, v267, v268, v269, v270, v271, v272);
						continue 'l4;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b23: {
			v83 = bic_r(v7, v74);
			v84 = any(&v83);
			if v84 {
				'b29: {
					if a7 {
						if v84 {
							(v645, v646) = (0u32, v79);
							'l34: loop {
								'b47: {
									v647 = (v645 as u64);
									v651 = eq64(and_r(shr64(v80, (v647 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v652 = and_r(v83, v651);
									v653 = any(&v652);
									if v653 {
										v660 = add64(a6, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v646), R([vdupq_n_u32(0); 2])));
										sta_u8(v660, v652, splat(((v645 as u8)) as u32));
										v664 = bsl_r(v652, add_r(v646, splat(1u32 as u32)), v646);
										v667 = v664;
										break 'b47;
									} else {
										v667 = v646;
										break 'b47;
									}
								}
								if v84 {
									v669 = v645.wrapping_add(1u32);
									if v84 {
										if ((v669 < 64u32)) {
											(v645, v646) = (v669, v667);
											continue 'l34;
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
					} else {
						break 'b29;
					}
				}
				sta_u64(a4, v83, v76);
				sta_u32(a5, v83, v78);
				sta_u32(a8, v83, v79);
				v643 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), v75);
				v636 = v643;
				break 'b23;
			} else {
				v636 = v75;
				break 'b23;
			}
		}
		return v636;
	}
}

/// `semi_change_clear_items_n`, called.
pub(super) unsafe fn ifb76c0ca8293a693(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `pl_init`, called.
pub(super) unsafe fn ifba4bf7b49acecd5(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v2: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v52: u32;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v87: R<2>;
	let mut v91: bool;
	let mut v93: u32;
	v2 = k;
	v23 = add_r(a1, splat(0u32 as u32));
	{ let i = words2(v23); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(8u32 as u32));
	{ let i = words2(v27); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(408u32 as u32));
	{ let i = words2(v31); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v35 = add_r(a1, splat(16u32 as u32));
	{ let i = words2(v35); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v39 = add_r(a1, splat(20u32 as u32));
	{ let i = words2(v39); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(a1, splat(416u32 as u32));
	{ let i = words2(v43); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v47 = add_r(a1, splat(420u32 as u32));
	{ let i = words2(v47); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v52 = 0u32;
	'l1: loop {
		v54 = add_r(add_r(a1, splat(24u32 as u32)), splat(v52 as u32));
		v56 = add64(splat64(a0 as u64), cat_w(v54, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v54); stj_u8(v2, splat(((v52 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v60 = add_r(add_r(a1, splat(88u32 as u32)), splat(v52 as u32));
		{ let i = words2(v60); stj_u8(v2, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v64 = add_r(a1, splat(152u32 as u32));
		v65 = 4u32.wrapping_mul(v52);
		v66 = add_r(v64, splat(v65 as u32));
		{ let i = words2(v66); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = add_r(add_r(a1, splat(424u32 as u32)), splat(v65 as u32));
		{ let i = words2(v71); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v76 = add_r(add_r(a1, splat(680u32 as u32)), splat(v65 as u32));
		{ let i = words2(v76); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v80 = add_r(a1, splat(936u32 as u32));
		v81 = 8u32.wrapping_mul(v52);
		v82 = add_r(v80, splat(v81 as u32));
		{ let i = words2(v82); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v87 = add_r(add_r(a1, splat(1448u32 as u32)), splat(v65 as u32));
		{ let i = words2(v87); stj_u32(v2, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v91 = any(&v2);
		if v91 {
			v93 = v52.wrapping_add(1u32);
			if v91 {
				if ((v93 < 64u32)) {
					v52 = v93;
					continue 'l1;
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

/// `layer_end`, called.
pub(super) unsafe fn ifbd28d874d0349d0(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v6) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = ic8d575705eb9a92a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v10 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = i9754e98644a409e8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `wave_source_write_items`'s chunk of every lane.
pub(super) unsafe fn ifc073cba28023813(cx: Cx) {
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
	i1c88d456f5ccd9f4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_runs_shape_of`, called.
pub(super) unsafe fn ifc2f35ed6fb87714(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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
}

/// `consolidate_xpasses_inner`, called.
pub(super) unsafe fn ifc3b513cbbc2f3ca(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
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
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(101376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v112 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v66, v69, true);
				v114 = fla((cx.fp as u64).wrapping_add(104448), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(104448), &v99, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v99, 216);
				v117 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v119);
				v121 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v122 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v123 = fla((cx.fp as u64).wrapping_add(35840), 64);
				if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v120, v122);
				v125 = fla((cx.fp as u64).wrapping_add(87552), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(87552), &v99, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v99, 64);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v128);
				v130 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v132 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, v52, v132);
				v134 = fla((cx.fp as u64).wrapping_add(84480), 64);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v136 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v138 = lda_u32(add64(v136, splat64(4u64 as u64)), v99);
				v139 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i00c8dd84ede31406(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v99, splat64(v133 as u64), v111, v138);
				v141 = fla((cx.fp as u64).wrapping_add(110592), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(110592), &v99, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v99, 104);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v146 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v148 = lda_u32(add64(v146, splat64(0u64 as u64)), v99);
				v150 = lda_u32(add64(v144, splat64(24u64 as u64)), v99);
				v152 = clt_r(v150, v148);
				v153 = bic_r(v99, v152);
				v154 = bsl_r(v153, splat(0u32 as u32), v148);
				v156 = clt_r(v80, v154);
				v157 = and_r(v99, v156);
				v158 = bic_r(v99, v156);
				v159 = any(&v157);
				if v159 {
					cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v157, 64);
					v163 = fla((cx.fp as u64).wrapping_add(86528), 16);
					v164 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u64(v157, v164, |j| (((cx.fp as u64).wrapping_add(86528)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v166 = fla((cx.fp as u64).wrapping_add(86536), 16);
					v167 = fla((cx.fp as u64).wrapping_add(84504), 64);
					v168 = ld_u32(((cx.fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v157, v168, |j| (((cx.fp as u64).wrapping_add(86536)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v170 = fla((cx.fp as u64).wrapping_add(86540), 16);
					v171 = fla((cx.fp as u64).wrapping_add(84524), 64);
					v172 = ld_u32(((cx.fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v157, v172, |j| (((cx.fp as u64).wrapping_add(86540)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v174 = fla((cx.fp as u64).wrapping_add(87040), 16);
					cpyb((cx.fp as u64).wrapping_add(87040), (cx.fp as u64).wrapping_add(86528), &v157, 16);
					v176 = fla((cx.fp as u64).wrapping_add(45056), 16);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(87040), &v157, 16);
					v178 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
					v179 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
					v180 = fla((cx.fp as u64).wrapping_add(33808), 64);
					v181 = ld_u32(((cx.fp as u64).wrapping_add(33808)) as *const u8, iota(0), 64);
					v182 = fla((cx.fp as u64).wrapping_add(33812), 64);
					v183 = ld_u32(((cx.fp as u64).wrapping_add(33812)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v157, 64);
					v185 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v187 = lda_u32(add64(v185, splat64(0u64 as u64)), v157);
					v188 = (((cx.fp as u64).wrapping_add(33808).wrapping_add(first(&v157) as u64 * 64)) as *const u32).read_unaligned();
					i31e8a26b8375d45f(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v157, v176, v178, 24u32, v179, v188, v183, v187, v80);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v192 = any(&v158);
			if v192 {
				v194 = fla((cx.fp as u64).wrapping_add(54784), 480);
				ib5f0a2436a199448(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v111, splat64(v129 as u64));
				v196 = fla((cx.fp as u64).wrapping_add(121856), 480);
				cpyb((cx.fp as u64).wrapping_add(54784), (cx.fp as u64).wrapping_add(121856), &v158, 480);
				v198 = fla((cx.fp as u64).wrapping_add(45568), 288);
				ib8b5440f4f0ec24d(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v130, v194, splat64(v129 as u64));
				v200 = fla((cx.fp as u64).wrapping_add(112640), 288);
				cpyb((cx.fp as u64).wrapping_add(45568), (cx.fp as u64).wrapping_add(112640), &v158, 288);
				v202 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v203 = ld_u64(((cx.fp as u64).wrapping_add(38144)) as *const u8, iota(0), 104);
				v204 = fla((cx.fp as u64).wrapping_add(38168), 104);
				v205 = ld_u32(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 104);
				v206 = fla((cx.fp as u64).wrapping_add(38172), 104);
				v207 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 104);
				v208 = fla((cx.fp as u64).wrapping_add(70144), 216);
				i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v111);
				v210 = fla((cx.fp as u64).wrapping_add(100352), 216);
				cpyb((cx.fp as u64).wrapping_add(70144), (cx.fp as u64).wrapping_add(100352), &v158, 216);
				v212 = ld_u32(((cx.fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
				v213 = fla((cx.fp as u64).wrapping_add(77056), 216);
				i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v111);
				cpyb((cx.fp as u64).wrapping_add(77056), (cx.fp as u64).wrapping_add(100352), &v158, 216);
				v217 = ld_u32(((cx.fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v218 = add_r(v212, v217);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v158, 64);
				v220 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v222 = lda_u32(add64(v220, splat64(4u64 as u64)), v158);
				v223 = mul_r(v218, v222);
				i81aeffa1d494ab95(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v158, v198, v202, 32u32, v203, v205, v207, v223, sub_r(v80, v154));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_parent`, called.
pub(super) unsafe fn ifc3c0164e23943e7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	v3 = k;
	v8 = i72b9c811732ede0a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
	(v10, v11) = (v3, v8);
	'l1: loop {
		'b6: {
			v12 = any(&v10);
			if v12 {
				v19 = ne64(and_r(v11, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v25 = i72b9c811732ede0a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v20, a0, a1, a2, (lo::<2, 4>(v11)));
					v26 = bsl_w(v20, v25, v11);
					(v10, v11) = (v20, v26);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return (lo::<2, 4>(v11));
	}
}

/// `clif_tape_first_child`, called.
pub(super) unsafe fn ifc725ecf8792c46c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i5a4b4e61f2dbdab5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i724460c83885c71f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `ch_arity`, called.
pub(super) unsafe fn ifc7d6995d0e40316(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v25: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v25 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v18 = (cx.fp as u64).wrapping_add(19968);
			i321f90f0b5fc4a94(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v13, 0u32, a1, 1u32, a2);
			v20 = (cx.fp as u64).wrapping_add(63488);
			core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(8192), iota(0), 368), [(v18 as u64); 8], &v0, 368);
			v23 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v17);
			(v27, v28, v29) = (v0, v23, splat(0u32 as u32));
			'l4: loop {
				v30 = any(&v27);
				if v30 {
					v33 = cne_r(v28, splat(4294967295u32 as u32));
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, a0, v13, v28);
							v39 = fla((cx.fp as u64).wrapping_add(39168), 80);
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, a0, v38);
							v41 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v34, 80);
							v43 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, v39, v28, splat(2u32 as u32));
							v44 = eq64(v43, splat64(a3 as u64));
							v45 = v44;
							v46 = and_r(v34, v45);
							v47 = any(&v46);
							if v47 {
								v50 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, a0, v13, v28);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, a0, v50);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v46, 80);
								v53 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, v39, v28, splat(3u32 as u32));
								v55 = bsl_r(v46, eq64(v53, splat64(a4 as u64)), v44);
								v58 = v55;
								break 'b11;
							} else {
								v58 = v44;
								break 'b11;
							}
						}
						v59 = v58;
						v60 = and_r(v34, v59);
						v62 = bsl_r(v60, add_r(v29, splat(1u32 as u32)), v29);
						if v35 {
							v64 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v34, v17);
							v65 = bsl_r(v34, v64, v28);
							(v27, v28, v29) = (v34, v65, v62);
							continue 'l4;
						} else {
							v25 = v62;
							break 'b3;
						}
					} else {
						v25 = v29;
						break 'b3;
					}
				} else {
					v25 = v29;
					break 'b3;
				}
			}
		}
	}
	return v25;
}

/// `merge_sketch_items_inner`, called.
pub(super) unsafe fn ifc7e99dfe05b36ac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: R<2>;
	let mut v145: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i60b65d604c593119(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_enckeys_items_inner`, called.
pub(super) unsafe fn ifc7eb71f33fe7f80(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: R<2>;
	let mut v145: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i97b78d00b59f7355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

