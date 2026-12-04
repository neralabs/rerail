//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_is_statement`, called.
pub(super) unsafe fn if5138b3532a3aadd(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = cne_r(a1, splat(0u32 as u32));
				v13 = v12;
				v14 = and_r(v0, v13);
				v15 = any(&v14);
				if v15 {
					v21 = add64(a0, splat64(8u64 as u64));
					v22 = lda_u64(v21, v14);
					v23 = add64(a0, splat64(32u64 as u64));
					v24 = lda_u64(v21, v14);
					v25 = ic5cc912d6944a2fb(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v14, v22, v23, v24, a1);
					v27 = bsl_r(v14, ceq_r(v25, splat(0u32 as u32)), v12);
					v30 = v27;
					break 'b6;
				} else {
					v30 = v12;
					break 'b6;
				}
			}
			v31 = v30;
			v32 = and_r(v0, v31);
			v33 = any(&v32);
			if v33 {
				v35 = i708ba7a2face432e(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v32, a0, a1);
				v36 = bsl_r(v32, v35, v30);
				v19 = v36;
				break 'b5;
			} else {
				v19 = v30;
				break 'b5;
			}
		} else {
			v17 = id77ba825dcb8a613(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `atom_hash`, called.
pub(super) unsafe fn if559fca5fa16b3f6(cx: Cx, k: R<2>, a0: u64) -> R<4> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v14: u32;
	let mut v15: R<4>;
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
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v92: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v94: R<4>;
	let mut v57: R<2>;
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
	let mut v83: R<2>;
	let mut v85: R<2>;
	v2 = k;
	v7 = 0u32;
	v14 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v15 = fla(cx.fp as u64 + 1280, 4);
	{ let i = words2(iota(0)); stj_u32(v2, splat(v14 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v7 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla(cx.fp as u64 + 1536, 4);
				v32 = ifdf8edc913ba02d7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, splat64(a0 as u64), v15, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(v45, v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 1536)) as *const u32).add(4 * r))));
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v45).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 2]));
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
									v83 = bsl_r(v53, add_r(v45, splat(1u32 as u32)), v45);
									v85 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v83, v85, v79, v80);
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
				v88 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v89 = bsl_w(v28, v88, v22);
				v92 = v89;
				break 'b12;
			} else {
				v92 = v22;
				break 'b12;
			}
		}
		v94 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, cat_w(v20, R([vdupq_n_u32(0); 2])));
		return v94;
	}
}

/// `wv_cout`, called.
#[inline]
pub(super) unsafe fn if5947bdbb58436e0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v9 = i7429d79168640a6e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3, a4);
	v13 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v9), splat(4u32 as u32))));
	v16 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v13), 1);
	return and_r(v16, splat(7));
}

