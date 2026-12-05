//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i2fd8296abf02129f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v11: u32;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v67: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v88: R<4>;
	let mut v89: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: bool;
	let mut v126: R<4>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v142: R<4>;
	let mut v143: bool;
	let mut v146: R<4>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v160: R<4>;
	let mut v147: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v179: R<2>;
	let mut v161: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v225: R<2>;
	let mut v229: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v23 = (l64(a0)[first(&v4) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = cat_w(a3, R([vdupq_n_u32(0); 2]));
				v31 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
				v33 = add64(shrv64(v29, and_r(lo::<2, 4>(v31), splat(63))), splat64(1u64 as u64));
				v34 = { let w0 = l64(v33); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
				v36 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v34)));
				v42 = sub64(v29, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v36, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v31), splat(63))));
				v43 = add_r(a2, v36);
				v44 = (18446744073709551614u64 as u32);
				v45 = add_r(v43, splat(v44 as u32));
				v46 = and_r(v45, splat(63u32 as u32));
				v49 = lo::<2, 4>(shrv64(v42, and_r(lo::<2, 4>(cat_w(v46, R([vdupq_n_u32(0); 2]))), splat(63))));
				v51 = add_r(R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v49);
				v53 = clt_r(v46, splat(32u32 as u32));
				v54 = bic_r(v4, v53);
				v57 = bsl_r(v54, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v45, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
				v59 = add_r(v57, splat(((18446744073709551615u64 as u32)) as u32));
				v61 = and_r((lo::<2, 4>(v42)), v59);
				v67 = lda_u64(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v51.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
				v72 = cne_r(and_r(ne64(and_r(v67, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v73 = and_r(v4, v72);
				v74 = bic_r(v4, v72);
				v75 = any(&v73);
				if v75 {
					v84 = iad643623778769b8(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v73, a0, add_r(a1, and_r((lo::<2, 4>(v67)), splat(v44 as u32))), v61);
					v85 = bsl_w(v73, v84, splat64(0u64 as u64));
					v88 = v85;
					break 'b6;
				} else {
					v88 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v89 = any(&v74);
			if v89 {
				'b13: {
					v93 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v74);
					v94 = i2438a872eb476190(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v74, a0, a1, a2, a3);
					v95 = bsl_r(v74, v94, splat(0u32 as u32));
					v99 = cne_r(and_r(ceq_r(v93, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v100 = and_r(v74, v99);
					v101 = bic_r(v74, v99);
					v102 = any(&v100);
					if v102 {
						'b16: {
							v107 = lda_u32(add64(a0, cat_w(v95, R([vdupq_n_u32(0); 2]))), v100);
							v108 = bsl_r(v100, v107, splat(0u32 as u32));
							v110 = bsl_w(v100, cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
							v114 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v100);
							v115 = bsl_r(v100, v114, splat(0u32 as u32));
							v119 = cne_r(and_r(ceq_r(v115, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v120 = and_r(v100, v119);
							v121 = bic_r(v100, v119);
							v122 = bsl_w(v120, v110, splat64(0u64 as u64));
							v123 = any(&v121);
							if v123 {
								'b19: {
									v137 = cne_r(and_r(ceq_r(v115, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
									v138 = and_r(v121, v137);
									v139 = bic_r(v121, v137);
									v142 = bsl_w(v138, sx64(v108), splat64(0u64 as u64));
									v143 = any(&v139);
									if v143 {
										'b21: {
											v153 = bsl_r(v139, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v115.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
											v156 = lda_u32(add64(a0, cat_w(v153, R([vdupq_n_u32(0); 2]))), v139);
											v157 = bsl_r(v139, v156, splat(0u32 as u32));
											if v143 {
												(v163, v164, v165, v166, v167, v168, v169, v170) = (v139, splat(0u32 as u32), v157, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32), splat(0u32 as u32), v9);
												'l20: loop {
													'b26: {
														v174 = cne_r(and_r(clt_r(v164, v165), splat(1)), splat((0i64 as i32) as u32));
														v175 = and_r(v163, v174);
														v176 = bic_r(v163, v174);
														v177 = any(&v175);
														if v177 {
															v185 = add_r(v164, R(core::array::from_fn(|r| vshlq_u32(sub_r(v165, v164).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
															v187 = bsl_r(v175, R(core::array::from_fn(|r| vshlq_u32(v185.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v166);
															v192 = lda_u32(add64(a0, cat_w(add_r(add_r(v153, v187), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v175);
															v194 = and_r(cle_r(v192, a3), splat(1));
															v195 = add_r(v185, splat(1u32 as u32));
															v197 = cne_r(v194, splat((0i64 as i32) as u32));
															v198 = and_r(v175, v197);
															v199 = bic_r(v175, v197);
															v201 = bsl_r(v199, v164, bsl_r(v198, v195, v167));
															v203 = bsl_r(v199, v185, bsl_r(v198, v165, v168));
															v204 = bsl_r(v175, v201, v164);
															v205 = bsl_r(v175, v203, v165);
															(v208, v209, v210, v211, v212) = (v204, v205, v187, v201, v203);
															break 'b26;
														} else {
															(v208, v209, v210, v211, v212) = (v164, v165, v166, v167, v168);
															break 'b26;
														}
													}
													v213 = bsl_r(v176, v208, v169);
													v214 = orr_r(v170, v176);
													v215 = bic_r(v163, v214);
													v216 = any(&v215);
													if v216 {
														(v163, v164, v165, v166, v167, v168, v169, v170) = (v215, v208, v209, v210, v211, v212, v213, v214);
														continue 'l20;
													} else {
														v179 = v213;
														break 'b21;
													}
												}
											} else {
												v179 = splat(0u32 as u32);
												break 'b21;
											}
										}
										if v143 {
											v225 = lda_u32(add64(a0, cat_w(add_r(add_r(v153, R(core::array::from_fn(|r| vshlq_u32(v179.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v139);
											v229 = bsl_w(v139, orr_r(shl64(cat_w(v225, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v110), v142);
											v160 = v229;
											break 'b19;
										} else {
											v160 = v142;
											break 'b19;
										}
									} else {
										v160 = v142;
										break 'b19;
									}
								}
								v161 = bsl_w(v121, v160, v122);
								v146 = v161;
								break 'b16;
							} else {
								v146 = v122;
								break 'b16;
							}
						}
						v147 = bsl_w(v100, v146, splat64(0u64 as u64));
						v126 = v147;
						break 'b13;
					} else {
						v126 = splat64(0u64 as u64);
						break 'b13;
					}
				}
				v129 = lda_u64(add64(a0, cat_w(v95, R([vdupq_n_u32(0); 2]))), v101);
				v131 = bsl_w(v74, bsl_w(v101, v129, v126), v88);
				v79 = v131;
				break 'b5;
			} else {
				v79 = v88;
				break 'b5;
			}
		} else {
			v77 = i9ea3b8bc3a96a8d1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v23, a1, a2, a3);
			v79 = v77;
			break 'b5;
		}
	}
	return v79;
}

/// `layer_kills`, called.
pub(super) unsafe fn i2fde4e34a04e5bd0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: i64;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v78: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v104: R<2>;
	'b5: {
		v3 = k;
		v12 = 0i64;
		v17 = (l64(a0)[first(&v3) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i21e7fc158c96466c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
			v25 = ceq_r(v23, splat(4294967295u32 as u32));
			v26 = and_r(v3, v25);
			v27 = bic_r(v3, v26);
			v28 = any(&v27);
			if v28 {
				v34 = add64(a0, splat64(16u64 as u64));
				v35 = lda_u64(v34, v27);
				v37 = lda_u32(add64(v35, splat64(8u64 as u64)), v27);
				v38 = add64(a0, splat64(8u64 as u64));
				v39 = lda_u64(v38, v27);
				v40 = i08d9859378a255db(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v39, 0u32, v23, splat(5u32 as u32), 0u64);
				v43 = add_r(v37, (lo::<2, 4>(v40)));
				v44 = lda_u64(v38, v27);
				v45 = i08d9859378a255db(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v27, v44, 0u32, v23, splat(3u32 as u32), 0u64);
				v48 = add_r(v43, (lo::<2, 4>(v45)));
				(v51, v52, v53, v54) = (v27, v43, v48, splat64(v12 as u64));
				'l6: loop {
					'b11: {
						v55 = any(&v51);
						if v55 {
							v63 = clt_r(v52, v53);
							v64 = and_r(v51, v63);
							v65 = any(&v64);
							if v65 {
								'b16: {
									v69 = R(core::array::from_fn(|r| vshlq_u32(add_r(v52, v53).0[r], vdupq_n_s32(-1))));
									v71 = lda_u64(add64(a0, splat64(72u64 as u64)), v64);
									v73 = ne64(v71, splat64(0u64 as u64));
									v74 = and_r(v64, v73);
									v75 = any(&v74);
									if v75 {
										{ let a = l64(v71); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v74); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b16;
									} else {
										break 'b16;
									}
								}
								v81 = lda_u64(v34, v64);
								v82 = i08d9859378a255db(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v64, v81, 0u32, v69, splat(1u32 as u32), 0u64);
								v84 = bsl_w(v64, v82, v54);
								v87 = clt_r((lo::<2, 4>(v84)), a2);
								v88 = and_r(v64, v87);
								v89 = bic_r(v64, v87);
								v91 = bsl_r(v88, add_r(v69, splat(1u32 as u32)), v52);
								v92 = bsl_r(v89, v69, v53);
								v93 = bic_r(v64, v26);
								(v51, v52, v53, v54) = (v93, v91, v92, v84);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b17: {
						v57 = clt_r(v52, v48);
						v58 = v57;
						v59 = and_r(v27, v58);
						v60 = any(&v59);
						if v60 {
							v95 = lda_u64(v34, v59);
							v96 = i08d9859378a255db(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v59, v95, 0u32, v52, splat(1u32 as u32), 0u64);
							v100 = bsl_r(v59, ceq_r((lo::<2, 4>(v96)), a2), v57);
							v103 = v100;
							break 'b17;
						} else {
							v103 = v57;
							break 'b17;
						}
					}
					v104 = bsl_r(v27, v103, splat(if false { u32::MAX } else { 0 }));
					v32 = v104;
					break 'b5;
				}
			} else {
				v32 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v30 = i4831fa2f42e61f88(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v17, a1, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `own_len`, called.
pub(super) unsafe fn i2fead3e76ef900ac(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v16 = v15;
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v16);
			v20 = lda_u64(add64(a0, splat64(8u64 as u64)), v17);
			v22 = lda_u32(add64(v20, splat64(4u64 as u64)), v17);
			v23 = any(&v18);
			if v23 {
				v29 = lda_u64(a0, v18);
				v31 = lda_u32(add64(a0, splat64(16u64 as u64)), v18);
				v36 = lda_u32(add64(v29, cat_w(add_r(add_r(v31, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
				v37 = bsl_r(v18, v36, v22);
				v27 = v37;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = i06192742d3c87aba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `runs_row_digest`, called.
pub(super) unsafe fn i2ff52d749742c5f2(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v13: R<4>;
	let mut v14: u32;
	let mut v20: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: bool;
	let mut v21: R<4>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, splat64(a0 as u64), a1, splat(v14 as u32));
				v17 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `ow_same`, called.
pub(super) unsafe fn i30078840f1cf5fc7(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v63: R<2>;
	'b4: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2) & 7] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, a4);
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v48 = add64(a3, mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v49 = lda_u32(v48, v42);
							v50 = ifac5efdcfd442140(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a1, v49);
							v51 = lda_u32(v48, v42);
							v52 = ifac5efdcfd442140(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a2, v51);
							v54 = ne64(v50, v52);
							v55 = and_r(v42, v54);
							v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v31);
							v57 = orr_r(v32, v55);
							v58 = bic_r(v42, v57);
							v59 = any(&v58);
							if v59 {
								v63 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v58, v63, v56, v57);
								continue 'l3;
							} else {
								(v35, v36) = (v57, v56);
								break 'b9;
							}
						} else {
							(v35, v36) = (v32, v31);
							break 'b9;
						}
					} else {
						(v35, v36) = (v32, v31);
						break 'b9;
					}
				}
				v37 = bic_r(v2, v35);
				v38 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = i51af2b325c421b9f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `rl_cell`, called.
pub(super) unsafe fn i3063e2696ffa3d56(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<4>;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: u64;
	let mut v48: R<4>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	let mut v96: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = ie2ceaedc25d7e5f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i15b0aec17bb431b2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, a3, a4);
			v27 = fla((cx.fp as u64).wrapping_add(15616), 80);
			i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, v26);
			v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v23, 80);
			v31 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v27, a4, v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					(v43, v44) = (0u32, splat64(v10 as u64));
					'l9: loop {
						v45 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v47 = ((v43 as u64)).wrapping_mul(8u64);
						v48 = add64(v45, splat64(v47 as u64));
						v49 = 11u32.wrapping_add(v43);
						v50 = i15b0aec17bb431b2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, a3, a4);
						v51 = fla((cx.fp as u64).wrapping_add(15616), 80);
						i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, v50);
						v53 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v36, 80);
						v55 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, v51, a4, splat(v49 as u32));
						v56 = bsl_w(v36, v55, v44);
						{ let i = words2(iota(0)); stj_u64(v36, v56, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v37 {
							v79 = v43.wrapping_add(1u32);
							if v37 {
								if ((v79 < 4u32)) {
									(v43, v44) = (v79, v56);
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v65 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v36, v62), 1);
			v66 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v67 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v68 = i06de40b13737b4e2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v36, splat64(a0 as u64), v65, v66, v67);
			v70 = ceq_r(v68, R([vdupq_n_u32(0); 2]));
			v71 = and_r(v36, v70);
			v72 = bsl_w(v71, splat64((0i64 as i64) as u64), v35);
			v73 = orr_r(v34, v71);
			v74 = bic_r(v36, v73);
			v75 = any(&v74);
			if v75 {
				v87 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v88 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v74, a0, v87);
				v89 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v90 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v94 = lda_u32(add64(v88, cat_w(add_r(v90, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
				v96 = bsl_w(v74, cat_w(v94, R([vdupq_n_u32(0); 2])), v72);
				v41 = v96;
				break 'b8;
			} else {
				v41 = v72;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `consolidate_seal`'s chunk of every lane.
pub(super) unsafe fn i308bcfb8b46ce7c1(cx: Cx) {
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
	i9900c08516b7d43a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_wave`, called.
pub(super) unsafe fn i30a9eb8ad52494b1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v1 = k;
		v6 = (l64(a0)[first(&v1) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v18 = lda_u32(add64(a0, cat_w(add_r(v13, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v1);
			v22 = lda_u32(add64(a0, cat_w(add_r(v18, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v26 = v22;
			break 'b3;
		} else {
			v24 = if044ac8f2b96b7b8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `replace_rows_replace_items_inner`, called.
pub(super) unsafe fn i30dcb9d436fb5735(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i30e70c6890259ad1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v61: u64;
	let mut v70: R<4>;
	let mut v80: R<4>;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v89: u32;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v107: R<4>;
	let mut v99: R<4>;
	let mut v108: R<4>;
	let mut v111: R<4>;
	let mut v121: R<4>;
	let mut v116: u32;
	let mut v119: u32;
	let mut v124: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v122: R<4>;
	let mut v138: u32;
	let mut v140: u32;
	let mut v145: u32;
	let mut v147: i32;
	let mut v148: u32;
	let mut v149: bool;
	let mut v151: u32;
	let mut v133: u32;
	let mut v153: u32;
	let mut v157: u32;
	let mut v155: u32;
	let mut v134: bool;
	let mut v175: u32;
	let mut v179: R<4>;
	let mut v159: u32;
	let mut v163: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v165: u32;
	let mut v166: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v22 = (a3 as u64);
		v24 = (((a2 & 63u32)) as u64);
		v27 = (v22.wrapping_shr(v24 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v29 = 63u32.wrapping_sub(((v27 as u32)));
		v35 = v22.wrapping_sub(1u64.wrapping_shl(((((v29 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v24 as u32));
		v36 = a2.wrapping_add(v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = v36.wrapping_add(v37);
		v39 = (v38 & 63u32);
		v42 = (v35.wrapping_shr(((v39 as u64)) as u32) as u32);
		v44 = v29.wrapping_shl(2u32 as u32).wrapping_add(v42);
		if ((v39 < 32u32)) {
			v48 = 1u32.wrapping_shl(((v38 & 31u32)) as u32);
			v51 = v48;
			break 'b3;
		} else {
			v51 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v53 = v51.wrapping_add(((18446744073709551615u64 as u32)));
		v55 = (((v35 as u32)) & v53);
		v61 = (((a0.wrapping_add(((a1.wrapping_add(v44.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v61 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v70 = i89f6d1db711224bf(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, splat(a1.wrapping_add(((((v61 as u32)) & v37))) as u32), splat(v55 as u32));
			v80 = v70;
			break 'b6;
		} else {
			'b11: {
				v74 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v75 = iafcad3172f383bf4(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, splat(a1 as u32), splat(a2 as u32), splat(a3 as u32));
				if ((((((v74 == 4u32)) as i32)) != (0i64 as i32))) {
					'b12: {
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v75), 1);
						v85 = cat_w(v84, R([vdupq_n_u32(0); 2]));
						v89 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((((v89 == 0u32)) as i32)) != (0i64 as i32))) {
							v107 = v85;
							break 'b12;
						} else {
							'b15: {
								if ((((((v89 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
									v111 = sx64(v84);
									v121 = v111;
									break 'b15;
								} else {
									v116 = a1.wrapping_add((((((v89 as i32)) as u32)).wrapping_shl(3u32 as u32)));
									v119 = (((a0.wrapping_add(((v116 as u64))) as u64)) as *const u32).read_unaligned();
									(v124, v125, v126, v127, v128) = (0u32, v119, v10, v10, v10);
									'l16: loop {
										'b21: {
											if ((((((v124 < v125)) as i32)) != (0i64 as i32))) {
												'b22: {
													v138 = v124.wrapping_add(v125.wrapping_sub(v124).wrapping_shr(1u32 as u32));
													v140 = if any(&v4) { v138.wrapping_shl(3u32 as u32) } else { v126 };
													v145 = (((a0.wrapping_add(((v116.wrapping_add(v140).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v147 = (((v145 <= a3)) as i32);
													v148 = v138.wrapping_add(1u32);
													v149 = (v147 != (0i64 as i32));
													if v149 {
														v153 = if any(&v4) { v148 } else { v127 };
														v157 = v153;
														break 'b22;
													} else {
														v155 = if any(&v4) { v124 } else { v127 };
														v157 = v155;
														break 'b22;
													}
												}
												'b27: {
													if v149 {
														v159 = if any(&v4) { v125 } else { v128 };
														v163 = v159;
														break 'b27;
													} else {
														v161 = if any(&v4) { v138 } else { v128 };
														v163 = v161;
														break 'b27;
													}
												}
												v164 = if any(&v4) { v157 } else { v124 };
												v165 = if any(&v4) { v163 } else { v125 };
												v166 = any(&v4);
												if v166 {
													(v124, v125, v126, v127, v128) = (v164, v165, v140, v157, v163);
													continue 'l16;
												} else {
													v133 = 0u32;
													break 'b21;
												}
											} else {
												v151 = if any(&v4) { v124 } else { 0u32 };
												v133 = v151;
												break 'b21;
											}
										}
										v134 = any(&v4);
										if v134 {
											v175 = (((a0.wrapping_add(((v116.wrapping_add(v133.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											v179 = bsl_w(v4, orr_r(splat64((((v175 as u64)).wrapping_shl(32u64 as u32)) as u64), v85), splat64(0u64 as u64));
											v121 = v179;
											break 'b15;
										} else {
											v121 = splat64(0u64 as u64);
											break 'b15;
										}
									}
								}
							}
							v122 = bsl_w(v4, v121, splat64(0u64 as u64));
							v107 = v122;
							break 'b12;
						}
					}
					v108 = bsl_w(v4, v107, splat64(0u64 as u64));
					v98 = v108;
					break 'b11;
				} else {
					v96 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v75), 1);
					v98 = v96;
					break 'b11;
				}
			}
			v99 = bsl_w(v4, v98, splat64(0u64 as u64));
			v80 = v99;
			break 'b6;
		}
	}
	return v80;
}

/// `k0_args`, called.
pub(super) unsafe fn i312052868eb055de(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v51: i64;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: i64;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(32u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = i1f166da73e10b0c5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v11 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i3df88aaf9c62f341(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, splat64(a0 as u64), v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v52 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							i384853c7ee1ca2bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, splat64(a1 as u64), 2u32, splat64(v51 as u64), v52, v53, v54, v57, cat_w(v24, R([vdupq_n_u32(0); 2])));
							v60 = i0af8947d3c847181(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, splat64(a0 as u64), splat64(a1 as u64), v24, splat64(a5 as u64));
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
						v74 = i81ce4490118f28e3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, splat64(a0 as u64), a4, v24);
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

/// `consolidate_ranges`'s chunk of every lane.
pub(super) unsafe fn i312a8b37889e4796(cx: Cx) {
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
	i175b121d73bff77c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_given`, called.
pub(super) unsafe fn i316a89f623e60fa9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v27: i64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: u32;
	let mut v54: u32;
	let mut v61: u32;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: u64;
	let mut v73: u32;
	let mut v80: u32;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v100: u32;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	'b3: {
		v4 = k;
		v11 = 0u32;
		v27 = 0i64;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = add_r(a2, splat(4u32 as u32));
		v39 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v4, v36), 1);
		v40 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v29, v39);
		v41 = ceq_r(v40, splat(4294967295u32 as u32));
		v42 = v41;
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			v47 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v54 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v47.wrapping_mul(v35).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v61 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v54).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v63 = bsl_r(v43, cne_r(splat(v61 as u32), v40), v41);
			v66 = v63;
			break 'b3;
		} else {
			v66 = v41;
			break 'b3;
		}
	}
	'b6: {
		v67 = v66;
		v68 = bic_r(v4, v67);
		v69 = any(&v68);
		if v69 {
			v71 = a0.wrapping_add(208u64);
			v73 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v80 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v73.wrapping_mul(v35).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v81 = ifa2e07f377e6328b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, v71, v80);
			v83 = bsl_r(v68, splat(if ((!v81)) { u32::MAX } else { 0 }), v66);
			v86 = v83;
			break 'b6;
		} else {
			v86 = v66;
			break 'b6;
		}
	}
	'b11: {
		v87 = v86;
		v88 = and_r(v4, v87);
		v89 = bic_r(v4, v88);
		v90 = any(&v89);
		if v90 {
			v95 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32))));
			v98 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v89, v95), 1);
			v100 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v100.wrapping_mul(v35).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v109 = ceq_r(v98, splat(4294967295u32 as u32));
			v110 = and_r(v89, v109);
			v111 = orr_r(v88, v110);
			v112 = bic_r(v89, v111);
			v113 = any(&v112);
			if v113 {
				(v120, v121, v122, v123, v124, v125, v126) = (v112, splat(0u32 as u32), splat(v11 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v111, splat64(v27 as u64));
				'l12: loop {
					'b17: {
						v127 = any(&v120);
						if v127 {
							v134 = add_r(a2, splat(8u32 as u32));
							v137 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v120, v134), 1);
							v138 = bsl_r(v120, v137, v122);
							v140 = clt_r(v121, v138);
							v141 = and_r(v120, v140);
							v142 = any(&v141);
							if v142 {
								'b20: {
									v149 = bsl_r(v141, add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v121)))), v123);
									v152 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v141, v149), 1);
									v153 = ceq_r(v152, splat(3u32 as u32));
									v154 = v153;
									v155 = and_r(v141, v154);
									v156 = any(&v155);
									if v156 {
										v159 = i97039986a6bf0a4c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v155, a0, v29, v40, v98, v107, v121);
										v160 = add_r(v149, splat(4u32 as u32));
										v163 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v155, v160), 1);
										v166 = i97039986a6bf0a4c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v155, a0, v29, v40, v98, v107, and_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v168 = bsl_r(v155, ne64(v159, v166), v153);
										v171 = v168;
										break 'b20;
									} else {
										v171 = v153;
										break 'b20;
									}
								}
								'b25: {
									v172 = v171;
									v173 = and_r(v141, v172);
									v174 = bsl_r(v173, splat(if false { u32::MAX } else { 0 }), v124);
									v175 = orr_r(v125, v173);
									v176 = bic_r(v141, v175);
									v177 = any(&v176);
									if v177 {
										'b26: {
											v179 = ceq_r(v152, splat(4u32 as u32));
											v181 = orr_r(v179, ceq_r(v152, splat(5u32 as u32)));
											v182 = v181;
											v183 = and_r(v176, v182);
											v184 = any(&v183);
											if v184 {
												v193 = i97039986a6bf0a4c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v183, a0, v29, v40, v98, v107, v121);
												v194 = add_r(v149, splat(8u32 as u32));
												v197 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v183, v194), 1);
												v198 = cat_w(v197, R([vdupq_n_u32(0); 2]));
												v199 = add_r(v149, splat(12u32 as u32));
												v202 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v183, v199), 1);
												v207 = bsl_w(v183, orr_r(v198, shl64(cat_w(v202, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v126);
												v209 = bsl_r(v183, ne64(v193, v207), v181);
												(v212, v213) = (v209, v207);
												break 'b26;
											} else {
												(v212, v213) = (v181, v126);
												break 'b26;
											}
										}
										v214 = v212;
										v215 = and_r(v176, v214);
										v216 = bsl_r(v215, splat(if false { u32::MAX } else { 0 }), v174);
										v217 = orr_r(v175, v215);
										(v187, v188, v189) = (v217, v216, v213);
										break 'b25;
									} else {
										(v187, v188, v189) = (v175, v174, v126);
										break 'b25;
									}
								}
								v190 = bic_r(v141, v187);
								v191 = any(&v190);
								if v191 {
									v220 = bsl_r(v190, add_r(v121, splat(1u32 as u32)), v121);
									(v120, v121, v122, v123, v124, v125, v126) = (v190, v220, v138, v149, v188, v187, v189);
									continue 'l12;
								} else {
									(v129, v130) = (v187, v188);
									break 'b17;
								}
							} else {
								(v129, v130) = (v125, v124);
								break 'b17;
							}
						} else {
							(v129, v130) = (v125, v124);
							break 'b17;
						}
					}
					v131 = bic_r(v112, v129);
					v132 = bsl_r(v131, splat(if true { u32::MAX } else { 0 }), v130);
					v116 = v132;
					break 'b11;
				}
			} else {
				v116 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v116 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v116;
}

/// `clif_f16_get`, called.
#[inline(never)]
pub(super) unsafe fn i31cfab6445835d6e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v41: R<4>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = ibf19862febecc379(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v14, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		if ((v13 >= 8u32)) {
			v19 = (!0u64);
			v26 = v19;
			break 'b3;
		} else {
			v24 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v29 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = ic77a293e1a44091f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `merge_encwords_items`'s chunk of every lane.
pub(super) unsafe fn i3202c359e3b34484(cx: Cx) {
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
	iafb32023962adef3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cache_find`, called.
pub(super) unsafe fn i3251b7ab7f80987a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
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
			v32 = i9f249a47b5000a1b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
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
						v55 = i0a72cb8b1571c115(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, splat64(a3 as u64));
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

/// `phase_freeze`, called.
pub(super) unsafe fn i326deaea765e960a(cx: Cx, k: R<2>, a0: R<4>, a1: u64) {
	let mut v4: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<4>;
	let mut v30: u64;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v35: u32;
	let mut v37: u64;
	let mut v41: u64;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v55: u64;
	let mut v59: u64;
	'b3: {
		v4 = k;
		v10 = a1.wrapping_add(336u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = (v11 as u32);
		v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v4);
		v16 = lda_u8(add64(v14, splat64(48u64 as u64)), v4);
		v17 = v16;
		v18 = fla((cx.fp as u64).wrapping_add(6912), 216);
		v19 = (l64(a0)[first(&v4) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a0);
			v26 = fla((cx.fp as u64).wrapping_add(37376), 216);
			cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(37376), &v4, 216);
			break 'b3;
		} else {
			i1a42f256945a62e0(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, v19);
			v30 = (cx.fp as u64).wrapping_add(37376);
			cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 216), [(v30 as u64); 8], &v4, 216);
			break 'b3;
		}
	}
	'b6: {
		v33 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
		v34 = (words2(v17)[first(&v4) & 7] as u32);
		v35 = (((cx.fp as u64).wrapping_add(6912).wrapping_add(first(&v4) as u64 * 216)) as *const u32).read_unaligned();
		ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, v12, v34, v35);
		v37 = (((v10 as u64)) as *const u64).read_unaligned();
		v41 = a1.wrapping_add((((((v37 as u32)).wrapping_add(12u32)) as u64)));
		v42 = fla((cx.fp as u64).wrapping_add(13824), 240);
		if v23 {
			i258e3e056a67b312(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a0, splat64(a1 as u64));
			v45 = fla((cx.fp as u64).wrapping_add(38912), 240);
			cpyb((cx.fp as u64).wrapping_add(13824), (cx.fp as u64).wrapping_add(38912), &v4, 240);
			break 'b6;
		} else {
			ib58f5c8bfff4796d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, v19, a1);
			v49 = (cx.fp as u64).wrapping_add(38912);
			cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 240), [(v49 as u64); 8], &v4, 240);
			break 'b6;
		}
	}
	v52 = i2fead3e76ef900ac(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, v42);
	(((v41 as u64)) as *mut u32).write_unaligned((words2(v52)[last(&v4)] as u32));
	v55 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, ((v55 as u32)), 0u32, 0u32);
	v59 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, ((v59 as u32)), 0u32, 0u32);
	return ;
}

/// `own_bloom_hash`, called.
pub(super) unsafe fn i32721be9678f3df8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v35: R<4>;
	let mut v43: bool;
	let mut v37: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v45: R<4>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v69: R<2>;
	'b4: {
		v2 = k;
		v10 = 0u32;
		v16 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
		v17 = add_r(v16, splat(4u32 as u32));
		v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v17), 1);
		v21 = add_r(v16, splat(8u32 as u32));
		v22 = add_r(v21, splat(0u32 as u32));
		v25 = ld_u8((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v22), 1);
		v27 = i5bba8843f1da186f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v25);
		v29 = cgt_r(v20, splat(1u32 as u32));
		v30 = and_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			(v39, v40, v41, v42) = (v30, splat(0u32 as u32), splat64(2611923443488327891u64 as u64), splat(v10 as u32));
			'l3: loop {
				'b9: {
					v43 = any(&v39);
					if v43 {
						v51 = clt_r(v40, v20);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							v56 = add_r(v21, v40);
							v59 = ld_u8((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v52, v56), 1);
							v61 = bsl_r(v52, v59, v42);
							v62 = i5bba8843f1da186f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v52, a0, a3, v61);
							v64 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v52, 0u64, 0u32, v41, v62);
							v65 = bsl_w(v52, v64, v41);
							if v53 {
								v69 = bsl_r(v52, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42) = (v52, v69, v65, v61);
								continue 'l3;
							} else {
								v45 = v65;
								break 'b9;
							}
						} else {
							v45 = v41;
							break 'b9;
						}
					} else {
						v45 = v41;
						break 'b9;
					}
				}
				v46 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v30, 0u64, 0u32, v45, 24301u64);
				v48 = bsl_w(v30, v46, v27);
				v35 = v48;
				break 'b4;
			}
		} else {
			v35 = v27;
			break 'b4;
		}
	}
	v37 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v35);
	return v37;
}

/// `enc_dict_limit`, called.
pub(super) unsafe fn i32cb66a980da3e0c(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v4: R<2>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u64;
	let mut v24: bool;
	let mut v45: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v40: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v56: bool;
	let mut v53: bool;
	let mut v60: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v82: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v69: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v89: u32;
	let mut v74: u64;
	let mut v78: u64;
	let mut v76: u64;
	let mut v79: u64;
	'b3: {
		v4 = k;
		v7 = 0u64;
		v9 = 0u32;
		v15 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v17 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v15 {
			v26 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v24 = (v17 < 32u32);
				if v24 {
					v45 = v17;
					break 'b6;
				} else {
					v45 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v45)) {
				(v28, v29, v30, v31, v32, v33) = (1u32, v7, v7, 0u64, v7, v9);
				'l9: loop {
					'b12: {
						v34 = (v19 as u64);
						v35 = (v28 as u64);
						v40 = if any(&v4) { v34.wrapping_mul(v35).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64) } else { v29 };
						if ((v40 >= v21)) {
							(v50, v51, v52) = (v30, v31, v32);
							break 'b12;
						} else {
							v56 = any(&v4);
							if v56 {
								'b21: {
									v60 = v21.wrapping_sub(v40).wrapping_sub(1u64).wrapping_mul(64u64);
									v62 = v60.checked_div(((v17 as u64))).unwrap_or(0);
									v63 = 1u64.wrapping_shl(v35 as u32);
									if ((v63 < v62)) {
										v67 = if any(&v4) { v63 } else { v30 };
										v71 = v67;
										break 'b21;
									} else {
										v69 = if any(&v4) { v62 } else { v30 };
										v71 = v69;
										break 'b21;
									}
								}
								'b27: {
									if ((v71 > v31)) {
										v74 = if any(&v4) { v71 } else { v32 };
										v78 = v74;
										break 'b27;
									} else {
										v76 = if any(&v4) { v31 } else { v32 };
										v78 = v76;
										break 'b27;
									}
								}
								v79 = if any(&v4) { v78 } else { v31 };
								(v50, v51, v52) = (v71, v79, v78);
								break 'b12;
							} else {
								(v50, v51, v52) = (v30, v31, v32);
								break 'b12;
							}
						}
					}
					v53 = any(&v4);
					if v53 {
						v82 = if any(&v4) { v28.wrapping_add(1u32) } else { v28 };
						if v53 {
							'b26: {
								if v24 {
									v87 = if any(&v4) { v17 } else { v33 };
									v91 = v87;
									break 'b26;
								} else {
									v89 = if any(&v4) { 32u32 } else { v33 };
									v91 = v89;
									break 'b26;
								}
							}
							if ((v82 < v91)) {
								(v28, v29, v30, v31, v32, v33) = (v82, v40, v50, v51, v52, v91);
								continue 'l9;
							} else {
								v26 = v51;
								break 'b3;
							}
						} else {
							v26 = v51;
							break 'b3;
						}
					} else {
						v26 = v51;
						break 'b3;
					}
				}
			} else {
				v26 = 0u64;
				break 'b3;
			}
		}
	}
	return v26;
}

/// `wave_head_header`'s chunk of every lane.
pub(super) unsafe fn i32dbcc8c782bf73c(cx: Cx) {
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
	i079614abdd9b3163(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_count_items_n`, called.
pub(super) unsafe fn i32e3ffccc2c0c332(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: R<4>;
	let mut v26: R<2>;
	v1 = k;
	v6 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v7 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
	v9 = fla((cx.fp as u64).wrapping_add(45056), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(45056), &v1, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v1, 208);
	v12 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v13 = a1.wrapping_add(4u64);
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v15 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
	v16 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v17 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v18 = fla((cx.fp as u64).wrapping_add(22784), 64);
	if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
	v20 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(28672), &v1, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v1, 64);
	v23 = (((v13 as u64)) as *const u32).read_unaligned();
	v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v23);
	v25 = fla((cx.fp as u64).wrapping_add(20748), 64);
	v26 = ld_u32(((cx.fp as u64).wrapping_add(20748)) as *const u8, iota(0), 64);
	return v26;
}

/// `wave_head_count_items`'s chunk of every lane.
pub(super) unsafe fn i33229cd6f31501d1(cx: Cx) {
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
	i3e50b9dd558aea18(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_semi_count_items_inner`, called.
pub(super) unsafe fn i33333c0beb39d348(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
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
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v58) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_pscan`, called.
pub(super) unsafe fn i333c8f2a6f026111(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: u32, a4: u64, a5: u64) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v27: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v61: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v111: R<4>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v100: R<2>;
	v3 = k;
	v11 = 0u32;
	v17 = lda_u64(a0, v3);
	v19 = lda_u32(add64(v17, splat64(0u64 as u64)), v3);
	(v21, v22, v23, v24) = (v3, splat(0u32 as u32), splat(v11 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v25 = any(&v21);
			if v25 {
				v35 = clt_r(v22, v19);
				v36 = and_r(v21, v35);
				v37 = any(&v36);
				if v37 {
					'b13: {
						v40 = add_r(v22, a2);
						v42 = clt_r(v40, v19);
						v43 = and_r(v36, v42);
						v44 = bic_r(v36, v42);
						v45 = lda_u64(a0, v43);
						v47 = lda_u32(add64(a0, splat64(52u64 as u64)), v43);
						v48 = mul_r(splat(4u32 as u32), v40);
						v52 = lda_u32(add64(v45, cat_w(add_r(v47, v48), R([vdupq_n_u32(0); 2]))), v43);
						v54 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, v52, v23));
						v55 = fla((cx.fp as u64).wrapping_add(4608), 8);
						v56 = fla((cx.fp as u64).wrapping_add(4864), 8);
						i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v36, v54, a2, a3, a4);
						v58 = fla((cx.fp as u64).wrapping_add(8704), 8);
						cpyb((cx.fp as u64).wrapping_add(4864), (cx.fp as u64).wrapping_add(8704), &v36, 8);
						cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(4864), &v36, 8);
						v61 = any(&v43);
						if v61 {
							'b14: {
								v65 = cne_r(v54, splat(0u32 as u32));
								v66 = and_r(v43, v65);
								v67 = any(&v66);
								if v67 {
									v75 = lda_u64(a0, v66);
									v77 = lda_u32(add64(a0, splat64(56u64 as u64)), v66);
									v78 = ld_u32(((cx.fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
									sta_u32(add64(v75, cat_w(add_r(v77, mul_r(splat(4u32 as u32), add_r(v24, v78))), R([vdupq_n_u32(0); 2]))), v66, v40);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v87 = lda_u64(a0, v43);
							v89 = lda_u32(add64(a0, splat64(24u64 as u64)), v43);
							v92 = add64(v87, cat_w(add_r(v89, v48), R([vdupq_n_u32(0); 2])));
							v93 = ld_u32(((cx.fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
							sta_u32(v92, v43, sub_r(add_r(add_r(v24, v93), v54), splat(1u32 as u32)));
							break 'b13;
						} else {
							break 'b13;
						}
					}
					v70 = fla((cx.fp as u64).wrapping_add(4612), 8);
					v71 = ld_u32(((cx.fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
					v73 = bsl_r(v36, add_r(v24, v71), v24);
					if v37 {
						v100 = bsl_r(v36, add_r(v22, splat(a3 as u32)), v22);
						(v21, v22, v23, v24) = (v36, v100, v54, v73);
						continue 'l1;
					} else {
						v27 = v73;
						break 'b6;
					}
				} else {
					v27 = v24;
					break 'b6;
				}
			} else {
				v27 = v24;
				break 'b6;
			}
		}
		v29 = cne_r(a2, splat(0u32 as u32));
		v30 = and_r(v3, v29);
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			v103 = lda_u64(a0, v31);
			v105 = lda_u32(add64(a0, splat64(56u64 as u64)), v31);
			sta_u32(add64(v103, cat_w(add_r(v105, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2]))), v31, v19);
			v111 = lda_u64(a0, v31);
			sta_u32(add64(v111, splat64(20u64 as u64)), v31, v27);
			v115 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v116 = (v115 as u32);
			v117 = (words2(v27)[first(&v31) & 7] as u32);
			v118 = i8675419a723ff5e1(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a1, a5, 1u32, v116, v117);
			return ;
		} else {
			return ;
		}
	}
}

/// `seq_line`, called.
pub(super) unsafe fn i3356a902cba1bfbd(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32) {
	let mut v2: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	'b3: {
		v2 = k;
		v21 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v32 = fla((cx.fp as u64).wrapping_add(4096), 32);
		v34 = clt_r(a1, splat(v21 as u32));
		v35 = bic_r(v2, v34);
		v38 = clt_r(a1, splat(v21.wrapping_add(v23) as u32));
		v39 = bic_r(v35, v38);
		{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v35, bsl_r(v39, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(4100), 32);
		{ let i = words2(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v45 = fla((cx.fp as u64).wrapping_add(4104), 32);
		{ let i = words2(iota(0)); stj_u32(v2, splat(a2 as u32), |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(4108), 32);
		v48 = any(&v35);
		if v48 {
			v50 = sub_r(a1, splat(v21 as u32));
			v53 = bsl_r(v35, bsl_r(v39, sub_r(v50, splat(v23 as u32)), v50), splat(0u32 as u32));
			v56 = v53;
			break 'b3;
		} else {
			v56 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words2(iota(0)); stj_u32(v2, v56, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v58 = fla((cx.fp as u64).wrapping_add(4112), 32);
		v59 = (v25 == 2u32);
		if v59 {
			v61 = a3.wrapping_shl(12u32 as u32);
			v64 = v61;
			break 'b6;
		} else {
			v64 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		{ let i = words2(iota(0)); stj_u32(v2, splat(v64 as u32), |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v66 = fla((cx.fp as u64).wrapping_add(4116), 32);
		if v59 {
			v68 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
			v69 = sub_r(splat(v27 as u32), v68);
			v71 = clt_r(splat(4096u32 as u32), v69);
			v72 = bic_r(v2, v71);
			v73 = bsl_r(v72, v69, splat(4096u32 as u32));
			v76 = v73;
			break 'b9;
		} else {
			v76 = splat(v27 as u32);
			break 'b9;
		}
	}
	{ let i = words2(iota(0)); stj_u32(v2, v76, |j| (((cx.fp as u64).wrapping_add(4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v78 = fla((cx.fp as u64).wrapping_add(4120), 32);
	v79 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
	v80 = R(core::array::from_fn(|r| vshlq_u32(v79.0[r], vdupq_n_s32(-7))));
	{ let i = words2(iota(0)); stj_u32(v2, add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v31 as u32)), v80), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v88 = fla((cx.fp as u64).wrapping_add(4124), 32);
	{ let i = words2(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v90 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 32);
	return ;
}

/// `k0_atom`, called.
pub(super) unsafe fn i33c22d9ce30491e8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>, a6: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: i64;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	'b5: {
		v0 = k;
		v13 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v14 = i5faf23cce09edfad(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v13, splat64(a6 as u64));
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
				v23 = cat_w(a2, R([vdupq_n_u32(0); 2]));
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
				i422294462bb1b3a2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, v22, v23, v24, v25, a4, v26);
				v28 = i6c274593543dbdda(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = i312052868eb055de(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, a2, a3, v28, a6);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

/// `merge_stats`'s chunk of every lane.
pub(super) unsafe fn i33c8623c001dabec(cx: Cx) {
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
	i5a75b01dc165cf25(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `semi_key`, called.
pub(super) unsafe fn i33dbcdedf10fb96c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v2 = k;
		v11 = i6b5911d3cbfc5ca2(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i6b5911d3cbfc5ca2(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v14, a0, a1, a2, false, a3, a4);
			v18 = v17;
			v19 = bic_r(v14, v18);
			v21 = bsl_r(v14, bsl_r(v19, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat((1i64 as i32) as u32);
			break 'b3;
		}
	}
	return v24;
}

/// `src_written`, called.
pub(super) unsafe fn i3489518aeed1b854(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v33: bool;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v35: R<2>;
	let mut v51: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v68: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v72: R<2>;
	let mut v79: bool;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v81: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v106: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	'b4: {
		v6 = k;
		v9 = 0u32;
		v18 = (l64(a0)[first(&v6) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v6, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v6, splat(0u32 as u32), splat(v9 as u32), splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = add64(a0, splat64(184u64 as u64));
						v42 = lda_u64(v41, v29);
						v44 = lda_u32(add64(v42, splat64(24u64 as u64)), v29);
						v46 = clt_r(v30, v44);
						v47 = and_r(v29, v46);
						v48 = any(&v47);
						if v48 {
							v51 = lda_u64(v41, v47);
							v56 = lda_u32(add64(v51, cat_w(add_r(splat(64u32 as u32), mul_r(v30, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v47);
							v57 = bsl_r(v47, v56, v31);
							v58 = ceq_r(v57, splat(8u32 as u32));
							v60 = orr_r(v58, ceq_r(v57, splat(16u32 as u32)));
							v62 = orr_r(v60, ceq_r(v57, splat(32u32 as u32)));
							v68 = bsl_r(v47, and_r(v32, orr_r(v62, ceq_r(and_r(v57, splat(((!6u32)) as u32)), splat(1u32 as u32)))), v32);
							if v48 {
								v72 = bsl_r(v47, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v47, v72, v57, v68);
								continue 'l3;
							} else {
								v35 = v68;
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
				v36 = add64(a0, splat64(184u64 as u64));
				v37 = lda_u64(v36, v6);
				v39 = lda_u32(add64(v37, splat64(12u64 as u64)), v6);
				(v75, v76, v77, v78) = (v6, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(v9 as u32));
				'l12: loop {
					'b17: {
						v79 = any(&v75);
						if v79 {
							v92 = lda_u64(v36, v75);
							v94 = lda_u32(add64(v92, splat64(24u64 as u64)), v75);
							v96 = clt_r(v76, v94);
							v97 = and_r(v75, v96);
							v98 = any(&v97);
							if v98 {
								'b22: {
									v101 = v77;
									v102 = bic_r(v97, v101);
									v103 = any(&v102);
									if v103 {
										v106 = lda_u64(v36, v102);
										v111 = lda_u32(add64(v106, cat_w(add_r(splat(64u32 as u32), mul_r(v76, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v102);
										v112 = bsl_r(v102, v111, v78);
										v114 = bsl_r(v102, ceq_r(v112, splat(32u32 as u32)), v77);
										(v117, v118) = (v114, v112);
										break 'b22;
									} else {
										(v117, v118) = (v77, v78);
										break 'b22;
									}
								}
								v119 = bsl_r(v97, v117, v77);
								if v98 {
									v122 = bsl_r(v97, add_r(v76, splat(1u32 as u32)), v76);
									(v75, v76, v77, v78) = (v97, v122, v119, v118);
									continue 'l12;
								} else {
									v81 = v119;
									break 'b17;
								}
							} else {
								v81 = v77;
								break 'b17;
							}
						} else {
							v81 = v77;
							break 'b17;
						}
					}
					v83 = and_r(v35, cle_r(v39, splat(3u32 as u32)));
					v87 = and_r(v83, ceq_r(and_r(ceq_r(v39, splat(2u32 as u32)), v81), R([vdupq_n_u32(0); 2])));
					v88 = v87;
					v89 = and_r(v6, v88);
					v90 = any(&v89);
					if v90 {
						v125 = lda_u64(v36, v89);
						v127 = lda_u32(add64(v125, splat64(0u64 as u64)), v89);
						v129 = bsl_r(v89, cle_r(v127, splat(16u32 as u32)), v87);
						v27 = v129;
						break 'b4;
					} else {
						v27 = v87;
						break 'b4;
					}
				}
			}
		} else {
			v25 = i348dd44e89e8ae42(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v18);
			v27 = splat(if v25 { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v27;
}

/// `src_written`, called.
pub(super) unsafe fn i348dd44e89e8ae42(cx: Cx, k: R<2>, a0: u64) -> bool {
	let mut v6: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v42: bool;
	let mut v69: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v43: bool;
	let mut v60: u32;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v99: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v63: u32;
	let mut v85: bool;
	let mut v87: u32;
	let mut v101: bool;
	let mut v104: bool;
	let mut v58: bool;
	let mut v90: u32;
	let mut v108: bool;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	'b4: {
		v6 = k;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = v18.wrapping_add(24u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24) = (0u32, true);
			'l3: loop {
				'b11: {
					v29 = (((v18.wrapping_add(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v39 = (v29 == 8u32);
							if v39 {
								v48 = v39;
								break 'b14;
							} else {
								v46 = (v29 == 16u32);
								v48 = v46;
								break 'b14;
							}
						}
						'b27: {
							if v48 {
								v53 = v48;
								break 'b27;
							} else {
								v51 = (v29 == 32u32);
								v53 = v51;
								break 'b27;
							}
						}
						if v53 {
							v42 = v53;
							break 'b11;
						} else {
							v58 = (((v29 & ((!6u32)))) == 1u32);
							v42 = v58;
							break 'b11;
						}
					} else {
						v42 = v24;
						break 'b11;
					}
				}
				v43 = any(&v6);
				if v43 {
					v60 = v23.wrapping_add(1u32);
					if v43 {
						v63 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v60 < v63)) {
							(v23, v24) = (v60, v42);
							continue 'l3;
						} else {
							v31 = v42;
							break 'b4;
						}
					} else {
						v31 = v42;
						break 'b4;
					}
				} else {
					v31 = v42;
					break 'b4;
				}
			}
		} else {
			v31 = true;
			break 'b4;
		}
	}
	'b13: {
		v33 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v34)) {
			(v69, v70) = (false, 0u32);
			'l12: loop {
				'b25: {
					if v69 {
						v84 = v69;
						break 'b25;
					} else {
						v81 = (((v18.wrapping_add(((64u32.wrapping_add(v70.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
						v82 = (v81 == 32u32);
						v84 = v82;
						break 'b25;
					}
				}
				v85 = any(&v6);
				if v85 {
					v87 = v70.wrapping_add(1u32);
					if v85 {
						v90 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v87 < v90)) {
							(v69, v70) = (v84, v87);
							continue 'l12;
						} else {
							v72 = v84;
							break 'b13;
						}
					} else {
						v72 = v84;
						break 'b13;
					}
				} else {
					v72 = v84;
					break 'b13;
				}
			}
		} else {
			v72 = false;
			break 'b13;
		}
	}
	'b26: {
		if v31 {
			v96 = (v33 <= 3u32);
			v99 = v96;
			break 'b26;
		} else {
			v99 = v31;
			break 'b26;
		}
	}
	'b40: {
		if v99 {
			'b43: {
				v101 = (v33 == 2u32);
				if v101 {
					v108 = v72;
					break 'b43;
				} else {
					v108 = v101;
					break 'b43;
				}
			}
			v109 = (!v108);
			v104 = v109;
			break 'b40;
		} else {
			v104 = v99;
			break 'b40;
		}
	}
	'b46: {
		if v104 {
			v112 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 <= 16u32);
			v116 = v113;
			break 'b46;
		} else {
			v116 = v104;
			break 'b46;
		}
	}
	return v116;
}

/// `wave_head_settle`'s chunk of every lane.
pub(super) unsafe fn i34b70dc2bf1e0f52(cx: Cx) {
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
	id1b1ac489fa521f8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

