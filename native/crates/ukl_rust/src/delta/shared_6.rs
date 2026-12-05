//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `rl_cell`, called.
pub(super) unsafe fn i0fcfa59e2136ae4d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v63: R<4>;
	let mut v67: u32;
	let mut v68: R<4>;
	let mut v70: u64;
	let mut v71: R<4>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: u64;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v102: R<4>;
	let mut v106: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v109: R<4>;
	let mut v112: u32;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				v31 = id34828185720a773(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					'b9: {
						v41 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, a3, a4);
						v42 = fla((cx.fp as u64).wrapping_add(15616), 80);
						v43 = (l64(a0)[first(&v34) & 7] as u64);
						v45 = eq64(a0, splat64(v43 as u64));
						v46 = bic_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, v41);
							v56 = fla((cx.fp as u64).wrapping_add(27648), 80);
							cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v34, 80);
							break 'b9;
						} else {
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v43, v41);
							v60 = fla((cx.fp as u64).wrapping_add(27648), 80);
							cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v34, 80);
							break 'b9;
						}
					}
					v63 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v42, a4, v31);
					(v50, v51) = (v34, v63);
					break 'b8;
				} else {
					(v50, v51) = (v8, splat64(v10 as u64));
					break 'b8;
				}
			}
			v52 = bic_r(v1, v50);
			v53 = any(&v52);
			if v53 {
				'b15: {
					if v53 {
						v67 = 0u32;
						'l14: loop {
							'b20: {
								v68 = fla((cx.fp as u64).wrapping_add(7168), 32);
								v70 = ((v67 as u64)).wrapping_mul(8u64);
								v71 = add64(v68, splat64(v70 as u64));
								v72 = 11u32.wrapping_add(v67);
								v73 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, a3, a4);
								v74 = fla((cx.fp as u64).wrapping_add(15616), 80);
								v75 = (l64(a0)[first(&v52) & 7] as u64);
								v77 = eq64(a0, splat64(v75 as u64));
								v78 = bic_r(v52, v77);
								v79 = any(&v78);
								if v79 {
									i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, v73);
									v102 = fla((cx.fp as u64).wrapping_add(27648), 80);
									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v52, 80);
									break 'b20;
								} else {
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, v75, v73);
									v106 = fla((cx.fp as u64).wrapping_add(27648), 80);
									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v52, 80);
									break 'b20;
								}
							}
							v109 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, v74, a4, splat(v72 as u32));
							{ let i = words2(iota(0)); stj_u64(v52, v109, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v70 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
							if v53 {
								v112 = v67.wrapping_add(1u32);
								if v53 {
									if ((v112 < 4u32)) {
										v67 = v112;
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				v87 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
				v88 = fla((cx.fp as u64).wrapping_add(7168), 32);
				v89 = fla((cx.fp as u64).wrapping_add(8192), 12);
				v90 = id7b58444fa13051e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v52, a0, v87, v88, v89);
				v92 = ceq_r(v90, R([vdupq_n_u32(0); 2]));
				v93 = and_r(v52, v92);
				v94 = bsl_w(v93, splat64((0i64 as i64) as u64), v51);
				v95 = orr_r(v50, v93);
				v96 = bic_r(v52, v95);
				v97 = any(&v96);
				if v97 {
					v120 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v121 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v96, a0, v120);
					v122 = fla((cx.fp as u64).wrapping_add(8196), 12);
					v123 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v127 = lda_u32(add64(v121, cat_w(add_r(v123, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v96);
					v129 = bsl_w(v96, cat_w(v127, R([vdupq_n_u32(0); 2])), v94);
					v39 = v129;
					break 'b5;
				} else {
					v39 = v94;
					break 'b5;
				}
			} else {
				v39 = v51;
				break 'b5;
			}
		} else {
			v37 = ie279d6ec452a349f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `clif_tape_end`, called.
pub(super) unsafe fn i0ff0b7592c34c840(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ie6aa8bac5f7cbada(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i51efc12c49a24f08(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i4eff69dfb017dc8b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i104892e598ddbe8f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v22: R<4>;
	let mut v24: u64;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v90: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v101: u32;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: bool;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v130: bool;
	let mut v133: R<4>;
	let mut v118: R<4>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v147: R<4>;
	let mut v134: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v163: R<2>;
	let mut v148: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v206: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	'b3: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v22 = cat_w(a3, R([vdupq_n_u32(0); 2]));
		v24 = (((a2 & 63u32)) as u64);
		v26 = add64(shr64(v22, (v24 as u32) % 64), splat64(1u64 as u64));
		v27 = { let w0 = l64(v26); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v29 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v27)));
		v35 = sub64(v22, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v29, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v24 as u32) % 64));
		v36 = add_r(splat(a2 as u32), v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = add_r(v36, splat(v37 as u32));
		v39 = and_r(v38, splat(63u32 as u32));
		v42 = lo::<2, 4>(shrv64(v35, and_r(lo::<2, 4>(cat_w(v39, R([vdupq_n_u32(0); 2]))), splat(63))));
		v44 = add_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v42);
		v46 = clt_r(v39, splat(32u32 as u32));
		v47 = bic_r(v4, v46);
		v50 = bsl_r(v47, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v38, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v52 = add_r(v50, splat(((18446744073709551615u64 as u32)) as u32));
		v54 = and_r((lo::<2, 4>(v35)), v52);
		v57 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v44.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v60 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v57), 1);
		v65 = cne_r(and_r(ne64(and_r(v60, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v66 = and_r(v4, v65);
		v67 = bic_r(v4, v65);
		v68 = any(&v66);
		if v68 {
			v73 = iad459fdf1b96b1f2(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v66, a0, add_r(splat(a1 as u32), and_r((lo::<2, 4>(v60)), splat(v37 as u32))), v54);
			v74 = bsl_w(v66, v73, splat64(0u64 as u64));
			v77 = v74;
			break 'b3;
		} else {
			v77 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v78 = any(&v67);
		if v78 {
			'b11: {
				v82 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v83 = iafcad3172f383bf4(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, splat(a1 as u32), splat(a2 as u32), a3);
				v84 = bsl_r(v67, v83, splat(0u32 as u32));
				if ((((((v82 == 4u32)) as i32)) != (0i64 as i32))) {
					'b14: {
						v94 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v84), 1);
						v95 = bsl_r(v67, v94, splat(0u32 as u32));
						v97 = bsl_w(v67, cat_w(v95, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
						v101 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v67, splat(v101 as u32), splat(0u32 as u32));
						v106 = cne_r(and_r(ceq_r(v102, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v107 = and_r(v67, v106);
						v108 = bic_r(v67, v106);
						v109 = bsl_w(v107, v97, splat64(0u64 as u64));
						v110 = any(&v108);
						if v110 {
							'b17: {
								v124 = cne_r(and_r(ceq_r(v102, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v125 = and_r(v108, v124);
								v126 = bic_r(v108, v124);
								v129 = bsl_w(v125, sx64(v95), splat64(0u64 as u64));
								v130 = any(&v126);
								if v130 {
									'b19: {
										v140 = bsl_r(v126, add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v143 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v126, v140), 1);
										v144 = bsl_r(v126, v143, splat(0u32 as u32));
										if v130 {
											(v150, v151, v152, v153, v154) = (v126, splat(0u32 as u32), v144, splat(0u32 as u32), v12);
											'l18: loop {
												'b24: {
													v158 = cne_r(and_r(clt_r(v151, v152), splat(1)), splat((0i64 as i32) as u32));
													v159 = and_r(v150, v158);
													v160 = bic_r(v150, v158);
													v161 = any(&v159);
													if v161 {
														v169 = add_r(v151, R(core::array::from_fn(|r| vshlq_u32(sub_r(v152, v151).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v172 = add_r(add_r(v140, R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
														v175 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v159, v172), 1);
														v177 = and_r(cle_r(v175, a3), splat(1));
														v178 = add_r(v169, splat(1u32 as u32));
														v180 = cne_r(v177, splat((0i64 as i32) as u32));
														v181 = bic_r(v159, v180);
														v182 = bsl_r(v181, v151, v178);
														v183 = bsl_r(v181, v169, v152);
														v184 = bsl_r(v159, v182, v151);
														v185 = bsl_r(v159, v183, v152);
														(v188, v189) = (v184, v185);
														break 'b24;
													} else {
														(v188, v189) = (v151, v152);
														break 'b24;
													}
												}
												v190 = bsl_r(v160, v188, v153);
												v191 = orr_r(v154, v160);
												v192 = bic_r(v150, v191);
												v193 = any(&v192);
												if v193 {
													(v150, v151, v152, v153, v154) = (v192, v188, v189, v190, v191);
													continue 'l18;
												} else {
													v163 = v190;
													break 'b19;
												}
											}
										} else {
											v163 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v130 {
										v199 = add_r(add_r(v140, R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v202 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v126, v199), 1);
										v206 = bsl_w(v126, orr_r(shl64(cat_w(v202, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v97), v129);
										v147 = v206;
										break 'b17;
									} else {
										v147 = v129;
										break 'b17;
									}
								} else {
									v147 = v129;
									break 'b17;
								}
							}
							v148 = bsl_w(v108, v147, v109);
							v133 = v148;
							break 'b14;
						} else {
							v133 = v109;
							break 'b14;
						}
					}
					v134 = bsl_w(v67, v133, splat64(0u64 as u64));
					v117 = v134;
					break 'b11;
				} else {
					v114 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v84), 1);
					v115 = bsl_w(v67, v114, splat64(0u64 as u64));
					v117 = v115;
					break 'b11;
				}
			}
			v118 = bsl_w(v67, v117, v77);
			v90 = v118;
			break 'b8;
		} else {
			v90 = v77;
			break 'b8;
		}
	}
	return v90;
}

/// `wv_key_lowest`, called.
pub(super) unsafe fn i10c6da5740a9a805(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: bool;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: u64;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v162: R<4>;
	let mut v166: R<4>;
	let mut v117: bool;
	let mut v149: R<2>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v119: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v128: R<2>;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v187: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v189: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v190: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v208: R<2>;
	let mut v215: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v217: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v258: R<2>;
	let mut v261: R<4>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v278: R<2>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v294: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v304: bool;
	let mut v322: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v312: R<4>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v318: R<2>;
	'b5: {
		v4 = k;
		v20 = 0i64;
		v25 = (l64(a0)[first(&v4) & 7] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			v32 = ceq_r(a5, splat(4294967295u32 as u32));
			v33 = and_r(v4, v32);
			v34 = bic_r(v4, v33);
			v35 = any(&v34);
			if v35 {
				(v43, v44, v45, v46, v47, v48, v49) = (v34, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
				'l6: loop {
					'b11: {
						v50 = any(&v43);
						if v50 {
							v58 = add64(a0, splat64(176u64 as u64));
							v59 = lda_u64(v58, v43);
							v63 = lda_u32(add64(v59, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v43);
							v64 = clt_r(v44, v63);
							v67 = and_r(v64, clt_r(v45, splat(2u32 as u32)));
							v68 = and_r(v43, v67);
							v69 = any(&v68);
							if v69 {
								'b18: {
									v72 = add64(a0, splat64(184u64 as u64));
									v73 = lda_u64(v72, v68);
									v74 = id34828185720a773(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v68, v73, a2, v44);
									v75 = lda_u64(v58, v68);
									v79 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v44))));
									v82 = lda_u32(add64(v75, cat_w(v79, R([vdupq_n_u32(0); 2]))), v68);
									v83 = ceq_r(v74, splat(4294967295u32 as u32));
									v84 = cne_r(v82, splat(1u32 as u32));
									v86 = and_r(v84, cne_r(v82, splat(4u32 as u32)));
									v90 = orr_r(v83, and_r(v86, cne_r(v82, splat(5u32 as u32))));
									v91 = and_r(v68, v90);
									v92 = bic_r(v68, v91);
									v93 = bic_r(v92, v33);
									v94 = any(&v93);
									if v94 {
										'b21: {
											v98 = ceq_r(v82, splat(1u32 as u32));
											v99 = and_r(v93, v98);
											v100 = bic_r(v93, v98);
											v101 = any(&v99);
											if v101 {
												v112 = lda_u64(v72, v99);
												v113 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v99, a0, v112, a2, a3, a4, v44);
												v116 = v113;
												break 'b21;
											} else {
												v116 = splat64(v20 as u64);
												break 'b21;
											}
										}
										'b28: {
											v117 = any(&v100);
											if v117 {
												v119 = lda_u64(v58, v100);
												v123 = lda_u32(add64(v119, cat_w(add_r(v79, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v100);
												v124 = cat_w(v123, R([vdupq_n_u32(0); 2]));
												v128 = lda_u32(add64(v119, cat_w(add_r(v79, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v100);
												v133 = bsl_w(v100, orr_r(v124, shl64(cat_w(v128, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v116);
												v136 = v133;
												break 'b28;
											} else {
												v136 = v116;
												break 'b28;
											}
										}
										v138 = ceq_r(v45, splat(0u32 as u32));
										v139 = and_r(v93, v138);
										v140 = bic_r(v93, v138);
										v141 = bsl_r(v139, v74, v46);
										v142 = bsl_w(v139, v136, v47);
										v143 = bsl_r(v140, v74, v48);
										v144 = bsl_w(v140, v136, v49);
										v146 = bsl_r(v93, add_r(v45, splat(1u32 as u32)), v45);
										(v104, v105, v106, v107, v108) = (v146, v141, v142, v143, v144);
										break 'b18;
									} else {
										(v104, v105, v106, v107, v108) = (v45, v46, v47, v48, v49);
										break 'b18;
									}
								}
								v109 = bic_r(v68, v33);
								v110 = any(&v109);
								if v110 {
									v149 = bsl_r(v109, add_r(v44, splat(1u32 as u32)), v44);
									(v43, v44, v45, v46, v47, v48, v49) = (v109, v149, v104, v105, v106, v107, v108);
									continue 'l6;
								} else {
									(v52, v53, v54, v55, v56) = (v104, v105, v107, v106, v108);
									break 'b11;
								}
							} else {
								(v52, v53, v54, v55, v56) = (v45, v46, v48, v47, v49);
								break 'b11;
							}
						} else {
							(v52, v53, v54, v55, v56) = (v45, v46, v48, v47, v49);
							break 'b11;
						}
					}
					if v35 {
						'b24: {
							v152 = fla((cx.fp as u64).wrapping_add(11520), 368);
							v153 = fla((cx.fp as u64).wrapping_add(23296), 368);
							v154 = (l64(a0)[first(&v34) & 7] as u64);
							v156 = eq64(a0, splat64(v154 as u64));
							v157 = bic_r(v34, v156);
							v158 = any(&v157);
							if v158 {
								i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v34, a0, a5);
								v162 = fla((cx.fp as u64).wrapping_add(55296), 368);
								cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(55296), &v34, 368);
								break 'b24;
							} else {
								ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v34, v154, a5);
								v166 = fla((cx.fp as u64).wrapping_add(55296), 368);
								cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(55296), &v34, 368);
								break 'b24;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(23296), &v34, 368);
						v170 = fla((cx.fp as u64).wrapping_add(11824), 368);
						{ let i = words2(iota(0)); stj_u32(v34, v52, |j| (((cx.fp as u64).wrapping_add(11824)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v172 = fla((cx.fp as u64).wrapping_add(11800), 368);
						v173 = cat_w(v53, R([vdupq_n_u32(0); 2]));
						{ let i = words2(iota(0)); stj_u64(v34, orr_r(v173, shl64(cat_w(v54, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11800)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v178 = fla((cx.fp as u64).wrapping_add(11784), 368);
						{ let i = words2(iota(0)); stj_u64(v34, v55, |j| (((cx.fp as u64).wrapping_add(11784)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v180 = fla((cx.fp as u64).wrapping_add(11792), 368);
						{ let i = words2(iota(0)); stj_u64(v34, v56, |j| (((cx.fp as u64).wrapping_add(11792)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v182 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v34, v152);
						(v184, v185, v186) = (v34, v182, splat(4294967295u32 as u32));
						'l27: loop {
							'b33: {
								v187 = any(&v184);
								if v187 {
									v193 = cne_r(v185, splat(4294967295u32 as u32));
									v194 = and_r(v184, v193);
									v195 = any(&v194);
									if v195 {
										'b37: {
											v199 = cge_r(v185, v186);
											v200 = and_r(v194, v199);
											v201 = bic_r(v194, v200);
											v202 = bic_r(v201, v33);
											v203 = any(&v202);
											if v203 {
												(v212, v213, v214) = (v202, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
												'l36: loop {
													'b44: {
														v215 = any(&v212);
														if v215 {
															v222 = add64(a0, splat64(176u64 as u64));
															v223 = lda_u64(v222, v212);
															v227 = lda_u32(add64(v223, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v212);
															v230 = and_r(clt_r(v213, v227), v214);
															v231 = and_r(v212, v230);
															v232 = any(&v231);
															if v232 {
																'b47: {
																	v238 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v213))));
																	v239 = lda_u64(v222, v231);
																	v242 = lda_u32(add64(v239, cat_w(v238, R([vdupq_n_u32(0); 2]))), v231);
																	v244 = ceq_r(v242, splat(3u32 as u32));
																	v245 = and_r(v231, v244);
																	v246 = bic_r(v231, v244);
																	v247 = any(&v245);
																	if v247 {
																		v250 = add64(a0, splat64(184u64 as u64));
																		v251 = lda_u64(v250, v245);
																		v252 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v245, a0, v251, a2, a5, v185, v213);
																		v253 = lda_u64(v250, v245);
																		v254 = lda_u64(v222, v245);
																		v258 = lda_u32(add64(v254, cat_w(add_r(v238, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v245);
																		v261 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v245, a0, v253, a2, a5, v185, and_r(R(core::array::from_fn(|r| vshlq_u32(v258.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																		v263 = bsl_r(v245, eq64(v252, v261), v214);
																		v266 = v263;
																		break 'b47;
																	} else {
																		v266 = v214;
																		break 'b47;
																	}
																}
																'b52: {
																	v267 = any(&v246);
																	if v267 {
																		'b53: {
																			v269 = ceq_r(v242, splat(4u32 as u32));
																			v272 = orr_r(v269, ceq_r(v242, splat(5u32 as u32)));
																			v273 = and_r(v246, v272);
																			v274 = bic_r(v246, v272);
																			v275 = any(&v273);
																			if v275 {
																				v283 = lda_u64(add64(a0, splat64(184u64 as u64)), v273);
																				v284 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v273, a0, v283, a2, a5, v185, v213);
																				v285 = lda_u64(v222, v273);
																				v289 = lda_u32(add64(v285, cat_w(add_r(v238, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v273);
																				v290 = cat_w(v289, R([vdupq_n_u32(0); 2]));
																				v294 = lda_u32(add64(v285, cat_w(add_r(v238, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v273);
																				v300 = bsl_r(v273, eq64(v284, orr_r(v290, shl64(cat_w(v294, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v266);
																				v303 = v300;
																				break 'b53;
																			} else {
																				v303 = v266;
																				break 'b53;
																			}
																		}
																		v304 = any(&v274);
																		if v304 {
																			v307 = ceq_r(v242, splat(1u32 as u32));
																			v308 = and_r(v274, v307);
																			v309 = any(&v308);
																			if v309 {
																				v312 = add64(a0, splat64(184u64 as u64));
																				v313 = lda_u64(v312, v308);
																				v314 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v308, a0, v313, a2, a5, v185, v213);
																				v315 = lda_u64(v312, v308);
																				v316 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v308, a0, v315, a2, a3, a4, v213);
																				v318 = bsl_r(v308, eq64(v314, v316), v303);
																				v278 = v318;
																				break 'b52;
																			} else {
																				v278 = v303;
																				break 'b52;
																			}
																		} else {
																			v278 = v303;
																			break 'b52;
																		}
																	} else {
																		v278 = v266;
																		break 'b52;
																	}
																}
																v279 = bic_r(v231, v33);
																v280 = any(&v279);
																if v280 {
																	v322 = bsl_r(v279, add_r(v213, splat(1u32 as u32)), v213);
																	(v212, v213, v214) = (v279, v322, v278);
																	continue 'l36;
																} else {
																	v217 = v278;
																	break 'b44;
																}
															} else {
																v217 = v214;
																break 'b44;
															}
														} else {
															v217 = v214;
															break 'b44;
														}
													}
													v218 = v217;
													v219 = and_r(v202, v218);
													v220 = bsl_r(v219, v185, v186);
													v208 = v220;
													break 'b37;
												}
											} else {
												v208 = v186;
												break 'b37;
											}
										}
										v209 = bic_r(v194, v33);
										v210 = any(&v209);
										if v210 {
											v325 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v152);
											v326 = bsl_r(v209, v325, v185);
											(v184, v185, v186) = (v209, v326, v208);
											continue 'l27;
										} else {
											v189 = v208;
											break 'b33;
										}
									} else {
										v189 = v186;
										break 'b33;
									}
								} else {
									v189 = v186;
									break 'b33;
								}
							}
							v190 = bsl_r(v34, v189, splat(4294967295u32 as u32));
							v39 = v190;
							break 'b5;
						}
					} else {
						v39 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v39 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v37 = i2ee0a1747e67e0bc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v25, a1, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `k0_pass_clear_items`'s chunk of every lane.
pub(super) unsafe fn i10d1b18b7a706fb3(cx: Cx) {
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
	i91c8eeab7ff7fecc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_side`, called.
#[inline(never)]
pub(super) unsafe fn i10fe3e6cda46b731(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v85: R<4>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v35 = lda_u32(add64(a1, splat64((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v37 = add_r(v35, splat(8u32.wrapping_mul(a3) as u32));
			v38 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v37, splat(0u32 as u32), 4u32);
			v39 = lo::<2, 4>(v38);
			v40 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v37, splat(4u32 as u32), 4u32);
			v41 = lo::<2, 4>(v40);
			v43 = mul_r(splat(4u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-10)))));
			v44 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v39, v43, 4u32);
			v45 = lo::<2, 4>(v44);
			v47 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v39, add_r(v43, splat(4u32 as u32)), 4u32);
			v48 = lo::<2, 4>(v47);
			(v54, v55, v56) = (v1, v45, v48);
			'l3: loop {
				'b9: {
					v57 = any(&v54);
					if v57 {
						v65 = clt_r(v55, v56);
						v66 = and_r(v54, v65);
						v67 = any(&v66);
						if v67 {
							v71 = R(core::array::from_fn(|r| vshlq_u32(add_r(v55, v56).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
							v73 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v66, a0, v41, mul_r(splat(8u32 as u32), v71), 4u32);
							v76 = clt_r((lo::<2, 4>(v73)), a4);
							v77 = and_r(v66, v76);
							v78 = bic_r(v66, v76);
							v80 = bsl_r(v77, add_r(v71, splat(1u32 as u32)), v55);
							v81 = bsl_r(v78, v71, v56);
							(v54, v55, v56) = (v66, v80, v81);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v59 = clt_r(v55, v48);
					v60 = v59;
					v61 = and_r(v1, v60);
					v62 = any(&v61);
					if v62 {
						v85 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v61, a0, v41, mul_r(splat(8u32 as u32), v55), 4u32);
						v88 = bsl_r(v61, ceq_r((lo::<2, 4>(v85)), a4), v59);
						v91 = v88;
						break 'b12;
					} else {
						v91 = v59;
						break 'b12;
					}
				}
				'b15: {
					v92 = v91;
					v93 = and_r(v1, v92);
					v94 = any(&v93);
					if v94 {
						v98 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v93, a0, v41, add_r(mul_r(splat(8u32 as u32), v55), splat(4u32 as u32)), 4u32);
						v99 = lo::<2, 4>(v98);
						(v102, v103) = (v93, v99);
						break 'b15;
					} else {
						(v102, v103) = (v7, splat(v14 as u32));
						break 'b15;
					}
				}
				v104 = bic_r(v1, v102);
				v105 = bsl_r(v104, splat(0u32 as u32), v103);
				v52 = v105;
				break 'b4;
			}
		} else {
			v50 = i206b6e5b6b94e018(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4);
			v52 = v50;
			break 'b4;
		}
	}
	return v52;
}

/// `clif_f17_first_child`, called.
pub(super) unsafe fn i113bb848a903214c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = i84739ef13a2c2c99(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `k0_pass_place_inner`, called.
pub(super) unsafe fn i114fcaa06bce6729(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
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
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: i64;
	let mut v154: u32;
	let mut v155: R<4>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<4>;
	let mut v161: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: R<2>;
	let mut v185: u32;
	v9 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(52224);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v9, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v9, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v9, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v9, v102);
		v104 = bic_r(v9, v103);
		v105 = any(&v104);
		if v105 {
			'b14: {
				v116 = fla((cx.fp as u64).wrapping_add(28160), 4);
				{ let i = words2(iota(0)); stj_u32(v104, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(28160)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v118 = fla((cx.fp as u64).wrapping_add(19968), 248);
				v119 = fla((cx.fp as u64).wrapping_add(27904), 4);
				v120 = i13d9d84323c1e5fd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v104, splat64(v57 as u64), v71, v74, v85, v118, v119);
				v122 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v104, v57, v122);
				v124 = (cx.fp as u64).wrapping_add(35328);
				core::ptr::copy((v57 as u64) as *const u8, (v124 as u64) as *mut u8, 176);
				v126 = (((v74 as u64)) as *const u64).read_unaligned();
				v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v104, v124, ((v126 as u32)));
				v130 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v104, v57, v130);
				v133 = (((v128.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v134 = (v133 as u32);
				v135 = fla((cx.fp as u64).wrapping_add(29696), 152);
				zrob((cx.fp as u64).wrapping_add(29696), &v104, 152);
				zro(at((cx.fp as u64).wrapping_add(29696), iota(0), 152), &v104, 36);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(29696)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v139 = fla((cx.fp as u64).wrapping_add(29732), 152);
				zro(at((cx.fp as u64).wrapping_add(29732), iota(0), 152), &v104, 36);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(29732)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v142 = fla((cx.fp as u64).wrapping_add(29768), 152);
				zro(at((cx.fp as u64).wrapping_add(29768), iota(0), 152), &v104, 72);
				{ let i = words2(iota(0)); stj_u64(v104, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(29768)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v145 = fla((cx.fp as u64).wrapping_add(29840), 152);
				{ let i = words2(iota(0)); stj_u8(v104, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(29840)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v147 = fla((cx.fp as u64).wrapping_add(29844), 152);
				v149 = (((v74.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v104, splat(((v149 as i32)) as u32), |j| (((cx.fp as u64).wrapping_add(29844)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				if v105 {
					v154 = 0u32;
					'l13: loop {
						v155 = add64(v135, splat64(36u64 as u64));
						v156 = (v154 as u64);
						v157 = v156.wrapping_mul(4u64);
						v158 = add64(v155, splat64(v157 as u64));
						v161 = 420u32.wrapping_add(4u32.wrapping_mul(v134.wrapping_add(1u32)));
						v165 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v85), splat(v154 as u32))));
						v168 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v104, v165), 1);
						{ let i = words2(iota(0)); stj_u32(v104, v168, |j| (((cx.fp as u64).wrapping_add(29696).wrapping_add(36u64).wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						v170 = add64(v135, splat64(72u64 as u64));
						v171 = v156.wrapping_mul(8u64);
						v172 = add64(v170, splat64(v171 as u64));
						v177 = (((v71.wrapping_add((((4u32.wrapping_add(v154) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v178 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v104, v57, v177);
						{ let i = words2(iota(0)); stj_u64(v104, splat64(v178 as u64), |j| (((cx.fp as u64).wrapping_add(29696).wrapping_add(72u64).wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						if v105 {
							v185 = v154.wrapping_add(1u32);
							if v105 {
								if ((v185 < 9u32)) {
									v154 = v185;
									continue 'l13;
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
				} else {
					break 'b14;
				}
			}
			v181 = i3f62fff844ce22bf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v104, v118, v135, v120, v116);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_match_bound`, called.
pub(super) unsafe fn i11582e5ba0f793cd(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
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
	let mut v80: R<2>;
	'b5: {
		v1 = k;
		v16 = ic9ec28ea92838842(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3, a4, a5);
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
					v36 = lda_u32(add64(add64(a1, splat64(32u64 as u64)), splat64(4u64 as u64)), v28);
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
						v54 = add64(a1, splat64(32u64 as u64));
						v55 = lda_u64(v52, v48);
						v56 = i563dfa148b9776ac(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v48, v53, v54, v55, v17);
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
										v79 = i8f2a2fc334bced69(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v75, a1, v17, v63);
										v80 = bsl_r(v75, v79, v63);
										(v62, v63, v64) = (v75, v80, v74);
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

/// `merge_enckeys_items_inner`, called.
pub(super) unsafe fn i116a5dbc04d23191(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = i215216446c5bdcdc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `consolidate_encwords_items_inner`, called.
pub(super) unsafe fn i11de55d04bf9b766(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = if27abb0353f20a51(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `merge_header_items_inner`, called.
pub(super) unsafe fn i125c199e7b91657c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_scan`'s chunk of every lane.
pub(super) unsafe fn i12df049527bca596(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i14845237fca38637(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wv_xval`, called.
pub(super) unsafe fn i1376e2de3d476374(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v11: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v1, a1), 1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add_r(a1, splat(4u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v17, v21), 1);
			v25 = i48e2b0c4d4d7ab6a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, v24);
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v29 = any(&v18);
		if v29 {
			v31 = add_r(a1, splat(8u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v31), 1);
			v35 = cat_w(v34, R([vdupq_n_u32(0); 2]));
			v36 = add_r(a1, splat(12u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v36), 1);
			v44 = bsl_w(v18, orr_r(v35, shl64(cat_w(v39, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v28);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v28;
			break 'b6;
		}
	}
	return v47;
}

/// `replace_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn i1380f95d8162d975(cx: Cx) {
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
	i0faa1b08f12539a0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_item`, called.
pub(super) unsafe fn i13d9d84323c1e5fd(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v11: R<2>;
	let mut v36: u32;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v40: R<4>;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<4>;
	let mut v88: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v100: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v150: R<2>;
	'b3: {
		v11 = k;
		v36 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v37 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, splat(v36 as u32));
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v11, a0, splat(((v38 as u32)) as u32));
		v42 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v43 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, splat(v42 as u32));
		v45 = lda_u64(add64(v40, splat64(328u64 as u64)), v11);
		v46 = lo::<2, 4>(v45);
		v49 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v46, splat(1u32 as u32))));
		v53 = add64(v37, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v46)), R([vdupq_n_u32(0); 2])));
		v54 = lda_u32(v53, v11);
		v56 = add_r(v49, mul_r(splat(36u32 as u32), v54));
		v57 = mul_r(splat(2u32 as u32), a3);
		v63 = lda_u32(add64(v37, cat_w(add_r(v56, mul_r(splat(4u32 as u32), add_r(v57, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v11);
		sta_u32(a5, v11, v63);
		v65 = lda_u32(a5, v11);
		v66 = fla((cx.fp as u64).wrapping_add(7936), 168);
		v67 = (l64(a0)[first(&v11) & 7] as u64);
		v69 = eq64(a0, splat64(v67 as u64));
		v70 = bic_r(v11, v69);
		v71 = (l64(v40)[first(&v11) & 7] as u64);
		v73 = eq64(v40, splat64(v71 as u64));
		v74 = bic_r(v11, v73);
		v75 = orr_r(v70, v74);
		v76 = (l64(v43)[first(&v11) & 7] as u64);
		v78 = eq64(v43, splat64(v76 as u64));
		v79 = bic_r(v11, v78);
		v80 = orr_r(v75, v79);
		v81 = any(&v80);
		if v81 {
			i18f8b8c9f1a50225(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v40, v43, v65);
			v84 = fla((cx.fp as u64).wrapping_add(25600), 168);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(25600), &v11, 168);
			break 'b3;
		} else {
			ieb32a0d349008fac(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, v67, v71, v76, v65);
			v88 = fla((cx.fp as u64).wrapping_add(25600), 168);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(25600), &v11, 168);
			break 'b3;
		}
	}
	cpy(l64(a4), at((cx.fp as u64).wrapping_add(7936), iota(0), 168), &v11, 168);
	v92 = add64(a4, splat64(168u64 as u64));
	v93 = lda_u32(a5, v11);
	v100 = lda_u64(add64(v40, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v93), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v11);
	sta_u64(v92, v11, v100);
	v103 = add64(a4, splat64(176u64 as u64));
	v105 = lda_u32(add64(v37, splat64(388u64 as u64)), v11);
	sta_u64(v103, v11, cat_w(v105, R([vdupq_n_u32(0); 2])));
	v108 = add64(a4, splat64(184u64 as u64));
	v110 = lda_u32(add64(v37, splat64(392u64 as u64)), v11);
	sta_u64(v108, v11, cat_w(v110, R([vdupq_n_u32(0); 2])));
	v113 = add64(a4, splat64(192u64 as u64));
	v115 = lda_u32(add64(v37, splat64(396u64 as u64)), v11);
	sta_u64(v113, v11, cat_w(v115, R([vdupq_n_u32(0); 2])));
	v118 = add64(a4, splat64(200u64 as u64));
	v120 = lda_u32(add64(v37, splat64(400u64 as u64)), v11);
	sta_u64(v118, v11, cat_w(v120, R([vdupq_n_u32(0); 2])));
	v123 = add64(a4, splat64(208u64 as u64));
	v125 = lda_u32(add64(v37, splat64(404u64 as u64)), v11);
	sta_u64(v123, v11, cat_w(v125, R([vdupq_n_u32(0); 2])));
	v128 = add64(a4, splat64(216u64 as u64));
	v130 = lda_u32(add64(v37, splat64(408u64 as u64)), v11);
	sta_u64(v128, v11, cat_w(v130, R([vdupq_n_u32(0); 2])));
	sta_u64(add64(a4, splat64(224u64 as u64)), v11, v37);
	sta_u32(add64(a4, splat64(232u64 as u64)), v11, v46);
	sta_u32(add64(a4, splat64(236u64 as u64)), v11, a3);
	v139 = add64(a4, splat64(240u64 as u64));
	v140 = lda_u32(a5, v11);
	sta_u32(v139, v11, v140);
	v142 = lda_u32(v53, v11);
	v144 = add_r(v49, mul_r(splat(36u32 as u32), v142));
	v150 = lda_u32(add64(v37, cat_w(add_r(v144, mul_r(splat(4u32 as u32), add_r(v57, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v11);
	return v150;
}

/// `clif_f17_start`, called.
pub(super) unsafe fn i140d9bba02c0dde4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v35: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = ife0b95aa207d405d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = id94459d51431f7cb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `one_level`, called.
pub(super) unsafe fn i142dcef0c825c3d8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v14: bool;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v83: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v78: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v118: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v111: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v153: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: u64;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v175: R<4>;
	let mut v179: R<4>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v205: u64;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v213: R<4>;
	let mut v217: R<4>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v227: R<2>;
	let mut v245: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v264: R<2>;
	let mut v265: R<4>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<2>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v14 = false;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = add64(a0, splat64(184u64 as u64));
			v30 = lda_u64(v29, v3);
			v32 = lda_u32(add64(v30, splat64(0u64 as u64)), v3);
			v33 = sub_r(v32, splat(1u32 as u32));
			v34 = lda_u64(a1, v3);
			v35 = add64(a1, splat64(36u64 as u64));
			v36 = lda_u32(v35, v3);
			v41 = lda_u32(add64(v34, cat_w(add_r(v36, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v3);
			v42 = add_r(a2, splat(1u32 as u32));
			v43 = lda_u64(v29, v3);
			v44 = i866f7792fc2cdd67(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v3, v43, v33);
			(v50, v51) = (v3, a2);
			'l3: loop {
				'b9: {
					v52 = any(&v50);
					if v52 {
						'b10: {
							v54 = cgt_r(v51, splat(0u32 as u32));
							v55 = v54;
							v56 = and_r(v50, v55);
							v57 = any(&v56);
							if v57 {
								v60 = lda_u64(a1, v56);
								v61 = lda_u32(v35, v56);
								v67 = lda_u32(add64(v60, cat_w(add_r(v61, mul_r(splat(4u32 as u32), sub_r(v51, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v56);
								v68 = iba491e1792a50ef7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v56, a0, v44, v33, v67, v41);
								v69 = bsl_r(v56, v68, v54);
								v72 = v69;
								break 'b10;
							} else {
								v72 = v54;
								break 'b10;
							}
						}
						v73 = v72;
						v74 = and_r(v50, v73);
						v75 = any(&v74);
						if v75 {
							v78 = bsl_r(v74, sub_r(v51, splat(1u32 as u32)), v51);
							(v50, v51) = (v74, v78);
							continue 'l3;
						} else {
							(v81, v82) = (v3, v42);
							break 'b9;
						}
					} else {
						(v81, v82) = (v3, v42);
						break 'b9;
					}
				}
				'l9: loop {
					'b17: {
						v83 = any(&v81);
						if v83 {
							'b18: {
								v85 = lda_u64(a1, v81);
								v87 = lda_u32(add64(v85, splat64(0u64 as u64)), v81);
								v88 = clt_r(v82, v87);
								v89 = v88;
								v90 = and_r(v81, v89);
								v91 = any(&v90);
								if v91 {
									v94 = lda_u64(a1, v90);
									v95 = lda_u32(v35, v90);
									v100 = lda_u32(add64(v94, cat_w(add_r(v95, mul_r(splat(4u32 as u32), v82)), R([vdupq_n_u32(0); 2]))), v90);
									v101 = iba491e1792a50ef7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v90, a0, v44, v33, v100, v41);
									v102 = bsl_r(v90, v101, v88);
									v105 = v102;
									break 'b18;
								} else {
									v105 = v88;
									break 'b18;
								}
							}
							v106 = v105;
							v107 = and_r(v81, v106);
							v108 = any(&v107);
							if v108 {
								v111 = bsl_r(v107, add_r(v82, splat(1u32 as u32)), v82);
								(v81, v82) = (v107, v111);
								continue 'l9;
							} else {
								(v114, v115, v116, v117) = (v3, v51, splat(if v14 { u32::MAX } else { 0 }), v7);
								break 'b17;
							}
						} else {
							(v114, v115, v116, v117) = (v3, v51, splat(if v14 { u32::MAX } else { 0 }), v7);
							break 'b17;
						}
					}
					'l17: loop {
						'b25: {
							v118 = any(&v114);
							if v118 {
								v126 = clt_r(v115, v82);
								v127 = and_r(v114, v126);
								v128 = any(&v127);
								if v128 {
									v131 = cne_r(v115, a2);
									v132 = v131;
									v133 = and_r(v127, v132);
									v134 = lda_u64(a1, v133);
									v136 = lda_u32(add64(a1, splat64(40u64 as u64)), v133);
									v141 = lda_u32(add64(v134, cat_w(add_r(v136, mul_r(splat(4u32 as u32), v115)), R([vdupq_n_u32(0); 2]))), v133);
									v144 = and_r(v131, ceq_r(v141, splat(1u32 as u32)));
									v145 = and_r(v127, v144);
									v146 = bsl_r(v145, splat(if false { u32::MAX } else { 0 }), v116);
									v147 = orr_r(v117, v145);
									v148 = bic_r(v127, v147);
									v149 = any(&v148);
									if v149 {
										v153 = bsl_r(v148, add_r(v115, splat(1u32 as u32)), v115);
										(v114, v115, v116, v117) = (v148, v153, v146, v147);
										continue 'l17;
									} else {
										(v120, v121) = (v147, v146);
										break 'b25;
									}
								} else {
									(v120, v121) = (v117, v116);
									break 'b25;
								}
							} else {
								(v120, v121) = (v117, v116);
								break 'b25;
							}
						}
						v122 = bic_r(v3, v120);
						v123 = any(&v122);
						if v123 {
							'b32: {
								v156 = fla((cx.fp as u64).wrapping_add(10496), 368);
								v157 = add64(a0, splat64(208u64 as u64));
								v158 = lda_u32(v157, v122);
								v160 = lda_u64(add64(a0, splat64(176u64 as u64)), v122);
								v161 = fla((cx.fp as u64).wrapping_add(22272), 368);
								v162 = (l64(a0)[first(&v122) & 7] as u64);
								v164 = eq64(a0, splat64(v162 as u64));
								v165 = bic_r(v122, v164);
								v166 = (l64(v160)[first(&v122) & 7] as u64);
								v168 = eq64(v160, splat64(v166 as u64));
								v169 = bic_r(v122, v168);
								v170 = orr_r(v165, v169);
								v171 = any(&v170);
								if v171 {
									i572ace6d6107c5c5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v122, a0, v158, v160, v41, v44, v33);
									v175 = fla((cx.fp as u64).wrapping_add(66560), 368);
									cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(66560), &v122, 368);
									break 'b32;
								} else {
									i52c837c5edf015d2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v122, v162, v158, v166, v41, v44, v33);
									v179 = fla((cx.fp as u64).wrapping_add(66560), 368);
									cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(66560), &v122, 368);
									break 'b32;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(22272), &v122, 368);
							v183 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v122, v156);
							(v185, v186, v187, v188) = (v122, v183, v120, v121);
							'l33: loop {
								'b38: {
									v189 = any(&v185);
									if v189 {
										v197 = cne_r(v186, splat(4294967295u32 as u32));
										v198 = and_r(v185, v197);
										v199 = any(&v198);
										if v199 {
											'b41: {
												v202 = lda_u32(v157, v198);
												v203 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v198, a0, v202, v186);
												v204 = fla((cx.fp as u64).wrapping_add(42240), 80);
												v205 = (l64(a0)[first(&v198) & 7] as u64);
												v207 = eq64(a0, splat64(v205 as u64));
												v208 = bic_r(v198, v207);
												v209 = any(&v208);
												if v209 {
													i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v198, a0, v203);
													v213 = fla((cx.fp as u64).wrapping_add(54272), 80);
													cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v198, 80);
													break 'b41;
												} else {
													ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v198, v205, v203);
													v217 = fla((cx.fp as u64).wrapping_add(54272), 80);
													cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v198, 80);
													break 'b41;
												}
											}
											v220 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v198, v204, v186, v33);
											(v222, v223, v224) = (v198, v51, splat(if false { u32::MAX } else { 0 }));
											'l42: loop {
												'b47: {
													v225 = any(&v222);
													if v225 {
														v237 = clt_r(v223, v82);
														v240 = and_r(v237, ceq_r(v224, R([vdupq_n_u32(0); 2])));
														v241 = and_r(v222, v240);
														v242 = any(&v241);
														if v242 {
															'b52: {
																v245 = lda_u64(a1, v241);
																v247 = lda_u32(add64(a1, splat64(40u64 as u64)), v241);
																v248 = mul_r(splat(4u32 as u32), v223);
																v252 = lda_u32(add64(v245, cat_w(add_r(v247, v248), R([vdupq_n_u32(0); 2]))), v241);
																v253 = cne_r(v252, splat(1u32 as u32));
																v254 = v253;
																v255 = and_r(v241, v254);
																v256 = any(&v255);
																if v256 {
																	v259 = lda_u64(a1, v255);
																	v260 = lda_u32(v35, v255);
																	v264 = lda_u32(add64(v259, cat_w(add_r(v260, v248), R([vdupq_n_u32(0); 2]))), v255);
																	v265 = i1b209e01bb4ccf6c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, a0, v264, v33);
																	v267 = bsl_r(v255, eq64(v265, v220), v253);
																	v270 = v267;
																	break 'b52;
																} else {
																	v270 = v253;
																	break 'b52;
																}
															}
															v271 = bsl_r(v241, v270, v224);
															v272 = bic_r(v241, v187);
															v273 = any(&v272);
															if v273 {
																v276 = bsl_r(v272, add_r(v223, splat(1u32 as u32)), v223);
																(v222, v223, v224) = (v272, v276, v271);
																continue 'l42;
															} else {
																v227 = v271;
																break 'b47;
															}
														} else {
															v227 = v224;
															break 'b47;
														}
													} else {
														v227 = v224;
														break 'b47;
													}
												}
												v228 = bic_r(v198, v187);
												v230 = ceq_r(v227, R([vdupq_n_u32(0); 2]));
												v231 = and_r(v228, v230);
												v232 = bsl_r(v231, splat(if false { u32::MAX } else { 0 }), v188);
												v233 = orr_r(v187, v231);
												v234 = bic_r(v198, v233);
												v235 = any(&v234);
												if v235 {
													v279 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v234, v156);
													v280 = bsl_r(v234, v279, v186);
													(v185, v186, v187, v188) = (v234, v280, v233, v232);
													continue 'l33;
												} else {
													(v191, v192) = (v233, v232);
													break 'b38;
												}
											}
										} else {
											(v191, v192) = (v187, v188);
											break 'b38;
										}
									} else {
										(v191, v192) = (v187, v188);
										break 'b38;
									}
								}
								v193 = bic_r(v122, v191);
								v194 = bsl_r(v193, splat(if true { u32::MAX } else { 0 }), v192);
								v48 = v194;
								break 'b4;
							}
						} else {
							v48 = v121;
							break 'b4;
						}
					}
				}
			}
		} else {
			v46 = ib42fd7091ccf9b94(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v48 = v46;
			break 'b4;
		}
	}
	return v48;
}

