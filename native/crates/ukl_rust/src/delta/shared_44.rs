//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_ixplace`, called.
pub(super) unsafe fn ic0195e4da97770ea(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v7: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v138: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v179: R<2>;
	let mut v180: u32;
	let mut v182: R<4>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v210: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<2>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v162: R<2>;
	v7 = k;
	v28 = fla((cx.fp as u64).wrapping_add(3584), 472);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 472), l64(a2), &v7, 472);
	v30 = fla((cx.fp as u64).wrapping_add(3804), 472);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
	v32 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v31); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v33 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
	v34 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v33); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v35 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 472);
	v37 = cge_r(v32, v35);
	v38 = and_r(v7, v37);
	v39 = bic_r(v7, v38);
	v40 = any(&v39);
	if v40 {
		'b7: {
			v42 = i36c15e6b983f7891(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v39, a0, v28, v32);
			v43 = lda_u64(a1, v39);
			v48 = lda_u32(add64(v43, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v39);
			v49 = fla((cx.fp as u64).wrapping_add(3588), 472);
			v50 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 472);
			v52 = cge_r(v32, v50);
			v53 = and_r(v39, v52);
			v54 = any(&v53);
			if v54 {
				'b8: {
					v57 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
					v58 = bsl_r(v53, { let w0 = words2(v48); let w1 = words2(v57); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					v59 = add_r(v42, splat(40u32 as u32));
					v62 = cat_w(and_r(v59, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v65 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v53, v59), 1);
					v69 = lo::<2, 4>(add64(v62, mul64(sx64(v65), splat64((4i64 as i64) as u64))));
					v71 = add_r(v69, mul_r(splat(4u32 as u32), v34));
					v73 = add64(splat64(a0 as u64), cat_w(v71, R([vdupq_n_u32(0); 2])));
					v74 = fla((cx.fp as u64).wrapping_add(3808), 472);
					v75 = ld_u32(((cx.fp as u64).wrapping_add(3808)) as *const u8, iota(0), 472);
					{ let i = words2(v71); stj_u32(v53, add_r(v75, v58), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v78 = add_r(v42, splat(72u32 as u32));
					v79 = add_r(v78, splat(4u32 as u32));
					v82 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v53, v79), 1);
					v84 = cne_r(v82, splat(0u32 as u32));
					v85 = and_r(v53, v84);
					v86 = any(&v85);
					if v86 {
						v95 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v98 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v85, v78), 1);
						v104 = add64(splat64(a0 as u64), cat_w((lo::<2, 4>(add64(v95, mul64(sx64(v98), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
						v106 = add64(v104, cat_w(v34, R([vdupq_n_u32(0); 2])));
						v107 = add64(v28, splat64(232u64 as u64));
						v108 = add64(v28, splat64(56u64 as u64));
						v109 = cat_w(v32, R([vdupq_n_u32(0); 2]));
						v111 = add64(v108, mul64(v109, splat64(32u64 as u64)));
						v112 = add64(v28, splat64(16u64 as u64));
						v115 = lda_u32(add64(v112, mul64(v109, splat64(4u64 as u64))), v85);
						v116 = i6fc0ffee85fc7e12(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v85, v107, v58, v111, v115);
						sta_u8(v106, v85, and_r(v116, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v121 = add_r(v42, splat(56u32 as u32));
					v122 = add_r(v121, splat(4u32 as u32));
					v125 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v53, v122), 1);
					v126 = cne_r(v125, splat(0u32 as u32));
					v127 = v126;
					v128 = and_r(v53, v127);
					v132 = and_r(v126, ceq_r(and_r(v34, splat(63)), splat(0u32 as u32)));
					v133 = and_r(v53, v132);
					v134 = any(&v133);
					if v134 {
						v138 = cat_w(and_r(v121, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v141 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v133, v121), 1);
						v145 = lo::<2, 4>(add64(v138, mul64(sx64(v141), splat64((8i64 as i64) as u64))));
						v148 = add_r(v145, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-6))))));
						v150 = add64(splat64(a0 as u64), cat_w(v148, R([vdupq_n_u32(0); 2])));
						v151 = add64(v28, splat64(232u64 as u64));
						v152 = add64(v28, splat64(56u64 as u64));
						v157 = lda_u32(add64(add64(v152, mul64(cat_w(v32, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), splat64(0u64 as u64)), v133);
						v158 = id86310ee1ec8f533(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v133, v151, v58, v157);
						{ let i = words2(v148); stj_u64(v133, v158, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v162 = orr_r(v38, v53);
				v89 = v162;
				break 'b7;
			} else {
				v89 = v38;
				break 'b7;
			}
		}
		v90 = bic_r(v39, v89);
		v91 = any(&v90);
		if v91 {
			v164 = fla((cx.fp as u64).wrapping_add(21248), 472);
			cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(3584), &v90, 472);
			v166 = i36c15e6b983f7891(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, a0, v164, v32);
			v167 = add_r(v166, splat(4u32 as u32));
			v170 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v167), 1);
			v172 = cne_r(v170, splat(0u32 as u32));
			v173 = and_r(v90, v172);
			v174 = orr_r(v89, v173);
			v175 = bic_r(v90, v174);
			v176 = any(&v175);
			if v176 {
				v179 = add_r(v42, splat(40u32 as u32));
				v180 = (!3u32);
				v182 = cat_w(and_r(v179, splat(v180 as u32)), R([vdupq_n_u32(0); 2]));
				v185 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v175, v179), 1);
				v189 = lo::<2, 4>(add64(v182, mul64(sx64(v185), splat64((4i64 as i64) as u64))));
				v190 = mul_r(splat(4u32 as u32), v34);
				v191 = add_r(v189, v190);
				v193 = add64(splat64(a0 as u64), cat_w(v191, R([vdupq_n_u32(0); 2])));
				v194 = fla((cx.fp as u64).wrapping_add(3808), 472);
				v195 = ld_u32(((cx.fp as u64).wrapping_add(3808)) as *const u8, iota(0), 472);
				v196 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
				{ let i = words2(v191); stj_u32(v175, add_r(v195, bsl_r(v175, { let w0 = words2(v48); let w1 = words2(v196); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v200 = add_r(v42, splat(48u32 as u32));
				v202 = cat_w(and_r(v200, splat(v180 as u32)), R([vdupq_n_u32(0); 2]));
				v205 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v175, v200), 1);
				v210 = add_r((lo::<2, 4>(add64(v202, mul64(sx64(v205), splat64((4i64 as i64) as u64))))), v190);
				v212 = add64(splat64(a0 as u64), cat_w(v210, R([vdupq_n_u32(0); 2])));
				v213 = lda_u64(a1, v175);
				v215 = lda_u32(add64(a1, splat64(20u64 as u64)), v175);
				v220 = lda_u64(add64(v213, cat_w(add_r(v215, mul_r(splat(8u32 as u32), v48)), R([vdupq_n_u32(0); 2]))), v175);
				v222 = lo::<2, 4>(shr64(v220, (32u64 as u32) % 64));
				{ let i = words2(v210); stj_u32(v175, and_r(v222, splat(((!1u32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `atom_hash`, called.
pub(super) unsafe fn ic01f45b52f91be8c(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v93: R<4>;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v82: u32;
	let mut v84: R<2>;
	v2 = k;
	v7 = 0u32;
	v13 = fla((cx.fp as u64).wrapping_add(1280), 4);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v15, |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v7 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((cx.fp as u64).wrapping_add(1536), 4);
				v32 = iaca829e68026185d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, v13, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, 0u32, v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(splat(v45 as u32), v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1536)) as *const u32).add(4 * r))));
									v58 = 8u32.wrapping_mul(v45);
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((v58 as u32) % 32) as i32))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 2]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 2]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v82 = v45.wrapping_add(1u32);
									v84 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v82, v84, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v87 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v88 = bsl_w(v28, v87, v22);
				v91 = v88;
				break 'b12;
			} else {
				v91 = v22;
				break 'b12;
			}
		}
		v93 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v91, cat_w(v20, R([vdupq_n_u32(0); 2])));
		return v93;
	}
}