/// `replace_rows_replace_items_inner`, called.
pub(super) unsafe fn if5a0862b15953069(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 2])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words2(v156)[first(&v94)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i283d42e975a2f1ed(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `packed_get`, called.
pub(super) unsafe fn if5a9ad3ee302ed98(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v11: i64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = ia5366a055fbbec10(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i23ac479e82e7f279(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = i34db420003ca9aa4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, a0, 0u32);
			v29 = i23ac479e82e7f279(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, splat64(v28 as u64), a1);
			v31 = i9f831067ca339887(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i9f831067ca339887(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
				v48 = cat_w(v33, R([vdupq_n_u32(0); 2]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<2, 4>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<2, 4>(cat_w(v33, R([vdupq_n_u32(0); 2]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `i128_max`, called.
pub(super) unsafe fn if5bf256f8c7cb0e6(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v5: i64;
	let mut v7: i64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: bool;
	let mut v15: bool;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: i64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v5 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v7 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (v5 < v7);
		if v10 {
			v15 = v10;
			break 'b3;
		} else {
			v13 = (v5 == v7);
			if v13 {
				v18 = (v8 < v9);
				v15 = v18;
				break 'b3;
			} else {
				v15 = v13;
				break 'b3;
			}
		}
	}
	'b8: {
		v16 = (cx.fp as u64 + 3328);
		if v15 {
			v23 = v9;
			break 'b8;
		} else {
			v23 = v8;
			break 'b8;
		}
	}
	'b11: {
		(((v16 as u64)) as *mut u64).write_unaligned(v23);
		v25 = (cx.fp as u64 + 3336);
		if v15 {
			v29 = v7;
			break 'b11;
		} else {
			v29 = v5;
			break 'b11;
		}
	}
	(((v25 as u64)) as *mut i64).write_unaligned(v29);
	v31 = (cx.fp as u64 + 4096);
	{ let f = [(v16 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v31 as u64) as *mut u8, 16); }
	v33 = (cx.fp as u64 + 1024);
	{ let f = [(v31 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v33 as u64) as *mut u8, 16); }
	v35 = (cx.fp as u64 + 1536);
	{ let f = [(v33 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v35 as u64) as *mut u8, 16); }
	return ;
}

/// `text_ascii`, called.
pub(super) unsafe fn if5d5023b332e41d5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v57: R<2>;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add_r(a1, splat(a3 as u32));
			v18 = clt_r(v16, a2);
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, a2, v16);
			(v26, v27, v28, v29) = (v0, a1, splat(v6 as u32), v5);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(v27, v20);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							v45 = lda_u8(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 2]))), v39);
							v48 = cge_r(v45, splat(128u32 as u32));
							v49 = and_r(v39, v48);
							v50 = bsl_r(v49, splat(4294967295u32 as u32), v28);
							v51 = orr_r(v29, v49);
							v52 = bic_r(v39, v51);
							v53 = any(&v52);
							if v53 {
								v57 = bsl_r(v52, add_r(v27, splat(1u32 as u32)), v27);
								(v26, v27, v28, v29) = (v52, v57, v50, v51);
								continue 'l3;
							} else {
								(v32, v33) = (v51, v50);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v0, v32);
				v35 = bsl_r(v34, v20, v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v22 = ibd56e14355c61bad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `enc_rel`, called.
pub(super) unsafe fn if5e030ff0364c3df(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
	let mut v16: u32;
	let mut v14: bool;
	let mut v26: u32;
	let mut v18: bool;
	let mut v19: u32;
	let mut v21: bool;
	let mut v39: bool;
	let mut v35: u8;
	let mut v37: bool;
	let mut v56: u8;
	let mut v40: bool;
	let mut v42: u32;
	let mut v49: u32;
	'b3: {
		v2 = k;
		if ((a2 == 0u32)) {
			v16 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v14 = (a1 < 8u32);
				if v14 {
					v26 = a1;
					break 'b6;
				} else {
					v26 = 8u32;
					break 'b6;
				}
			}
			'b10: {
				if ((0u32 < v26)) {
					(v18, v19) = (false, 0u32);
					'l9: loop {
						'b15: {
							if v18 {
								v39 = v18;
								break 'b15;
							} else {
								v35 = (((a0.wrapping_add(((48u32.wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
								v37 = (((v35 as u32)) == a2);
								v39 = v37;
								break 'b15;
							}
						}
						v40 = any(&v2);
						if v40 {
							v42 = v19.wrapping_add(1u32);
							if v40 {
								'b24: {
									if v14 {
										v49 = a1;
										break 'b24;
									} else {
										v49 = 8u32;
										break 'b24;
									}
								}
								if ((v42 < v49)) {
									(v18, v19) = (v39, v42);
									continue 'l9;
								} else {
									v21 = v39;
									break 'b10;
								}
							} else {
								v21 = v39;
								break 'b10;
							}
						} else {
							v21 = v39;
							break 'b10;
						}
					}
				} else {
					v21 = false;
					break 'b10;
				}
			}
			if ((!v21)) {
				v16 = 2u32;
				break 'b3;
			} else {
				v56 = (((a0.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
				if ((((v56 as u32)) == 0u32)) {
					v16 = 1u32;
					break 'b3;
				} else {
					v16 = 0u32;
					break 'b3;
				}
			}
		}
	}
	return v16;
}

/// `cache_open_open_inner`, called.
pub(super) unsafe fn if66c9ec6aa9ae038(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v15: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v88: R<4>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	v15 = k;
	v53 = (l64(a3)[first(&v15)] as u64);
	v55 = eq64(a3, splat64(v53 as u64));
	v56 = bic_r(v15, v55);
	v57 = any(&v56);
	if v57 {
		v59 = (cx.fp as u64 + 7936);
		v60 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v62 = (cx.fp as u64 + 38400);
		{ let f = [(v62 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v60 as u64) as *mut u8, 176); }
		{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v59 as u64) as *mut u8, 176); }
		v65 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, a27);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v15, v67);
		v69 = bic_r(v15, v68);
		v70 = any(&v69);
		if v70 {
			'b7: {
				v74 = (words2(v65)[first(&v69)] as u32);
				v75 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v69, a5, a3, v74);
				v77 = lda_u32(add64(a3, splat64(12u64 as u64)), v69);
				v82 = bsl_w(v69, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v65, v77), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v84 = lda_u32(add64(a3, splat64(16u64 as u64)), v69);
				v88 = bsl_w(v69, add64(splat64(a2 as u64), cat_w(mul_r(v65, v84), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v94 = mul64(cat_w(mul_r(v65, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v96 = bsl_w(v69, add64(splat64(a4 as u64), v94), splat64(a4 as u64));
				v98 = bsl_w(v69, add64(splat64(a5 as u64), v94), splat64(a5 as u64));
				v101 = add_r(mul_r(sub_r(splat(a27 as u32), v75), splat(8u32 as u32)), a28);
				v102 = lda_u32(a3, v69);
				v107 = lda_u32(add64(v96, mul64(cat_w(add_r(splat(0u32 as u32), v102), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v69);
				v108 = cge_r(v101, v107);
				v109 = v108;
				v110 = bic_r(v69, v109);
				v111 = any(&v110);
				if v111 {
					v115 = lda_u32(add64(v98, splat64(360u64 as u64)), v110);
					v116 = cne_r(v115, splat(0u32 as u32));
					v117 = v116;
					v118 = bic_r(v110, v117);
					v120 = lda_u32(add64(v98, splat64(364u64 as u64)), v118);
					v123 = bsl_r(v110, orr_r(v116, cne_r(v120, splat(0u32 as u32))), v108);
					v126 = v123;
					break 'b7;
				} else {
					v126 = v108;
					break 'b7;
				}
			}
			v127 = v126;
			v128 = and_r(v69, v127);
			v129 = orr_r(v68, v128);
			v130 = bic_r(v69, v129);
			v131 = any(&v130);
			if v131 {
				v134 = cne_r(v101, splat(0u32 as u32));
				v135 = and_r(v130, v134);
				v136 = orr_r(v129, v135);
				v137 = bic_r(v130, v136);
				v138 = any(&v137);
				if v138 {
					'b14: {
						v142 = lda_u32(add64(v82, splat64(0u64 as u64)), v137);
						v143 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v137, v59, v142);
						v144 = lda_u64(v88, v137);
						v145 = add64(v143, splat64(336u64 as u64));
						v146 = lda_u64(v145, v137);
						v147 = eq64(v146, splat64(0u64 as u64));
						v148 = v147;
						v149 = and_r(v137, v148);
						v150 = add64(v143, splat64(328u64 as u64));
						v151 = lda_u64(v150, v149);
						v153 = and_r(v147, eq64(v151, v144));
						sta_u64(add64(v143, splat64(320u64 as u64)), v137, splat64(64u64 as u64));
						v156 = add64(v143, splat64(344u64 as u64));
						v157 = v153;
						v158 = bic_r(v137, v157);
						sta_u64(v156, v137, cat_w(bsl_r(v158, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
						v163 = ceq_r(v153, R([vdupq_n_u32(0); 2]));
						v164 = and_r(v137, v163);
						v165 = any(&v164);
						if v165 {
							sta_u64(add64(v143, splat64(352u64 as u64)), v164, splat64(0u64 as u64));
							sta_u64(add64(v143, splat64(360u64 as u64)), v164, splat64(0u64 as u64));
							sta_u64(add64(v143, splat64(368u64 as u64)), v164, splat64(0u64 as u64));
							sta_u64(add64(v143, splat64(376u64 as u64)), v164, splat64(0u64 as u64));
							sta_u64(v150, v164, splat64(0u64 as u64));
							break 'b14;
						} else {
							break 'b14;
						}
					}
					sta_u64(v145, v137, splat64(1u64 as u64));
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
		ib93257636276c60a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v15, a0, a1, a2, v53, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_stats`'s chunk of every lane.
pub(super) unsafe fn if685451fc0756dbc(cx: Cx) {
	let mut v10: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u32;
	let mut v56: i64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v105: u32;
	let mut v86: u32;
	let mut v91: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v135: u32;
	let mut v136: bool;
	let mut v150: R<2>;
	let mut v147: u32;
	let mut v148: bool;
	let mut v141: u32;
	let mut v142: bool;
	let mut v151: bool;
	let mut v159: R<2>;
	let mut v155: u32;
	let mut v157: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v177: R<4>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v167: u32;
	let mut v161: i32;
	let mut v163: R<2>;
	let mut v190: R<4>;
	let mut v194: R<4>;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<4>;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<4>;
	let mut v225: R<4>;
	let mut v229: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<4>;
	let mut v241: u64;
	let mut v244: R<4>;
	let mut v246: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v267: R<4>;
	let mut v269: R<4>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v254: R<4>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: i64;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v326: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v330: R<4>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: u32;
	let mut v382: R<4>;
	let mut v383: u32;
	let mut v384: R<4>;
	let mut v347: R<4>;
	let mut v348: R<4>;
	let mut v351: R<4>;
	let mut v385: R<2>;
	let mut v386: u32;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v392: R<4>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<4>;
	let mut v402: u32;
	let mut v352: bool;
	let mut v406: bool;
	let mut v355: R<2>;
	let mut v357: R<4>;
	let mut v359: R<4>;
	let mut v362: R<4>;
	let mut v413: R<4>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v476: R<4>;
	let mut v477: u32;
	let mut v478: R<4>;
	let mut v417: R<2>;
	let mut v420: R<4>;
	let mut v423: R<2>;
	let mut v426: R<4>;
	let mut v379: R<2>;
	let mut v479: R<2>;
	let mut v480: u32;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v486: R<4>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v495: R<4>;
	let mut v496: u32;
	let mut v434: u32;
	let mut v436: u64;
	let mut v438: u32;
	let mut v440: u64;
	let mut v443: u64;
	let mut v444: u32;
	let mut v463: u64;
	let mut v506: R<4>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v445: u32;
	let mut v450: u32;
	let mut v452: u64;
	let mut v456: u32;
	let mut v458: u64;
	let mut v459: i64;
	let mut v507: R<4>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v513: R<2>;
	let mut v516: R<4>;
	let mut v519: R<2>;
	let mut v522: R<4>;
	let mut v468: u64;
	let mut v572: R<4>;
	let mut v573: u64;
	let mut v574: R<4>;
	let mut v575: R<2>;
	let mut v576: u32;
	let mut v577: u32;
	let mut v582: R<4>;
	let mut v583: u64;
	let mut v584: R<2>;
	let mut v585: u32;
	let mut v530: u32;
	let mut v532: u64;
	let mut v534: u32;
	let mut v536: u64;
	let mut v469: u32;
	let mut v539: u64;
	let mut v540: u32;
	let mut v559: u64;
	let mut v541: u32;
	let mut v546: u32;
	let mut v548: u64;
	let mut v552: u32;
	let mut v554: u64;
	let mut v555: i64;
	let mut v564: u64;
	let mut v565: u32;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 2]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v44 = (cx.tg as u64 + 528);
		v45 = 0u32;
		v56 = 0i64;
		v59 = 0u64;
		v62 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v68 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v72 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v68 >= v72)) {
				return;
			} else {
				v77 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v82 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v77 >= v82)) {
					return;
				} else {
					v86 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v91 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v86 >= v91)) {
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
	v96 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v97 = iota(cx.lid0);
	v98 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v99 = (cx.fp as u64 + 16896);
	v100 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v102 = (cx.fp as u64 + 79872);
	{ let f = [(v102 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v100 as u64) as *mut u8, 176); }
	{ let f = [(v100 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v99 as u64) as *mut u8, 176); }
	v105 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v16, v14, v96);
	if ((v105 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v109 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v16, v14, v105);
			v113 = v12.wrapping_add((((v105.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v116 = v13.wrapping_add(((v105.wrapping_mul(v64) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = v15.wrapping_add(v122);
			v124 = v16.wrapping_add(v122);
			v125 = v96.wrapping_sub(v109);
			v127 = ceq_r(v97, splat(0u32 as u32));
			v128 = any(&v127);
			if v128 {
				'b17: {
					v130 = v43.wrapping_add(0u64);
					v135 = (((v123.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v136 = (v125 >= v135);
					if v136 {
						v150 = splat(if v136 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v147 = (((v124.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v148 = (v147 != 0u32);
							if v148 {
								v159 = splat(if v148 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v155 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v157 = bsl_r(v127, splat(if ((v155 != 0u32)) { u32::MAX } else { 0 }), splat(if v148 { u32::MAX } else { 0 }));
								v159 = v157;
								break 'b24;
							}
						}
						v161 = (words2(and_r(v159, splat(1)))[first(&v127)] as i32);
						v163 = bsl_r(v127, splat(if ((v161 != 0)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
						v150 = v163;
						break 'b17;
					}
				}
				'b27: {
					v151 = (words2(v150)[first(&v127)] != 0);
					if v151 {
						v167 = 1u32;
						break 'b27;
					} else {
						v167 = 0u32;
						break 'b27;
					}
				}
				(((v130 as u64)) as *mut u32).write_unaligned(v167);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v141 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v142 = (v141 != 0u32);
		if v142 {
			return;
		} else {
			'b28: {
				v171 = fla(cx.fp as u64 + 29184, 208);
				v172 = fla(cx.fp as u64 + 35840, 208);
				ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v113, v116, false);
				v174 = fla(cx.fp as u64 + 82432, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 82432), &v10, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v10, 208);
				v177 = fla(cx.fp as u64 + 42496, 64);
				v178 = v113.wrapping_add(4u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v179);
				v181 = fla(cx.fp as u64 + 29388, 208);
				v182 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v183 = fla(cx.fp as u64 + 44544, 64);
				v185 = splat(if ((v180 == v180)) { u32::MAX } else { 0 });
				v186 = bic_r(v10, v185);
				v187 = any(&v186);
				if v187 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, splat64(v180 as u64), v182);
					v190 = fla(cx.fp as u64 + 66048, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 66048), &v10, 64);
					break 'b28;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v180, v182);
					v194 = fla(cx.fp as u64 + 66048, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 66048), &v10, 64);
					break 'b28;
				}
			}
			'b31: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v10, 64);
				v198 = (((v178 as u64)) as *const u32).read_unaligned();
				v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v198);
				v200 = fla(cx.fp as u64 + 46848, 104);
				v202 = (((v113.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v202);
				v204 = fla(cx.fp as u64 + 62976, 64);
				cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 42496), &v10, 64);
				v206 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 64);
				v208 = lda_u32(add64(v206, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
				v209 = fla(cx.fp as u64 + 50176, 104);
				v211 = splat(if ((v203 == v203)) { u32::MAX } else { 0 });
				v212 = bic_r(v10, v211);
				v213 = (l64(v171)[first(&v10)] as u64);
				v215 = eq64(v171, splat64(v213 as u64));
				v216 = bic_r(v10, v215);
				v217 = orr_r(v212, v216);
				v218 = any(&v217);
				if v218 {
					i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, splat64(v203 as u64), v171, v208);
					v221 = fla(cx.fp as u64 + 88576, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 88576), &v10, 104);
					break 'b31;
				} else {
					i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v203, v213, v208);
					v225 = fla(cx.fp as u64 + 88576, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 88576), &v10, 104);
					break 'b31;
				}
			}
			'b34: {
				cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v10, 104);
				v229 = fla(cx.fp as u64 + 53504, 280);
				v231 = splat(if ((v199 == v199)) { u32::MAX } else { 0 });
				v232 = bic_r(v10, v231);
				v233 = orr_r(v216, v232);
				v234 = any(&v233);
				if v234 {
					ia676fdd944c33950(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v171, splat64(v199 as u64));
					v237 = fla(cx.fp as u64 + 87040, 280);
					cpyb((cx.fp as u64 + 53504), (cx.fp as u64 + 87040), &v10, 280);
					break 'b34;
				} else {
					ifedb31f3161a479b(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v213, v199);
					v241 = (cx.fp as u64 + 87040);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), [(v241 as u64); 8], &v10, 280);
					break 'b34;
				}
			}
			v244 = fla(cx.fp as u64 + 63232, 104);
			cpyb((cx.fp as u64 + 63232), (cx.fp as u64 + 46848), &v10, 104);
			v246 = fla(cx.fp as u64 + 66560, 280);
			cpyb((cx.fp as u64 + 66560), (cx.fp as u64 + 53504), &v10, 280);
			(v249, v250, v251) = (v10, splat(v125 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v252 = any(&v249);
					if v252 {
						v267 = add64(v246, splat64(12u64 as u64));
						v269 = mul64(cat_w(v251, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v270 = add64(v267, v269);
						v271 = lda_u32(v270, v249);
						v273 = add64(add64(v246, splat64(24u64 as u64)), v269);
						v274 = lda_u32(v273, v249);
						v277 = cge_r(v250, mul_r(v271, v274));
						v278 = and_r(v249, v277);
						v279 = any(&v278);
						if v279 {
							v282 = lda_u32(v270, v278);
							v283 = lda_u32(v273, v278);
							v286 = bsl_r(v278, sub_r(v250, mul_r(v282, v283)), v250);
							v288 = bsl_r(v278, add_r(v251, splat(1u32 as u32)), v251);
							(v249, v250, v251) = (v278, v286, v288);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v254 = add64(v246, splat64(24u64 as u64));
					v256 = mul64(cat_w(v251, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
					v257 = add64(v254, v256);
					v258 = lda_u32(v257, R([vdupq_n_u32(u32::MAX); 2]));
					v259 = { let w0 = words2(v250); let w1 = words2(v258); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v260 = lda_u32(v257, R([vdupq_n_u32(u32::MAX); 2]));
					v261 = { let w0 = words2(v250); let w1 = words2(v260); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v263 = ceq_r(v251, splat(0u32 as u32));
					v264 = bic_r(v10, v263);
					v265 = any(&v263);
					if v265 {
						v292 = i036c0f0f6bc93d2d(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v263, add64(v246, splat64(40u64 as u64)));
						v295 = v292;
						break 'b43;
					} else {
						v295 = splat(v45 as u32);
						break 'b43;
					}
				}
				'b46: {
					v296 = any(&v264);
					if v296 {
						v299 = lda_u32(add64(v246, v256), v264);
						v301 = add_r(add_r(v299, splat(40u32 as u32)), splat(0u32 as u32));
						v304 = ld_u32((0u64.wrapping_add((v199 as u64))) as *const u8, ix_on(v264, v301), 1);
						v305 = bsl_r(v264, v304, v295);
						v308 = v305;
						break 'b46;
					} else {
						v308 = v295;
						break 'b46;
					}
				}
				v310 = mul_r(add_r(v261, splat(1u32 as u32)), splat(1024u32 as u32));
				v312 = clt_r(v310, v308);
				v313 = bic_r(v10, v312);
				v314 = bsl_r(v313, v308, v310);
				v315 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v317 = add_r(mul_r(v261, splat(1024u32 as u32)), v97);
				(v319, v320, v321, v322, v323, v324, v325) = (v10, v317, splat64(v56 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v56 as u64), splat64(v315 as u64), splat64(v56 as u64));
				'l47: loop {
					'b52: {
						v326 = any(&v319);
						if v326 {
							v336 = clt_r(v320, v314);
							v337 = and_r(v319, v336);
							v338 = any(&v337);
							if v338 {
								'b56: {
									v341 = and_r(v337, v263);
									v342 = bic_r(v337, v263);
									v343 = any(&v341);
									if v343 {
										v347 = ie3d4d980cceee71a(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v341, add64(v246, splat64(40u64 as u64)), v320, v259);
										v348 = bsl_w(v341, v347, v321);
										v351 = v348;
										break 'b56;
									} else {
										v351 = v321;
										break 'b56;
									}
								}
								'b63: {
									v352 = any(&v342);
									if v352 {
										v355 = lda_u32(add64(v246, v256), v342);
										v357 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(81408), ..cx }, v342, splat64(v199 as u64), add_r(v355, splat(40u32 as u32)), v320, v259);
										v359 = bsl_w(v342, v357, v351);
										v362 = v359;
										break 'b63;
									} else {
										v362 = v351;
										break 'b63;
									}
								}
								v364 = lt64s(v362, v322);
								v365 = and_r(v337, v364);
								v366 = bic_r(v337, v364);
								v368 = bsl_w(v366, v322, bsl_w(v365, v362, v323));
								v369 = bsl_w(v337, v368, v322);
								v371 = lt64s(v324, v362);
								v372 = and_r(v337, v371);
								v373 = bic_r(v337, v371);
								v375 = bsl_w(v373, v324, bsl_w(v372, v362, v325));
								v376 = bsl_w(v337, v375, v324);
								if v338 {
									v379 = bsl_r(v337, add_r(v320, splat(v98 as u32)), v320);
									(v319, v320, v321, v322, v323, v324, v325) = (v337, v379, v362, v369, v368, v376, v375);
									continue 'l47;
								} else {
									(v328, v329) = (v369, v376);
									break 'b52;
								}
							} else {
								(v328, v329) = (v322, v324);
								break 'b52;
							}
						} else {
							(v328, v329) = (v322, v324);
							break 'b52;
						}
					}
					v330 = v328;
					v331 = and_r(v97, splat(7));
					v332 = R(core::array::from_fn(|r| vshlq_u32(v97.0[r], vdupq_n_s32(-3))));
					v333 = v98.checked_div(8u32).unwrap_or(0);
					(v382, v383, v384) = (v330, 1u32, splat64(v59 as u64));
					'l55: loop {
						v385 = lo::<2, 4>(v382);
						v386 = (v383 & 7u32);
						v387 = { let v = words2(v385); let l = words2(splat(v386 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v390 = { let v = words2((lo::<2, 4>(shr64(v382, (32u64 as u32) % 64)))); let l = words2(splat(v386 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v392 = shl64(cat_w(v390, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
						v394 = orr_r(v392, cat_w(v387, R([vdupq_n_u32(0); 2])));
						v395 = v382;
						v398 = lt64s(v395, v394);
						v399 = bic_r(v10, v398);
						v401 = bsl_w(v399, v394, bsl_w(v398, v382, v384));
						v402 = v383.wrapping_shl(1u32 as u32);
						if ((v402 < 8u32)) {
							(v382, v383, v384) = (v401, v402, v401);
							continue 'l55;
						} else {
							'b64: {
								v406 = (v333 <= 1u32);
								if v406 {
									v413 = v401;
									break 'b64;
								} else {
									'b70: {
										v410 = ceq_r(v331, splat(0u32 as u32));
										v411 = any(&v410);
										if v411 {
											v417 = mul_r(splat(2u32 as u32), v332);
											v420 = add64(splat64(v44 as u64), mul64(cat_w(v417, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v417); stj_u32(v410, (lo::<2, 4>(v401)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v423 = add_r(v417, splat(1u32 as u32));
											v426 = add64(splat64(v44 as u64), mul64(cat_w(v423, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v423); stj_u32(v410, (lo::<2, 4>(shr64(v401, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v434 = (((v44.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v436 = ((v434 as u64)).wrapping_shl(32u64 as u32);
										v438 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v440 = (v436 | ((v438 as u64)));
										if ((1u32 < v333)) {
											(v443, v444) = (v440, 1u32);
											'l77: loop {
												'b87: {
													v445 = 2u32.wrapping_mul(v444);
													v450 = (((v44.wrapping_add((((v445.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v452 = ((v450 as u64)).wrapping_shl(32u64 as u32);
													v456 = (((v44.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v458 = (v452 | ((v456 as u64)));
													v459 = (v443 as i64);
													if ((v459 < ((v458 as i64)))) {
														v468 = v443;
														break 'b87;
													} else {
														v468 = v458;
														break 'b87;
													}
												}
												v469 = v444.wrapping_add(1u32);
												if ((v469 < v333)) {
													(v443, v444) = (v468, v469);
													continue 'l77;
												} else {
													v463 = v468;
													break 'b78;
												}
											}
										} else {
											v463 = v440;
											break 'b78;
										}
									}
									v413 = splat64(v463 as u64);
									break 'b64;
								}
							}
							v414 = v413;
							v415 = v329;
							(v476, v477, v478) = (v415, 1u32, splat64(v59 as u64));
							'l69: loop {
								v479 = lo::<2, 4>(v476);
								v480 = (v477 & 7u32);
								v481 = { let v = words2(v479); let l = words2(splat(v480 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v484 = { let v = words2((lo::<2, 4>(shr64(v476, (32u64 as u32) % 64)))); let l = words2(splat(v480 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v486 = shl64(cat_w(v484, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
								v488 = orr_r(v486, cat_w(v481, R([vdupq_n_u32(0); 2])));
								v489 = v476;
								v492 = lt64s(v489, v488);
								v493 = bic_r(v10, v492);
								v495 = bsl_w(v493, v476, bsl_w(v492, v488, v478));
								v496 = v477.wrapping_shl(1u32 as u32);
								if ((v496 < 8u32)) {
									(v476, v477, v478) = (v495, v496, v495);
									continue 'l69;
								} else {
									'b79: {
										if v406 {
											v506 = v495;
											break 'b79;
										} else {
											'b86: {
												v503 = ceq_r(v331, splat(0u32 as u32));
												v504 = any(&v503);
												if v504 {
													v513 = mul_r(splat(2u32 as u32), v332);
													v516 = add64(splat64(v44 as u64), mul64(cat_w(v513, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v513); stj_u32(v503, (lo::<2, 4>(v495)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v519 = add_r(v513, splat(1u32 as u32));
													v522 = add64(splat64(v44 as u64), mul64(cat_w(v519, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v519); stj_u32(v503, (lo::<2, 4>(shr64(v495, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v530 = (((v44.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v532 = ((v530 as u64)).wrapping_shl(32u64 as u32);
												v534 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v536 = (v532 | ((v534 as u64)));
												if ((1u32 < v333)) {
													(v539, v540) = (v536, 1u32);
													'l92: loop {
														'b96: {
															v541 = 2u32.wrapping_mul(v540);
															v546 = (((v44.wrapping_add((((v541.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v548 = ((v546 as u64)).wrapping_shl(32u64 as u32);
															v552 = (((v44.wrapping_add((((v541 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v554 = (v548 | ((v552 as u64)));
															v555 = (v539 as i64);
															if ((v555 < ((v554 as i64)))) {
																v564 = v554;
																break 'b96;
															} else {
																v564 = v539;
																break 'b96;
															}
														}
														v565 = v540.wrapping_add(1u32);
														if ((v565 < v333)) {
															(v539, v540) = (v564, v565);
															continue 'l92;
														} else {
															v559 = v564;
															break 'b93;
														}
													}
												} else {
													v559 = v536;
													break 'b93;
												}
											}
											v506 = splat64(v559 as u64);
											break 'b79;
										}
									}
									v507 = v506;
									v509 = cne_r(v97, splat(0u32 as u32));
									v510 = bic_r(v10, v509);
									v511 = any(&v510);
									if v511 {
										v572 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v573 = (((cx.fp as u64 + 63232).wrapping_add(first(&v510) as u64 * 104)) as *const u64).read_unaligned();
										v574 = fla(cx.fp as u64 + 63248, 104);
										v575 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v576 = (((cx.fp as u64 + 63248).wrapping_add(first(&v510) as u64 * 104)) as *const u32).read_unaligned();
										v577 = 16u32.wrapping_mul(v125);
										(((v573.wrapping_add(((v576.wrapping_add(v577) as u64))) as u64)) as *mut i64).write_unaligned((l64(v414)[last(&v510)] as i64));
										v582 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v583 = (((cx.fp as u64 + 63232).wrapping_add(first(&v510) as u64 * 104)) as *const u64).read_unaligned();
										v584 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v585 = (((cx.fp as u64 + 63248).wrapping_add(first(&v510) as u64 * 104)) as *const u32).read_unaligned();
										(((v583.wrapping_add(((v585.wrapping_add(v577).wrapping_add(8u32) as u64))) as u64)) as *mut i64).write_unaligned((l64(v507)[last(&v510)] as i64));
										return;
									} else {
										return;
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

/// `consolidate_ranks_inner`, called.
pub(super) unsafe fn if68c4c15305c2737(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: R<4>;
	let mut v134: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: R<4>;
	let mut v165: R<4>;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v220: R<4>;
	let mut v221: bool;
	let mut v224: R<4>;
	let mut v228: u64;
	let mut v231: R<2>;
	let mut v232: R<4>;
	let mut v235: R<4>;
	let mut v239: u64;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<4>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: u64;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v271: R<4>;
	let mut v275: u64;
	let mut v278: R<4>;
	let mut v279: u64;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<4>;
	let mut v296: u64;
	let mut v299: R<4>;
	let mut v300: bool;
	let mut v303: R<4>;
	let mut v307: u64;
	let mut v310: R<2>;
	let mut v311: R<4>;
	let mut v314: R<4>;
	let mut v318: u64;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v325: R<4>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7936);
	v52 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 114176);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla(cx.fp as u64 + 19968, 208);
				v111 = fla(cx.fp as u64 + 26624, 208);
				ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v65, v68, true);
				v113 = fla(cx.fp as u64 + 116736, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 116736), &v98, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v98, 208);
				v116 = fla(cx.fp as u64 + 33280, 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v118);
				v120 = fla(cx.fp as u64 + 20172, 208);
				v121 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v122 = fla(cx.fp as u64 + 35328, 64);
				v124 = splat(if ((v119 == v119)) { u32::MAX } else { 0 });
				v125 = bic_r(v98, v124);
				v126 = any(&v125);
				if v126 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, splat64(v119 as u64), v121);
					v130 = fla(cx.fp as u64 + 100352, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 100352), &v98, 64);
					break 'b13;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v119, v121);
					v134 = fla(cx.fp as u64 + 100352, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 100352), &v98, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v98, 64);
				v138 = (((v117 as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v138);
				v140 = fla(cx.fp as u64 + 37632, 104);
				v142 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v142);
				v144 = fla(cx.fp as u64 + 97280, 64);
				cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v98, 64);
				v146 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
				v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v98);
				v149 = fla(cx.fp as u64 + 40960, 104);
				v151 = splat(if ((v143 == v143)) { u32::MAX } else { 0 });
				v152 = bic_r(v98, v151);
				v153 = (l64(v110)[first(&v98)] as u64);
				v155 = eq64(v110, splat64(v153 as u64));
				v156 = bic_r(v98, v155);
				v157 = orr_r(v152, v156);
				v158 = any(&v157);
				if v158 {
					i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, splat64(v143 as u64), v110, v148);
					v161 = fla(cx.fp as u64 + 122880, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 122880), &v98, 104);
					break 'b16;
				} else {
					i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v143, v153, v148);
					v165 = fla(cx.fp as u64 + 122880, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 122880), &v98, 104);
					break 'b16;
				}
			}
			'b19: {
				cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v98, 104);
				v169 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v171 = lda_u32(add64(v169, splat64(20u64 as u64)), v98);
				v173 = clt_r(v79, v171);
				v174 = and_r(v98, v173);
				v175 = any(&v174);
				if v175 {
					idb47bedcd41cd29c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v174, v110, v116, v140, splat64(v139 as u64), v79);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v98, 64);
				v181 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
				v183 = lda_u32(add64(v181, splat64(0u64 as u64)), v98);
				v185 = clt_r(v79, v183);
				v186 = and_r(v98, v185);
				v187 = any(&v186);
				if v187 {
					v189 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					v190 = fla(cx.fp as u64 + 33296, 64);
					v191 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v186, 64);
					v193 = fla(cx.fp as u64 + 99328, 16);
					v194 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u64(v186, v194, |j| (((cx.fp as u64 + 99328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v196 = fla(cx.fp as u64 + 99336, 16);
					v197 = fla(cx.fp as u64 + 97304, 64);
					v198 = ld_u32(((cx.fp as u64 + 97304)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v186, v198, |j| (((cx.fp as u64 + 99336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v200 = fla(cx.fp as u64 + 99340, 16);
					v201 = fla(cx.fp as u64 + 97324, 64);
					v202 = ld_u32(((cx.fp as u64 + 97324)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v186, v202, |j| (((cx.fp as u64 + 99340)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v204 = fla(cx.fp as u64 + 99840, 16);
					cpyb((cx.fp as u64 + 99840), (cx.fp as u64 + 99328), &v186, 16);
					v206 = fla(cx.fp as u64 + 44288, 16);
					cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 99840), &v186, 16);
					cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v186, 64);
					v209 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
					v211 = lda_u32(add64(v209, splat64(0u64 as u64)), v186);
					v212 = i1b1db187c8a11f70(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v186, v206, v211, v79);
					sta_u32(add64(v189, cat_w(add_r(v191, mul_r(splat(4u32 as u32), v212)), R([vdupq_n_u32(0); 2]))), v186, v79);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v220 = fla(cx.fp as u64 + 44800, 216);
				v221 = any(&v156);
				if v221 {
					i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
					v224 = fla(cx.fp as u64 + 112640, 216);
					cpyb((cx.fp as u64 + 44800), (cx.fp as u64 + 112640), &v98, 216);
					break 'b25;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v153);
					v228 = (cx.fp as u64 + 112640);
					cpy(at((cx.fp as u64 + 44800), iota(0), 216), [(v228 as u64); 8], &v98, 216);
					break 'b25;
				}
			}
			'b28: {
				v231 = ld_u32(((cx.fp as u64 + 44800)) as *const u8, iota(0), 216);
				v232 = fla(cx.fp as u64 + 51712, 216);
				if v221 {
					i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
					v235 = fla(cx.fp as u64 + 112640, 216);
					cpyb((cx.fp as u64 + 51712), (cx.fp as u64 + 112640), &v98, 216);
					break 'b28;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v153);
					v239 = (cx.fp as u64 + 112640);
					cpy(at((cx.fp as u64 + 51712), iota(0), 216), [(v239 as u64); 8], &v98, 216);
					break 'b28;
				}
			}
			v243 = ld_u32(((cx.fp as u64 + 51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v244 = add_r(v231, v243);
			cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v98, 64);
			v246 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
			v248 = lda_u32(add64(v246, splat64(4u64 as u64)), v98);
			v251 = clt_r(v79, mul_r(v244, v248));
			v252 = and_r(v98, v251);
			v253 = any(&v252);
			if v253 {
				'b33: {
					v255 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
					v256 = fla(cx.fp as u64 + 37656, 104);
					v257 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
					v258 = fla(cx.fp as u64 + 67584, 472);
					v259 = (l64(v110)[first(&v252)] as u64);
					v261 = eq64(v110, splat64(v259 as u64));
					v262 = bic_r(v252, v261);
					v264 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
					v265 = bic_r(v252, v264);
					v266 = orr_r(v262, v265);
					v267 = any(&v266);
					if v267 {
						i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v110, splat64(v139 as u64));
						v271 = fla(cx.fp as u64 + 134144, 472);
						cpyb((cx.fp as u64 + 67584), (cx.fp as u64 + 134144), &v252, 472);
						break 'b33;
					} else {
						i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v259, v139);
						v275 = (cx.fp as u64 + 134144);
						cpy(at((cx.fp as u64 + 67584), iota(0), 472), [(v275 as u64); 8], &v252, 472);
						break 'b33;
					}
				}
				'b36: {
					v278 = fla(cx.fp as u64 + 58624, 280);
					v279 = (l64(v140)[first(&v252)] as u64);
					v281 = eq64(v140, splat64(v279 as u64));
					v282 = bic_r(v252, v281);
					v283 = (l64(v258)[first(&v252)] as u64);
					v285 = eq64(v258, splat64(v283 as u64));
					v286 = bic_r(v252, v285);
					v287 = orr_r(v282, v286);
					v288 = orr_r(v287, v265);
					v289 = any(&v288);
					if v289 {
						if702d33cd4920642(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v140, v258, splat64(v139 as u64));
						v292 = fla(cx.fp as u64 + 124928, 280);
						cpyb((cx.fp as u64 + 58624), (cx.fp as u64 + 124928), &v252, 280);
						break 'b36;
					} else {
						i23287b9cb206c9c0(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v279, v283, v139);
						v296 = (cx.fp as u64 + 124928);
						cpy(at((cx.fp as u64 + 58624), iota(0), 280), [(v296 as u64); 8], &v252, 280);
						break 'b36;
					}
				}
				'b39: {
					v299 = fla(cx.fp as u64 + 82688, 216);
					v300 = any(&v262);
					if v300 {
						i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v110);
						v303 = fla(cx.fp as u64 + 112640, 216);
						cpyb((cx.fp as u64 + 82688), (cx.fp as u64 + 112640), &v252, 216);
						break 'b39;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v259);
						v307 = (cx.fp as u64 + 112640);
						cpy(at((cx.fp as u64 + 82688), iota(0), 216), [(v307 as u64); 8], &v252, 216);
						break 'b39;
					}
				}
				'b42: {
					v310 = ld_u32(((cx.fp as u64 + 82688)) as *const u8, iota(0), 216);
					v311 = fla(cx.fp as u64 + 89600, 216);
					if v300 {
						i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v110);
						v314 = fla(cx.fp as u64 + 112640, 216);
						cpyb((cx.fp as u64 + 89600), (cx.fp as u64 + 112640), &v252, 216);
						break 'b42;
					} else {
						i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v259);
						v318 = (cx.fp as u64 + 112640);
						cpy(at((cx.fp as u64 + 89600), iota(0), 216), [(v318 as u64); 8], &v252, 216);
						break 'b42;
					}
				}
				v322 = ld_u32(((cx.fp as u64 + 89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v323 = add_r(v310, v322);
				cpyb((cx.fp as u64 + 97280), (cx.fp as u64 + 33280), &v252, 64);
				v325 = ld_u64(((cx.fp as u64 + 97280)) as *const u8, iota(0), 64);
				v327 = lda_u32(add64(v325, splat64(4u64 as u64)), v252);
				v329 = icb97fdade667fe1f(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v252, v278, mul_r(v323, v327), v79);
				sta_u32(add64(v255, cat_w(add_r(v257, mul_r(splat(4u32 as u32), v329)), R([vdupq_n_u32(0); 2]))), v252, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `change_rows_header_items_inner`, called.
pub(super) unsafe fn if6a61d72fd40f3c8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 2])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words2(v156)[first(&v94)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		idfb5a74e23cf8950(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `ch_arg`, called.
pub(super) unsafe fn if6c4b22e15c40eff(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v18: u32;
	let mut v30: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 2]);
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla(cx.fp as u64 + 7936, 352);
			v23 = fla(cx.fp as u64 + 19200, 352);
			iee87dbf2a1e6c8d4(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = fla(cx.fp as u64 + 60928, 352);
			cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v0, 352);
			cpyb((cx.fp as u64 + 7936), (cx.fp as u64 + 19200), &v0, 352);
			v28 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = ifef6999b6163784d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v45, a0, v18, v33, 2u32);
								v50 = eq64(v49, a3);
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = ifef6999b6163784d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v52, a0, v18, v33, 3u32);
									v58 = bsl_r(v52, eq64(v56, a4), v50);
									v61 = v58;
									break 'b12;
								} else {
									v61 = v50;
									break 'b12;
								}
							}
							'b15: {
								v62 = v61;
								v63 = and_r(v45, v62);
								v64 = any(&v63);
								if v64 {
									v66 = ifef6999b6163784d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v63, a0, v18, v33, 4u32);
									v69 = bsl_r(v63, eq64(v66, cat_w(a5, R([vdupq_n_u32(0); 2]))), v61);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v61;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v45, v73);
								v75 = any(&v74);
								if v75 {
									v77 = ifef6999b6163784d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v74, a0, v18, v33, 5u32);
									v79 = bsl_r(v74, (lo::<2, 4>(v77)), v34);
									v80 = orr_r(v35, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v35, v34);
									break 'b18;
								}
							}
							v85 = bic_r(v45, v83);
							v86 = any(&v85);
							if v86 {
								v88 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v85, v22);
								v89 = bsl_r(v85, v88, v33);
								(v32, v33, v34, v35) = (v85, v89, v84, v83);
								continue 'l4;
							} else {
								(v38, v39) = (v83, v84);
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

/// `same_key`, called.
pub(super) unsafe fn if6d9cfde8e7f562a(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v23: R<2>;
	let mut v49: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, splat(a2 as u32));
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32));
					v37 = i5c355b2ceb0541f1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a3, v36);
					v38 = i5c355b2ceb0541f1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `rl_cell`, called.
pub(super) unsafe fn if6ee29d86f493877(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: u32, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<4>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = ie2ceaedc25d7e5f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = iff86e5aca1ca8464(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla(cx.fp as u64 + 7168, 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = i73606b780842b8e7(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let i = words2(iota(0)); stj_u64(v31, v44, |j| (((cx.fp as u64 + 7168).wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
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
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla(cx.fp as u64 + 7168, 32);
			v55 = fla(cx.fp as u64 + 8192, 12);
			v56 = iec60899a6838db4c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((cx.fp as u64 + 8192)) as *const u8, iota(0), 12);
				v76 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v75);
				v77 = fla(cx.fp as u64 + 8196, 12);
				v78 = ld_u32(((cx.fp as u64 + 8196)) as *const u8, iota(0), 12);
				v82 = lda_u32(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 2])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `xctx`, called.
pub(super) unsafe fn if702d33cd4920642(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	v2 = k;
	v15 = fla(cx.fp as u64 + 18688, 280);
	v16 = lda_u64(a0, v2);
	{ let i = words2(iota(0)); stj_u64(v2, v16, |j| (((cx.fp as u64 + 18688)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 18696, 280);
	{ let i = words2(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64 + 18696)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla(cx.fp as u64 + 18704, 280);
	v22 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v22, |j| (((cx.fp as u64 + 18704)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v24 = fla(cx.fp as u64 + 18708, 280);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64 + 18708)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 18712, 280);
	v30 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, sub_r(v30, splat(1u32 as u32)), |j| (((cx.fp as u64 + 18712)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 18716, 280);
	v35 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64 + 18716)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 18720, 280);
	v38 = lda_u32(a1, v2);
	{ let i = words2(iota(0)); stj_u32(v2, v38, |j| (((cx.fp as u64 + 18720)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v40 = fla(cx.fp as u64 + 18724, 280);
	v42 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v43 = add_r(v42, splat(112u32 as u32));
	v46 = cat_w(and_r(v43, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v49 = lda_u32(add64(a2, cat_w(v43, R([vdupq_n_u32(0); 2]))), v2);
	{ let i = words2(iota(0)); stj_u32(v2, (lo::<2, 4>(add64(v46, mul64(sx64(v49), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64 + 18724)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v55 = add64(v15, splat64(40u64 as u64));
	cpy(at((cx.fp as u64 + 18688).wrapping_add(40u64), iota(0), 280), l64(add64(a1, splat64(232u64 as u64))), &v2, 240);
	v58 = fla(cx.fp as u64 + 27648, 280);
	cpyb((cx.fp as u64 + 27648), (cx.fp as u64 + 18688), &v2, 280);
	return ;
}

/// `phase_encsum`, called.
pub(super) unsafe fn if7235d8994a13626(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	v0 = k;
	v9 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v12 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
	v13 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
	v14 = bsl_r(v0, { let w0 = words2(v13); let w1 = words2(splat(v9 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v15 = bsl_r(v0, { let w0 = words2(v13); let w1 = words2(splat(v9 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v16 = a0.wrapping_add(240u64);
	v17 = ib77c9eae1029ec0f(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, v16, v11, v15);
	v19 = cge_r(v12, v17);
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v22 = any(&v21);
	if v22 {
		v24 = fla(cx.fp as u64 + 12288, 32);
		ib6c61fe8b56f4764(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v21, v16, v15, v12, v14);
		v26 = fla(cx.fp as u64 + 18944, 32);
		cpyb((cx.fp as u64 + 12288), (cx.fp as u64 + 18944), &v21, 32);
		v28 = fla(cx.fp as u64 + 13824, 104);
		cpy(at((cx.fp as u64 + 13824), iota(0), 104), [(v16 as u64); 8], &v21, 104);
		v30 = fla(cx.fp as u64 + 13864, 104);
		v31 = ld_u32(((cx.fp as u64 + 13864)) as *const u8, iota(0), 104);
		v32 = fla(cx.fp as u64 + 13920, 104);
		v33 = ld_u32(((cx.fp as u64 + 13920)) as *const u8, iota(0), 104);
		ibb64786e1d048a3e(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v21, splat64(a0 as u64), v24, add_r(v31, mul_r(add_r(mul_r(add_r(mul_r(v15, v33), v14), splat(6u32 as u32)), v12), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `runs_net`, called.
pub(super) unsafe fn if738a6cd61657acd(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(608u64 as u64)), v1);
			v18 = lda_u32(add64(a0, add64(v12, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v1);
			v19 = i448849481e07b5be(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v18);
			v23 = v19;
			break 'b3;
		} else {
			v21 = i51b24a23e1d5330a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `clif_tape_start`, called.
pub(super) unsafe fn if739ee59c870a0a3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ie10bbfc63a8d8489(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ia591a52915c4df96(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `enc_sample`, called.
pub(super) unsafe fn if74aaafe656dda1f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<2>;
	let mut v27: i64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: u64;
	let mut v38: i64;
	let mut v40: u64;
	let mut v41: i64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v66: R<2>;
	let mut v67: u32;
	let mut v71: u32;
	let mut v72: i64;
	let mut v73: i64;
	let mut v74: i64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v78: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: bool;
	let mut v103: i64;
	let mut v104: i64;
	let mut v105: i64;
	let mut v114: u32;
	let mut v223: u32;
	let mut v83: u32;
	let mut v84: i64;
	let mut v85: i64;
	let mut v86: i64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v98: u32;
	let mut v100: u32;
	let mut v121: u32;
	let mut v124: i64;
	let mut v128: i64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v139: i64;
	let mut v141: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v151: i64;
	let mut v153: i64;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: i64;
	let mut v159: i64;
	let mut v160: i64;
	let mut v162: i64;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: i64;
	let mut v168: i64;
	let mut v169: i64;
	let mut v171: i64;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: i64;
	let mut v177: i64;
	let mut v178: i64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v185: u64;
	let mut v192: u32;
	let mut v193: u32;
	let mut v194: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v201: u64;
	let mut v205: u64;
	let mut v206: u64;
	let mut v210: u32;
	let mut v213: u32;
	let mut v218: u32;
	'b4: {
		v2 = k;
		v27 = 0i64;
		v28 = a0.wrapping_add(240u64);
		v29 = (((v28 as u64)) as *const u64).read_unaligned();
		v30 = (cx.fp as u64 + 12544);
		v31 = (cx.fp as u64 + 15360);
		i189a534dd95b9343(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v29, a4);
		v33 = (cx.fp as u64 + 29696);
		{ let f = [(v33 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v31 as u64) as *mut u8, 88); }
		{ let f = [(v31 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v30 as u64) as *mut u8, 88); }
		(((v30 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v37 = (cx.fp as u64 + 12552);
		v38 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v37 as u64)) as *mut i64).write_unaligned(v38);
		v40 = (cx.fp as u64 + 12560);
		v41 = (((v37 as u64)) as *const i64).read_unaligned();
		(((v40 as u64)) as *mut i64).write_unaligned(v41);
		v43 = v30.wrapping_add(40u64);
		v44 = (cx.fp as u64 + 26112);
		(((v44 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v47 = (cx.fp as u64 + 26120);
		(((v47 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v49 = (cx.fp as u64 + 26624);
		{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v51 = (cx.fp as u64 + 18176);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v51 as u64) as *mut u8, 16); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v43 as u64) as *mut u8, 16); }
		v54 = v30.wrapping_add(56u64);
		(((v44 as u64)) as *mut u64).write_unaligned(0u64);
		(((v47 as u64)) as *mut i64).write_unaligned(v38);
		{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v58 = (cx.fp as u64 + 18688);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v58 as u64) as *mut u8, 16); }
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v54 as u64) as *mut u8, 16); }
		v61 = (cx.fp as u64 + 12616);
		(((v61 as u64)) as *mut u64).write_unaligned(0u64);
		v63 = (cx.fp as u64 + 12624);
		(((v63 as u64)) as *mut u32).write_unaligned(0u32);
		v65 = (cx.fp as u64 + 12628);
		v66 = i3a40ebde172c7f2e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		v67 = (words2(v66)[first(&v2)] as u32);
		(((v65 as u64)) as *mut u32).write_unaligned(v67);
		if ((0u32 < a3)) {
			(v71, v72, v73, v74) = (0u32, v27, v27, v27);
			'l3: loop {
				'b9: {
					v75 = v71.checked_div(128u32).unwrap_or(0);
					v76 = any(&v2);
					if v76 {
						'b10: {
							v107 = v75.wrapping_mul(128u32);
							v108 = v71.wrapping_add(256u32);
							v109 = (v108 < a3);
							if v109 {
								v114 = v108;
								break 'b10;
							} else {
								v114 = a3;
								break 'b10;
							}
						}
						if ((v107 < v114)) {
							(v83, v84, v85, v86) = (v75, v72, v73, v74);
							'l17: loop {
								'b22: {
									v87 = (cx.fp as u64 + 26112);
									{ let f = [(v28 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v87 as u64) as *mut u8, 104); }
									v89 = (cx.fp as u64 + 26148);
									v90 = (((v89 as u64)) as *const u32).read_unaligned();
									v91 = (cx.fp as u64 + 26200);
									v92 = (((v91 as u64)) as *const u32).read_unaligned();
									v98 = v90.wrapping_add(a1.wrapping_mul(v92).wrapping_add(v83).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
									v100 = a3.wrapping_sub(v83.wrapping_mul(128u32));
									if ((128u32 < v100)) {
										v121 = 128u32;
										break 'b22;
									} else {
										v121 = v100;
										break 'b22;
									}
								}
								v124 = (((v29.wrapping_add(((v98 as u64))) as u64)) as *const i64).read_unaligned();
								v128 = (((v29.wrapping_add(((v98.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
								v129 = (cx.fp as u64 + 20736);
								v133 = (((v29.wrapping_add(((v98.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v129 as u64)) as *mut u64).write_unaligned(v133);
								v135 = (cx.fp as u64 + 20744);
								v139 = (((v29.wrapping_add(((v98.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v135 as u64)) as *mut i64).write_unaligned(v139);
								v141 = (cx.fp as u64 + 21248);
								v145 = (((v29.wrapping_add(((v98.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v141 as u64)) as *mut u64).write_unaligned(v145);
								v147 = (cx.fp as u64 + 21256);
								v151 = (((v29.wrapping_add(((v98.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v147 as u64)) as *mut i64).write_unaligned(v151);
								v153 = (((v30 as u64)) as *const i64).read_unaligned();
								v155 = splat(if ((v124 < v153)) { u32::MAX } else { 0 });
								v156 = and_r(v2, v155);
								v157 = bic_r(v2, v155);
								v158 = if any(&v156) { v124 } else { v84 };
								v159 = (((base_on(&v157, (v30 as u64)) as u64)) as *const i64).read_unaligned();
								v160 = if any(&v157) { v159 } else { v158 };
								(((v30 as u64)) as *mut i64).write_unaligned(v160);
								v162 = (((v37 as u64)) as *const i64).read_unaligned();
								v164 = splat(if ((v128 > v162)) { u32::MAX } else { 0 });
								v165 = and_r(v2, v164);
								v166 = bic_r(v2, v164);
								v167 = if any(&v165) { v128 } else { v85 };
								v168 = (((base_on(&v166, (v37 as u64)) as u64)) as *const i64).read_unaligned();
								v169 = if any(&v166) { v168 } else { v167 };
								(((v37 as u64)) as *mut i64).write_unaligned(v169);
								v171 = (((v40 as u64)) as *const i64).read_unaligned();
								v173 = splat(if ((v124 > v171)) { u32::MAX } else { 0 });
								v174 = and_r(v2, v173);
								v175 = bic_r(v2, v173);
								v176 = if any(&v174) { v124 } else { v86 };
								v177 = (((base_on(&v175, (v40 as u64)) as u64)) as *const i64).read_unaligned();
								v178 = if any(&v175) { v177 } else { v176 };
								(((v40 as u64)) as *mut i64).write_unaligned(v178);
								v180 = (cx.fp as u64 + 21760);
								i12bca9c9a8d9613e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v43, v129);
								v182 = (cx.fp as u64 + 27648);
								{ let f = [(v182 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v180 as u64) as *mut u8, 16); }
								{ let f = [(v180 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v43 as u64) as *mut u8, 16); }
								v185 = (cx.fp as u64 + 22272);
								if5bf256f8c7cb0e6(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v54, v141);
								{ let f = [(v182 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v185 as u64) as *mut u8, 16); }
								{ let f = [(v185 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v54 as u64) as *mut u8, 16); }
								v192 = (((v29.wrapping_add(((v98.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
								v193 = (v192 & 65535u32);
								v194 = (((v63 as u64)) as *const u32).read_unaligned();
								(((v63 as u64)) as *mut u32).write_unaligned(v194.wrapping_add(v193));
								v197 = (v121 as u64);
								v198 = (v128 as u64);
								v201 = (v198.wrapping_sub(((v124 as u64))).leading_zeros() as u64);
								v205 = v197.wrapping_mul(((64u32.wrapping_sub(((v201 as u32))) as u64)));
								v206 = (((v61 as u64)) as *const u64).read_unaligned();
								(((v61 as u64)) as *mut u64).write_unaligned(v206.wrapping_add(v205));
								if v76 {
									v210 = v83.wrapping_add(1u32);
									if v76 {
										'b29: {
											v213 = v210.wrapping_mul(128u32);
											if v109 {
												v218 = v108;
												break 'b29;
											} else {
												v218 = a3;
												break 'b29;
											}
										}
										if ((v213 < v218)) {
											(v83, v84, v85, v86) = (v210, v160, v169, v178);
											continue 'l17;
										} else {
											(v103, v104, v105) = (v160, v169, v178);
											break 'b9;
										}
									} else {
										(v103, v104, v105) = (v160, v169, v178);
										break 'b9;
									}
								} else {
									(v103, v104, v105) = (v160, v169, v178);
									break 'b9;
								}
							}
						} else {
							(v103, v104, v105) = (v72, v73, v74);
							break 'b9;
						}
					} else {
						(v103, v104, v105) = (v72, v73, v74);
						break 'b9;
					}
				}
				if v76 {
					v223 = v71.wrapping_add(2048u32);
					if v76 {
						if ((v223 < a3)) {
							(v71, v72, v73, v74) = (v223, v103, v104, v105);
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v78 = (cx.fp as u64 + 23040);
	{ let f = [(v30 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v78 as u64) as *mut u8, 88); }
	return ;
}

/// `wave_retract_write_items`'s chunk of every lane.
pub(super) unsafe fn if74fc12de2ba46a3(cx: Cx) {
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
	ia3ade99626ba08a3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_clear_items`'s chunk of every lane.
pub(super) unsafe fn if7552d90b6b3d36f(cx: Cx) {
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
	i206dd4e685fa2c13(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_group`, called.
pub(super) unsafe fn if780d15932b1a1ba(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: u64;
	let mut v34: u32;
	v2 = k;
	v11 = (a3 as u64);
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = (v11.wrapping_mul(((v16 as u64))).wrapping_shr(35u64 as u32) as u32);
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = ((v25.wrapping_add(v20.wrapping_mul(64u32)) as u64)).wrapping_shl(32u64 as u32);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v29 | ((a3.wrapping_sub(v20.wrapping_mul(v34)) as u64))));
}