/// `consolidate_passes_items_inner`, called.
pub(super) unsafe fn ic05ccfb31355d983(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i43dc4832938a4b7d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `cache_commit_commit`'s chunk of every lane.
pub(super) unsafe fn ic08742368021e1ef(cx: Cx) {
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
	i7bb8242e309218a5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_run_get`, called.
pub(super) unsafe fn ic0910982f4c71f32(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v11: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v9 = lda_u64(a1, v0);
	v11 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
	v16 = lda_u32(add64(v9, mul64(cat_w(add_r(v11, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v0);
	v17 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `consolidate_stats_inner`, called.
pub(super) unsafe fn ic0951de24ee92988(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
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
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: u32;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v118: R<2>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(71680);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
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
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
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
			v121 = (cx.fp as u64).wrapping_add(20992);
			v122 = (cx.fp as u64).wrapping_add(27648);
			i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v52, v66, v69, true);
			v124 = (cx.fp as u64).wrapping_add(74240);
			core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
			core::ptr::copy((v122 as u64) as *const u8, (v121 as u64) as *mut u8, 208);
			v128 = (((v122.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v129 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v52, v131);
			v133 = fla((cx.fp as u64).wrapping_add(36352), 64);
			i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v132, splat(v128 as u32));
			v135 = fla((cx.fp as u64).wrapping_add(57856), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(57856), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(38656), 104);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(54784), 64);
			cpyb((cx.fp as u64).wrapping_add(54784), (cx.fp as u64).wrapping_add(34304), &v6, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(54784)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v6);
			v149 = fla((cx.fp as u64).wrapping_add(41984), 104);
			i52731383dc0380b3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v143, v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(80384), 104);
			cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(80384), &v6, 104);
			cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v6, 104);
			v154 = fla((cx.fp as u64).wrapping_add(45312), 280);
			i0fbfa78edb101724(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v121, v139);
			v156 = fla((cx.fp as u64).wrapping_add(78848), 280);
			cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(78848), &v6, 280);
			i1066ad9d5d9acaa3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v139, v140, v154, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `wv_counts`, called.
pub(super) unsafe fn ic0d0161d35766937(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v46: u32;
	let mut v20: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v44: u32;
	'b3: {
		v1 = k;
		v15 = idb57b232f44e2a49(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		if ((v15 == 4294967295u32)) {
			v46 = 4294967295u32;
			break 'b3;
		} else {
			v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v27, a4);
			v32 = (((a0.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((!((((v32 & 16777216u32)) != 0u32)))) {
				v46 = 4294967295u32;
				break 'b3;
			} else {
				v44 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v15).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v46 = v44;
				break 'b3;
			}
		}
	}
	return v46;
}

/// `wv_outputs`, called.
pub(super) unsafe fn ic10826a74479d696(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32, a11: u64, a12: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v154: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v155: R<2>;
	let mut v206: bool;
	let mut v172: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v208: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v255: R<2>;
	'b5: {
		v4 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v42 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, a9), 1);
		v43 = ceq_r(v42, splat(6u32 as u32));
		v46 = orr_r(v43, ceq_r(v42, splat(8u32 as u32)));
		v47 = and_r(v4, v46);
		v48 = any(&v47);
		if v48 {
			if ((a11 != 0u64)) {
				id6d0d96eb126be49(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v47, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v53, v54) = (v47, 1u32);
				break 'b5;
			} else {
				(v53, v54) = (v47, 1u32);
				break 'b5;
			}
		} else {
			(v53, v54) = (v18, v19);
			break 'b5;
		}
	}
	'b10: {
		v55 = bic_r(v4, v53);
		v56 = any(&v55);
		if v56 {
			'b11: {
				v61 = a7.wrapping_add(324u64);
				v62 = (((v61 as u64)) as *const u32).read_unaligned();
				v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v62 as u32), a8), splat(0u32 as u32))));
				v69 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v55, v66), 1);
				v70 = if044ac8f2b96b7b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v55, a1, v69);
				v72 = cne_r(v70, splat(0u32 as u32));
				v73 = and_r(v55, v72);
				v74 = any(&v73);
				if v74 {
					v79 = fla((cx.fp as u64).wrapping_add(39936), 256);
					cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 256), [(a0 as u64); 8], &v73, 176);
					v81 = add64(v79, splat64(208u64 as u64));
					cpy(at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), [(a6 as u64); 8], &v73, 48);
					v83 = fla((cx.fp as u64).wrapping_add(48128), 256);
					v84 = add64(v83, splat64(0u64 as u64));
					cpy(at((cx.fp as u64).wrapping_add(48128).wrapping_add(0u64), iota(0), 256), at((cx.fp as u64).wrapping_add(39936).wrapping_add(0u64), iota(0), 256), &v73, 176);
					cpy(at((cx.fp as u64).wrapping_add(48128).wrapping_add(208u64), iota(0), 256), at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), &v73, 48);
					{ let i = words2(iota(0)); stj_u64(v73, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(48128).wrapping_add(176u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u64(v73, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(48128).wrapping_add(184u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u64(v73, splat64(a7 as u64), |j| (((cx.fp as u64).wrapping_add(48128).wrapping_add(192u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v73, a8, |j| (((cx.fp as u64).wrapping_add(48128).wrapping_add(200u64)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v97 = fla((cx.fp as u64).wrapping_add(9984), 256);
					cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(48128), &v73, 256);
					v99 = i26efd145be73d28b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v73, v97, splat64(a5 as u64), a9, splat64(a11 as u64), splat(a12 as u32));
					v100 = bsl_r(v73, v99, splat(v54 as u32));
					v101 = orr_r(v53, v73);
					(v104, v105) = (v101, v100);
					break 'b11;
				} else {
					(v104, v105) = (v53, splat(v54 as u32));
					break 'b11;
				}
			}
			v106 = bic_r(v55, v104);
			v107 = any(&v106);
			if v107 {
				'b16: {
					v109 = (((v61 as u64)) as *const u32).read_unaligned();
					v113 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v109 as u32), a8), splat(1u32 as u32))));
					v116 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v106, v113), 1);
					v117 = fla((cx.fp as u64).wrapping_add(18432), 168);
					v118 = fla((cx.fp as u64).wrapping_add(23808), 168);
					i459eabcde7a20d86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v106, a0, a2, v116, a3);
					v120 = fla((cx.fp as u64).wrapping_add(43520), 168);
					cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v106, 168);
					cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(23808), &v106, 168);
					v126 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v116), splat(0u32 as u32))));
					v129 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v106, v126), 1);
					v130 = v129;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v107 {
								'b30: {
									if ((a10 == 3u32)) {
										v189 = i6f00402662c89b3d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v106, a1, v117, v130, a7, a8, a9);
										v190 = lo::<2, 4>(v189);
										v192 = lo::<2, 4>(shr64(v189, (32u64 as u32) % 64));
										v193 = ibd78dc02279ee410(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v106, v117, v192, v190);
										(v202, v203, v204, v205) = (v106, v193, splat(if false { u32::MAX } else { 0 }), v18);
										'l29: loop {
											'b42: {
												v206 = any(&v202);
												if v206 {
													v211 = cne_r(v203, splat(4294967295u32 as u32));
													v212 = and_r(v202, v211);
													v213 = any(&v212);
													if v213 {
														v216 = i47f9f6e8378d54cd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v212, a1, v117, v130, a7, a8, a9, v203);
														v217 = v216;
														v218 = and_r(v212, v217);
														v219 = bsl_r(v218, splat(if true { u32::MAX } else { 0 }), v204);
														v220 = orr_r(v205, v218);
														v221 = bic_r(v212, v220);
														v222 = bic_r(v221, v104);
														v223 = any(&v222);
														if v223 {
															v226 = i8ea4b1420ea5dcb0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v117, v192, v190, v203);
															(v202, v203, v204, v205) = (v222, v226, v219, v220);
															continue 'l29;
														} else {
															v208 = v219;
															break 'b42;
														}
													} else {
														v208 = v204;
														break 'b42;
													}
												} else {
													v208 = v204;
													break 'b42;
												}
											}
											if v107 {
												v229 = and_r(v208, splat(1));
												v230 = add_r(a9, splat(12u32 as u32));
												v233 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v106, v230), 1);
												v239 = cne_r(v229, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v233.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v240 = bic_r(v106, v239);
												v241 = bsl_r(v240, splat(0u32 as u32), splat(1u32 as u32));
												v200 = v241;
												break 'b30;
											} else {
												v200 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v195 = idad20db768dd9252(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v106, a1, v117, v130, a7, a8, a9);
										v196 = v195;
										v197 = bic_r(v106, v196);
										v198 = bsl_r(v197, splat(0u32 as u32), splat(1u32 as u32));
										v200 = v198;
										break 'b30;
									}
								}
								if v107 {
									'b52: {
										v244 = ceq_r(v200, splat(1u32 as u32));
										v247 = and_r(v244, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v248 = and_r(v106, v247);
										v249 = any(&v248);
										if v249 {
											id6d0d96eb126be49(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v248, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v255 = bsl_r(v106, v200, v105);
									v77 = v255;
									break 'b10;
								} else {
									v77 = v105;
									break 'b10;
								}
							} else {
								v77 = v105;
								break 'b10;
							}
						}
					}
				}
				v134 = add_r(a9, splat(24u32 as u32));
				v137 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v106, v134), 1);
				v138 = i6f00402662c89b3d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v106, a1, v117, v130, a7, a8, a9);
				v139 = lo::<2, 4>(v138);
				v141 = lo::<2, 4>(shr64(v138, (32u64 as u32) % 64));
				v142 = ibd78dc02279ee410(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v106, v117, v141, v139);
				(v149, v150, v151) = (v106, v142, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v152 = any(&v149);
						if v152 {
							v158 = cne_r(v150, splat(4294967295u32 as u32));
							v159 = and_r(v149, v158);
							v160 = any(&v159);
							if v160 {
								'b39: {
									v163 = i47f9f6e8378d54cd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v159, a1, v117, v130, a7, a8, a9, v150);
									v164 = v163;
									v165 = and_r(v159, v164);
									v166 = any(&v165);
									if v166 {
										'b45: {
											if ((a11 != 0u64)) {
												i6e527249f8034f58(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v165, a7, a8, a11, add_r(splat(a12 as u32), v151), splat((1i64 as i32) as u32), v137, v150);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v181 = bsl_r(v165, add_r(v151, splat(1u32 as u32)), v151);
										v172 = v181;
										break 'b39;
									} else {
										v172 = v151;
										break 'b39;
									}
								}
								v173 = bic_r(v159, v104);
								v174 = any(&v173);
								if v174 {
									v183 = i8ea4b1420ea5dcb0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v173, v117, v141, v139, v150);
									(v149, v150, v151) = (v173, v183, v172);
									continue 'l19;
								} else {
									v154 = v172;
									break 'b28;
								}
							} else {
								v154 = v151;
								break 'b28;
							}
						} else {
							v154 = v151;
							break 'b28;
						}
					}
					v155 = bsl_r(v106, v154, v105);
					v77 = v155;
					break 'b10;
				}
			} else {
				v77 = v105;
				break 'b10;
			}
		} else {
			v77 = splat(v54 as u32);
			break 'b10;
		}
	}
	return v77;
}

/// `wave_head_count_inner`, called.
pub(super) unsafe fn ic15b73c99422d4e8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v143: R<2>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<4>;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: R<4>;
	let mut v170: u64;
	let mut v173: u64;
	let mut v174: u32;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v190: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v209: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v218: R<2>;
	let mut v219: u64;
	v11 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v11, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v11, v108);
		v110 = bic_r(v11, v109);
		v111 = any(&v110);
		if v111 {
			'b13: {
				v123 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v123);
				v126 = (((v77.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v126);
				v129 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v129);
				v132 = (((v77.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v132);
				v135 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = (((v80 as u64)) as *const u32).read_unaligned();
				v137 = i67eda304513c985d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v130, v133, v124, v91, v136, v135);
				v138 = v124.wrapping_add(324u64);
				v139 = (((v138 as u64)) as *const u32).read_unaligned();
				v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v139 as u32), v91), splat(3u32 as u32))));
				v145 = add64(splat64(v124 as u64), cat_w(v143, R([vdupq_n_u32(0); 2])));
				v146 = cne_r(v137, splat(4294967295u32 as u32));
				v148 = and_r(v146, cne_r(v137, splat(4294967294u32 as u32)));
				v150 = and_r(v148, cne_r(v137, splat(4294967293u32 as u32)));
				v153 = and_r(v150, cne_r(v137, splat(4294967292u32 as u32)));
				v154 = bic_r(v110, v153);
				{ let i = words2(v143); stj_u32(v110, bsl_r(v154, splat(0u32 as u32), splat(1610612737u32 as u32)), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v158 = ceq_r(v137, splat(4294967294u32 as u32));
				v159 = and_r(v110, v158);
				v160 = bic_r(v110, v158);
				v161 = any(&v159);
				if v161 {
					v164 = fla((cx.fp as u64).wrapping_add(21504), 48);
					v166 = (((v77.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v63, v166);
					v168 = fla((cx.fp as u64).wrapping_add(23040), 48);
					if43f96b001c56725(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v77, v127, v167, 5u32, v135, 2u32);
					v170 = (cx.fp as u64).wrapping_add(28672);
					cpy(at((cx.fp as u64).wrapping_add(23040), iota(0), 48), [(v170 as u64); 8], &v159, 48);
					cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(23040), &v159, 48);
					v173 = v127.wrapping_add(448u64);
					v174 = (((v138 as u64)) as *const u32).read_unaligned();
					v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v174 as u32), v91), splat(1u32 as u32))));
					v181 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v159, v178), 1);
					v184 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v181), splat(2u32 as u32)));
					v186 = add64(splat64(v173 as u64), cat_w(v184, R([vdupq_n_u32(0); 2])));
					v187 = iaab0073ae1ebfcbd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v63, v130, v133, v164, v124, v91);
					{ let a = at(0u64.wrapping_add((v173 as u64)), v184, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v187)))); let ys = [0; 8]; let b = bits(&v159); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v193 = any(&v160);
			if v193 {
				'b18: {
					v196 = ceq_r(v137, splat(4294967293u32 as u32));
					v197 = and_r(v160, v196);
					v198 = bic_r(v160, v196);
					v199 = any(&v197);
					if v199 {
						{ let a = [(v127.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); let b = bits(&v197); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v204 = v88.wrapping_add(360u64);
						(((v204 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v209 = any(&v198);
				if v209 {
					v212 = ceq_r(v137, splat(4294967292u32 as u32));
					v213 = and_r(v198, v212);
					v214 = any(&v213);
					if v214 {
						{ let a = [(v127.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); let b = bits(&v213); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v219 = v88.wrapping_add(360u64);
						(((v219 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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

/// `sk_add_shared`, called.
pub(super) unsafe fn ic1ed2c8909fecdb8(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v11: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v41: R<2>;
	let mut v43: u64;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v118: R<4>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<4>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<4>;
	let mut v98: i64;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	v11 = k;
	v27 = a1;
	v28 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<2, 4>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			i83d8625f42f4fe25(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<2, 4>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words2(v55); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<2, 4>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 2]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

/// `wave_retract_scan_inner`, called.
pub(super) unsafe fn ic1f31d7ff0e158c6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v148: u32;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v160: u32;
	let mut v154: bool;
	let mut v156: R<2>;
	let mut v166: u32;
	let mut v168: u32;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v243: R<4>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v255: R<2>;
	let mut v357: u64;
	let mut v358: u64;
	let mut v173: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v185: u32;
	let mut v186: bool;
	let mut v249: R<2>;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v252: u32;
	let mut v289: u32;
	let mut v290: u64;
	let mut v291: u32;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v302: R<4>;
	let mut v204: u32;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v303: bool;
	let mut v210: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v305: R<2>;
	let mut v306: u32;
	let mut v307: R<2>;
	let mut v308: R<4>;
	let mut v349: u32;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v214: R<2>;
	let mut v277: u32;
	let mut v309: u32;
	let mut v227: u32;
	let mut v317: R<2>;
	let mut v318: R<4>;
	let mut v323: bool;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v338: R<4>;
	let mut v341: u32;
	v10 = k;
	v40 = 0u32;
	v42 = R([vdupq_n_u32(0); 2]);
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v10, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v10, v110);
		v112 = bic_r(v10, v111);
		v113 = any(&v112);
		if v113 {
			v125 = cne_r(v93, splat(0u32 as u32));
			v126 = and_r(v112, v125);
			v127 = orr_r(v111, v126);
			v128 = bic_r(v112, v127);
			v129 = any(&v128);
			if v129 {
				'b17: {
					v133 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v128, v65, v133);
					v136 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v128, v65, v136);
					v139 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v141 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v143 = (((v137.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					if ((v141 == 4u32)) {
						'b18: {
							v148 = (((v137.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							if ((v148 == 0u32)) {
								break 'b18;
							} else {
								v160 = (((v137.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								if ((v160 != 0u32)) {
									break 'b18;
								} else {
									if v129 {
										v166 = (((v137.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v168 = (((v137.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
										if v129 {
											if ((0u32 < v143)) {
												(v171, v172) = (0u32, splat(v40 as u32));
												'l37: loop {
													'b67: {
														'b48: {
															v173 = 8u32.wrapping_mul(v171);
															v178 = v137.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v173.wrapping_add(5u32))) as u64)));
															v179 = (((v178 as u64)) as *const u32).read_unaligned();
															v185 = (((v137.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v173.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v186 = (v185 != 0u32);
															if ((v166 == 1u32)) {
																if ((v179 == 1u32)) {
																	v204 = (((v137.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v173.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v204 == v168)) {
																		'b73: {
																			if v186 {
																				v212 = bsl_r(v128, splat(2u32 as u32), v172);
																				v216 = v212;
																				break 'b73;
																			} else {
																				v214 = bsl_r(v128, splat(5u32 as u32), v172);
																				v216 = v214;
																				break 'b73;
																			}
																		}
																		(((v178 as u64)) as *mut u32).write_unaligned((words2(v216)[last(&v128)] as u32));
																		v210 = v216;
																		break 'b67;
																	} else {
																		break 'b48;
																	}
																} else {
																	break 'b48;
																}
															} else {
																break 'b48;
															}
														}
														if ((v166 == 2u32)) {
															if ((v179 == 3u32)) {
																if v186 {
																	(((v178 as u64)) as *mut u32).write_unaligned(6u32);
																	v210 = v172;
																	break 'b67;
																} else {
																	v210 = v172;
																	break 'b67;
																}
															} else {
																v210 = v172;
																break 'b67;
															}
														} else {
															v210 = v172;
															break 'b67;
														}
													}
													if v129 {
														v227 = v171.wrapping_add(1u32);
														if v129 {
															if ((v227 < v143)) {
																(v171, v172) = (v227, v210);
																continue 'l37;
															} else {
																(v152, v153) = (v128, v127);
																break 'b17;
															}
														} else {
															(v152, v153) = (v128, v127);
															break 'b17;
														}
													} else {
														(v152, v153) = (v128, v127);
														break 'b17;
													}
												}
											} else {
												(v152, v153) = (v128, v127);
												break 'b17;
											}
										} else {
											(v152, v153) = (v128, v127);
											break 'b17;
										}
									} else {
										(v152, v153) = (v128, v127);
										break 'b17;
									}
								}
							}
						}
						v156 = orr_r(v127, v128);
						(v152, v153) = (v42, v156);
						break 'b17;
					} else {
						(v152, v153) = (v128, v127);
						break 'b17;
					}
				}
				v154 = any(&v152);
				if v154 {
					'b30: {
						if v154 {
							(v237, v238, v239, v240) = (v152, 0u32, splat(v40 as u32), splat64(0u64 as u64));
							'l29: loop {
								'b40: {
									v241 = any(&v237);
									if v241 {
										if ((0u32 < v143)) {
											(v249, v250, v251) = (v237, 0u32, splat(0u32 as u32));
											'l43: loop {
												'b58: {
													v252 = i4b59ac80f757b2ab(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v249, v134, v137, v250, v139, v141);
													if ((v252 == v238)) {
														v270 = bsl_r(v249, add_r(v251, splat(1u32 as u32)), v251);
														v273 = v270;
														break 'b58;
													} else {
														v273 = v251;
														break 'b58;
													}
												}
												v274 = bic_r(v249, v153);
												v275 = any(&v274);
												if v275 {
													v277 = v250.wrapping_add(1u32);
													if v275 {
														if ((v277 < v143)) {
															(v249, v250, v251) = (v274, v277, v273);
															continue 'l43;
														} else {
															v255 = v273;
															break 'b40;
														}
													} else {
														v255 = v273;
														break 'b40;
													}
												} else {
													v255 = v273;
													break 'b40;
												}
											}
										} else {
											v255 = splat(0u32 as u32);
											break 'b40;
										}
									} else {
										v255 = splat(0u32 as u32);
										break 'b40;
									}
								}
								'b53: {
									v256 = bic_r(v237, v153);
									v258 = ceq_r(v255, splat(0u32 as u32));
									v259 = and_r(v256, v258);
									v260 = bic_r(v256, v259);
									v261 = bic_r(v260, v153);
									v262 = any(&v261);
									if v262 {
										v289 = (((v79.wrapping_add((((2u32.wrapping_add(v238) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										v290 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v261, v65, v289);
										v291 = (words2(v255)[first(&v261) & 7] as u32);
										v292 = ibf68183e601ebeb9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v261, v290, v291);
										v294 = ceq_r(v292, splat(4294967295u32 as u32));
										v295 = and_r(v261, v294);
										v296 = bic_r(v261, v294);
										v298 = bsl_r(v296, v292, bsl_r(v295, splat(268435455u32 as u32), v239));
										if v262 {
											if ((0u32 < v143)) {
												(v305, v306, v307, v308) = (v261, 0u32, v298, v240);
												'l70: loop {
													'b88: {
														v309 = i4b59ac80f757b2ab(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v305, v134, v137, v306, v139, v141);
														if ((v309 != v238)) {
															(v317, v318) = (v307, v308);
															break 'b88;
														} else {
															v323 = any(&v305);
															if v323 {
																(((v137.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v306).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v307)[last(&v305)] as u32));
																v333 = cne_r(v307, splat(268435455u32 as u32));
																v334 = and_r(v305, v333);
																v336 = bsl_r(v334, add_r(v307, splat(1u32 as u32)), v307);
																v338 = bsl_w(v334, add64(v308, splat64(1u64 as u64)), v308);
																(v317, v318) = (v336, v338);
																break 'b88;
															} else {
																(v317, v318) = (v307, v308);
																break 'b88;
															}
														}
													}
													v319 = bic_r(v305, v153);
													v320 = any(&v319);
													if v320 {
														v341 = v306.wrapping_add(1u32);
														if v320 {
															if ((v341 < v143)) {
																(v305, v306, v307, v308) = (v319, v341, v317, v318);
																continue 'l70;
															} else {
																(v301, v302) = (v298, v318);
																break 'b53;
															}
														} else {
															(v301, v302) = (v298, v318);
															break 'b53;
														}
													} else {
														(v301, v302) = (v298, v318);
														break 'b53;
													}
												}
											} else {
												(v301, v302) = (v298, v240);
												break 'b53;
											}
										} else {
											(v301, v302) = (v298, v240);
											break 'b53;
										}
									} else {
										(v301, v302) = (v239, v240);
										break 'b53;
									}
								}
								v303 = any(&v256);
								if v303 {
									v349 = v238.wrapping_add(1u32);
									if v303 {
										if ((v349 < 8u32)) {
											(v237, v238, v239, v240) = (v256, v349, v301, v302);
											continue 'l29;
										} else {
											v243 = v302;
											break 'b30;
										}
									} else {
										v243 = v302;
										break 'b30;
									}
								} else {
									v243 = v302;
									break 'b30;
								}
							}
						} else {
							v243 = splat64(0u64 as u64);
							break 'b30;
						}
					}
					v244 = bic_r(v152, v153);
					v245 = any(&v244);
					if v245 {
						v357 = v137.wrapping_add(344u64);
						v358 = (((v357 as u64)) as *const u64).read_unaligned();
						(((v357 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v358 as u64), v243))[last(&v244)] as u64));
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

/// `merge_enc_items_inner`, called.
pub(super) unsafe fn ic228ced4c4bd355a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ic3b7037129a41090(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_digests`, called.
pub(super) unsafe fn ic23bdb443ee95731(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v83: R<2>;
	let mut v87: R<4>;
	let mut v92: R<4>;
	let mut v93: bool;
	let mut v95: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v103: R<4>;
	let mut v105: R<2>;
	v1 = k;
	v10 = 0u64;
	v20 = lda_u64(a1, v1);
	v22 = lda_u32(add64(v20, splat64(0u64 as u64)), v1);
	(v24, v25, v26) = (0u32, splat64(v10 as u64), splat64(0u64 as u64));
	'l1: loop {
		'b4: {
			v29 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v24) as u32), a4);
			v31 = clt_r(add_r(splat(v24 as u32), a4), splat(64u32 as u32));
			v34 = and_r(v31, clt_r(v29, v22));
			v35 = and_r(v1, v34);
			v36 = any(&v35);
			if v36 {
				v43 = lda_u64(a1, v35);
				v45 = lda_u32(add64(a1, splat64(36u64 as u64)), v35);
				v46 = mul_r(splat(4u32 as u32), v29);
				v50 = lda_u32(add64(v43, cat_w(add_r(v45, v46), R([vdupq_n_u32(0); 2]))), v35);
				v51 = i18633b126624f6e4(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v35, a0, v50);
				v52 = bsl_w(v35, v51, splat64(0u64 as u64));
				v53 = lda_u64(a1, v35);
				v55 = lda_u32(add64(a1, splat64(40u64 as u64)), v35);
				v59 = lda_u32(add64(v53, cat_w(add_r(v55, v46), R([vdupq_n_u32(0); 2]))), v35);
				v61 = ceq_r(v59, splat(1u32 as u32));
				v62 = and_r(v35, v61);
				v63 = bic_r(v35, v61);
				v64 = bsl_w(v62, v52, v25);
				v66 = bsl_w(v63, sub64(splat64(0u64 as u64), v52), v64);
				v67 = bsl_w(v35, v66, splat64(0u64 as u64));
				(v70, v71) = (v67, v66);
				break 'b4;
			} else {
				(v70, v71) = (splat64(0u64 as u64), v25);
				break 'b4;
			}
		}
		'b7: {
			v72 = fla((cx.fp as u64).wrapping_add(15104), 16);
			ib9e47dba2bd5c523(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, v70, a4, a5, a6);
			v74 = fla((cx.fp as u64).wrapping_add(19456), 16);
			cpyb((cx.fp as u64).wrapping_add(15104), (cx.fp as u64).wrapping_add(19456), &v1, 16);
			v77 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add(0u64)) as *const u8, iota(0), 16);
			v79 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add(8u64)) as *const u8, iota(0), 16);
			if v36 {
				v81 = lda_u64(a2, v35);
				v83 = lda_u32(add64(a2, splat64(8u64 as u64)), v35);
				v87 = add64(v81, cat_w(add_r(v83, mul_r(splat(8u32 as u32), v29)), R([vdupq_n_u32(0); 2])));
				sta_u64(v87, v35, add64(v26, v77));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		'b12: {
			v92 = add64(v26, v79);
			v93 = any(&v1);
			if v93 {
				v95 = v24.wrapping_add(a5);
				if v93 {
					if ((v95 < 64u32)) {
						(v24, v25, v26) = (v95, v71, v92);
						continue 'l1;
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
		v39 = ceq_r(a4, splat(0u32 as u32));
		v40 = and_r(v1, v39);
		v41 = any(&v40);
		if v41 {
			v103 = lda_u64(a2, v40);
			v105 = lda_u32(add64(a2, splat64(12u64 as u64)), v40);
			sta_u64(add64(v103, cat_w(add_r(v105, splat(8u32.wrapping_mul(a3) as u32)), R([vdupq_n_u32(0); 2]))), v40, v92);
			return ;
		} else {
			return ;
		}
	}
}

/// `ic_run_start`, called.
pub(super) unsafe fn ic24a4b842d4103c8(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v7: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u64;
	'b3: {
		v7 = k;
		v15 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v17)) {
			v21 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v21;
			break 'b3;
		} else {
			'b6: {
				v23 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v7, a0);
				v24 = (a1 as u64);
				v25 = (v15 as u64);
				v26 = v24.wrapping_mul(v25);
				if ((v15 == 0u32)) {
					v34 = 0u64;
					break 'b6;
				} else {
					if ((v15 >= 64u32)) {
						v57 = (!0u64);
						v34 = v57;
						break 'b6;
					} else {
						v60 = 1u64.wrapping_shl(v25 as u32).wrapping_sub(1u64);
						v34 = v60;
						break 'b6;
					}
				}
			}
			v36 = (v26.wrapping_shr(6u64 as u32) as u32);
			v38 = (((v26 & 63u64)) as u32);
			v39 = 8u32.wrapping_mul(v36);
			v42 = (((v23.wrapping_add(((v39 as u64))) as u64)) as *const u64).read_unaligned();
			v46 = (((v23.wrapping_add(((v39.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
			v48 = v42.wrapping_shr(((v38 as u64)) as u32);
			v49 = v46.wrapping_shl(1u64 as u32);
			v55 = (((((v48 | v49.wrapping_shl(((63u32.wrapping_sub(v38) as u64)) as u32))) & v34)) as u32);
			v29 = v55;
			break 'b3;
		}
	}
	return v29;
}

