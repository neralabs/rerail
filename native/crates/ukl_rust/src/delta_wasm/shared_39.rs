//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7fe2d340ca892697(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i1ac4a60d7d9b094f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `unheld_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7ff000b9777d2523(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v121: R<2>;
	let mut v123: u32;
	let mut v130: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v137: R<4>;
	let mut v138: i32;
	let mut v124: R<2>;
	let mut v127: R<4>;
	let mut v147: u32;
	'b3: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v21 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v4, a0, a1, a2);
		v22 = cne_r(v21, splat(4294967295u32 as u32));
		v23 = v22;
		v24 = and_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			v27 = fla((cx.fp as u64).wrapping_add(15616), 80);
			i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v24, a0, v21);
			v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v24, 80);
			v31 = ib33bad4290825e00(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v24, splat64(a0 as u64), splat(a1 as u32), v21, v27, a2);
			v32 = bsl_r(v24, v31, v22);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v22;
			break 'b3;
		}
	}
	'b8: {
		v37 = ceq_r(v35, R([vdupq_n_u32(0); 2]));
		v38 = and_r(v4, v37);
		v39 = bic_r(v4, v38);
		v40 = any(&v39);
		if v40 {
			'b9: {
				v42 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v39, a0, a1, a2);
				v43 = fla((cx.fp as u64).wrapping_add(15616), 80);
				i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v39, a0, v42);
				v45 = fla((cx.fp as u64).wrapping_add(27648), 80);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v39, 80);
				v47 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v39, v43, a2, splat(a5 as u32));
				v49 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v51 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v49 < v51)) {
					(v59, v60, v61, v62, v63, v64) = (v39, splat(0u32 as u32), splat(v49 as u32), splat(0u32 as u32), v38, v13);
					break 'b9;
				} else {
					(v59, v60, v61, v62, v63, v64) = (v39, splat(0u32 as u32), splat(v51 as u32), splat(0u32 as u32), v38, v13);
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v65 = any(&v59);
					if v65 {
						v71 = clt_r(v60, v61);
						v72 = and_r(v59, v71);
						v73 = any(&v72);
						if v73 {
							'b19: {
								v77 = R(core::array::from_fn(|r| vshlq_u32(add_r(v60, v61).0[r], vdupq_n_s32(-1))));
								v78 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v72, a3, v77, 0u32);
								v80 = eq64(v78, v47);
								v81 = and_r(v72, v80);
								v82 = any(&v81);
								if v82 {
									v86 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v87 = mul_r(splat(4u32 as u32), v77);
									v92 = ld_u32((0u64.wrapping_add((v86 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v81, v87), 1);
									v94 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v92.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v95 = and_r(v81, v94);
									v96 = bsl_r(v95, splat(0u32 as u32), v62);
									v97 = orr_r(v63, v95);
									v98 = bic_r(v81, v64);
									v99 = bic_r(v98, v97);
									v100 = orr_r(v64, v99);
									(v103, v104, v105) = (v100, v97, v96);
									break 'b19;
								} else {
									(v103, v104, v105) = (v64, v63, v62);
									break 'b19;
								}
							}
							v106 = bic_r(v72, v103);
							v107 = bic_r(v106, v104);
							v109 = lt64s(v78, v47);
							v110 = and_r(v107, v109);
							v111 = bic_r(v107, v109);
							v113 = bsl_r(v110, add_r(v77, splat(1u32 as u32)), v60);
							v114 = bsl_r(v111, v77, v61);
							(v59, v60, v61, v62, v63, v64) = (v107, v113, v114, v105, v104, v103);
							continue 'l9;
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				v67 = bic_r(v39, v63);
				v68 = any(&v67);
				if v68 {
					'b24: {
						if ((a6 != 0u64)) {
							'b27: {
								if v68 {
									if ((0u32 < a4)) {
										v123 = 0u32;
										'l28: loop {
											v124 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v67, a0, a1, a2);
											i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v67, a0, v124);
											cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v67, 80);
											v127 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v67, v43, a2, splat(v123 as u32));
											id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v67, a6, a7, v123, v127);
											if v68 {
												v147 = v123.wrapping_add(1u32);
												if v68 {
													if ((v147 < a4)) {
														v123 = v147;
														continue 'l28;
													} else {
														break 'b27;
													}
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v130 = ((-1i64 as i32) as u32);
							v132 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v133 = mul_r(splat(4u32 as u32), a7);
							v137 = add64(splat64(a6 as u64), add64(splat64(v132 as u64), cat_w(v133, R([vdupq_n_u32(0); 2]))));
							v138 = (v130 as i32);
							{ let i = words2(v133); stj_u32(v67, splat(v138 as u32), |j| ((0u64.wrapping_add((v132 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v67, a6, a7, v138);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v121 = bsl_r(v67, splat(1u32 as u32), v62);
					v55 = v121;
					break 'b8;
				} else {
					v55 = v62;
					break 'b8;
				}
			}
		} else {
			v55 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v55;
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i802477b4cda94e39(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) {
	let mut v3: R<2>;
	let mut v13: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 2])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 2]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<2, 4>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<2, 4>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 2]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<2, 4>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<2, 4>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `ch_stratum`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i802734b2d84d8f1a(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v18: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		if ((v8 == 4294967295u32)) {
			v18 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v12 = i27ed3a9a2d21a77d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, v8, 0u32, a1);
			v14 = ceq_r(v12, splat(4294967295u32 as u32));
			v15 = bic_r(v0, v14);
			v16 = any(&v15);
			if v16 {
				v20 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v15, a0, v8, v12);
				v21 = fla((cx.fp as u64).wrapping_add(14592), 80);
				i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v15, a0, v20);
				v23 = fla((cx.fp as u64).wrapping_add(26624), 80);
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v15, 80);
				v25 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v15, v21, v12, splat(1u32 as u32));
				v27 = bsl_r(v15, (lo::<2, 4>(v25)), splat(4294967295u32 as u32));
				v18 = v27;
				break 'b3;
			} else {
				v18 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v18;
}

/// `rr_lang_name`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8033b2ea833f4286(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (cx.fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (cx.fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (cx.fp as u64).wrapping_add(1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (cx.fp as u64).wrapping_add(1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (cx.fp as u64).wrapping_add(2560);
	core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 24);
	return ;
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i803aa747e981cb81(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `phase_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i803bf3fb1a0c9597(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v3: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v168: bool;
	let mut v201: u32;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: u32;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v198: u32;
	v3 = k;
	v29 = lda_u64(a1, v3);
	v31 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v32 = 4u32.wrapping_mul(a3);
	v36 = lda_u32(add64(v29, cat_w(add_r(v31, splat(v32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v37 = lda_u64(a1, v3);
	v39 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v43 = lda_u32(add64(v37, cat_w(add_r(v39, splat(v32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	(v45, v46, v47) = (0u32, v36, v43);
	'l1: loop {
		'b6: {
			v50 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v45) as u32), a4);
			v52 = clt_r(add_r(splat(v45 as u32), a4), splat(64u32 as u32));
			v53 = v52;
			v54 = and_r(v3, v53);
			v56 = lda_u32(add64(a0, splat64(212u64 as u64)), v54);
			v59 = and_r(v52, clt_r(v50, v56));
			v60 = and_r(v3, v59);
			v61 = bic_r(v3, v59);
			v62 = lda_u64(a1, v60);
			v64 = lda_u32(add64(a1, splat64(24u64 as u64)), v60);
			v65 = mul_r(splat(4u32 as u32), v50);
			v69 = lda_u32(add64(v62, cat_w(add_r(v64, v65), R([vdupq_n_u32(0); 2]))), v60);
			v70 = bsl_r(v61, splat((0i64 as i32) as u32), v69);
			v71 = fla((cx.fp as u64).wrapping_add(11520), 8);
			v73 = cne_r(v70, splat((0i64 as i32) as u32));
			v74 = bic_r(v3, v73);
			v75 = bsl_r(v74, splat(0u32 as u32), splat(1u32 as u32));
			v76 = fla((cx.fp as u64).wrapping_add(11776), 8);
			i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v75, a4, a5, a6);
			v78 = fla((cx.fp as u64).wrapping_add(17408), 8);
			cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(11776), &v3, 8);
			v81 = fla((cx.fp as u64).wrapping_add(12032), 8);
			v82 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v70.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
			v83 = v82;
			v84 = bic_r(v3, v83);
			v85 = bsl_r(v84, splat(0u32 as u32), splat(1u32 as u32));
			v86 = fla((cx.fp as u64).wrapping_add(12288), 8);
			i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v85, a4, a5, a6);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(12288), &v3, 8);
			v90 = and_r(v3, v73);
			v91 = any(&v90);
			if v91 {
				'b7: {
					v93 = ld_u32(((cx.fp as u64).wrapping_add(11520)) as *const u8, iota(0), 8);
					v94 = add_r(v46, v93);
					v95 = ld_u32(((cx.fp as u64).wrapping_add(12032)) as *const u8, iota(0), 8);
					v96 = add_r(v47, v95);
					v97 = lda_u64(a1, v90);
					v98 = lda_u64(a1, v90);
					v100 = lda_u32(add64(a1, splat64(16u64 as u64)), v90);
					v102 = lda_u32(add64(a1, splat64(20u64 as u64)), v90);
					v104 = lda_u32(add64(v98, splat64(16u64 as u64)), v90);
					v106 = cne_r(v104, splat(0u32 as u32));
					v107 = bic_r(v90, v106);
					v112 = lda_u32(add64(v97, cat_w(add_r(bsl_r(v107, v100, v102), v65), R([vdupq_n_u32(0); 2]))), v90);
					v113 = lda_u64(a1, v90);
					v115 = lda_u32(add64(a1, splat64(36u64 as u64)), v90);
					v116 = mul_r(splat(4u32 as u32), v94);
					sta_u32(add64(v113, cat_w(add_r(v115, v116), R([vdupq_n_u32(0); 2]))), v90, v112);
					v121 = lda_u64(a1, v90);
					v123 = lda_u32(add64(a1, splat64(40u64 as u64)), v90);
					v126 = add64(v121, cat_w(add_r(v123, v116), R([vdupq_n_u32(0); 2])));
					v127 = bic_r(v90, v83);
					sta_u32(v126, v90, bsl_r(v127, splat(4294967295u32 as u32), splat(1u32 as u32)));
					v130 = lda_u64(a1, v90);
					v132 = lda_u32(add64(a1, splat64(48u64 as u64)), v90);
					sta_u32(add64(v130, cat_w(add_r(v132, v116), R([vdupq_n_u32(0); 2]))), v90, v96);
					v137 = and_r(v90, v83);
					v138 = add64(a0, splat64(184u64 as u64));
					v139 = lda_u64(v138, v137);
					v141 = lda_u32(add64(v139, splat64(12u64 as u64)), v137);
					v144 = and_r(v82, cne_r(v141, splat(0u32 as u32)));
					v145 = and_r(v90, v144);
					v146 = bic_r(v90, v144);
					v147 = any(&v145);
					if v147 {
						v158 = lda_u64(a1, v145);
						v160 = lda_u32(add64(a1, splat64(60u64 as u64)), v145);
						sta_u32(add64(v158, cat_w(add_r(v160, mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 2]))), v145, v112);
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v168 = any(&v146);
				if v168 {
					v170 = and_r(v146, v83);
					v171 = any(&v170);
					if v171 {
						v174 = lda_u64(v138, v170);
						v176 = lda_u32(add64(v174, splat64(0u64 as u64)), v170);
						(v179, v180) = (v170, 0u32);
						'l18: loop {
							v181 = any(&v179);
							if v181 {
								v184 = clt_r(splat(v180 as u32), v176);
								v185 = and_r(v179, v184);
								v186 = any(&v185);
								if v186 {
									v190 = lda_u64(add64(a2, splat64(336u64 as u64)), v185);
									v191 = lo::<2, 4>(v190);
									v192 = i8a3057969e2d9b17(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v185, a0, v112, splat(v180 as u32));
									v193 = add_r(v191, splat(40u32 as u32));
									v195 = id8e2f51787260abc(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v185, a2, v193, v96, v180, v192);
									if v186 {
										v198 = v180.wrapping_add(1u32);
										(v179, v180) = (v185, v198);
										continue 'l18;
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
		v150 = fla((cx.fp as u64).wrapping_add(11524), 8);
		v151 = ld_u32(((cx.fp as u64).wrapping_add(11524)) as *const u8, iota(0), 8);
		v152 = add_r(v46, v151);
		v153 = fla((cx.fp as u64).wrapping_add(12036), 8);
		v154 = ld_u32(((cx.fp as u64).wrapping_add(12036)) as *const u8, iota(0), 8);
		v155 = add_r(v47, v154);
		v156 = any(&v3);
		if v156 {
			v201 = v45.wrapping_add(a5);
			if v156 {
				if ((v201 < 64u32)) {
					(v45, v46, v47) = (v201, v152, v155);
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

/// `by_cols`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i805a54a1676f9369(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v20: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = false;
		v10 = (cx.fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 104);
		v12 = (cx.fp as u64).wrapping_add(96);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
			'l3: loop {
				v20 = v10.wrapping_add(80u64);
				v23 = v20.wrapping_add((((v17 as u64)).wrapping_mul(4u64)));
				v24 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v25 = i9125e6158710df37(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v16, v10, a1, v24);
				v26 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v27 = i9125e6158710df37(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v16, v10, a2, v26);
				v29 = ne64(v25, v27);
				v30 = and_r(v16, v29);
				v32 = bsl_r(v30, lt64s(v25, v27), v18);
				v33 = orr_r(v19, v30);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v45 = v17.wrapping_add(1u32);
					if v35 {
						v48 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v16, v17, v18, v19) = (v34, v45, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v5, splat(if v9 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v0, v37);
	return bsl_r(v39, clt_r(a1, a2), v38);
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80773521b250bf55(cx: Cx, k: R<2>, a0: R<4>, a1: u64) -> R<4> {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v2 = k;
	v7 = shr64(a0, (32u64 as u32) % 64);
	v8 = and_r(a0, splat64(4294967295u64 as u64));
	v9 = a1.wrapping_shr(32u64 as u32);
	v10 = (a1 & 4294967295u64);
	v11 = ne64(v7, splat64(0u64 as u64));
	v14 = and_r(v11, splat(if ((v9 != 0u64)) { u32::MAX } else { 0 }));
	v15 = and_r(v2, v14);
	v16 = bic_r(v2, v15);
	v17 = mul64(v7, splat64(v10 as u64));
	v19 = add64(v17, mul64(v8, splat64(v9 as u64)));
	v21 = lt64(splat64(4294967295u64 as u64), v19);
	v22 = and_r(v16, v21);
	v23 = orr_r(v15, v22);
	v24 = bic_r(v16, v23);
	v25 = mul64(v8, splat64(v10 as u64));
	v27 = add64(v25, shl64(v19, (32u64 as u32) % 64));
	v29 = lt64(v27, v25);
	v30 = bic_r(v24, v29);
	return bsl_w(v24, bsl_w(v30, v27, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
}

/// `wv_ends_here`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80a15448b62f637f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: bool;
	let mut v27: bool;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = ida31f755c971c697(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 6u32);
		if v24 {
			v29 = v24;
			break 'b3;
		} else {
			v27 = (v23 == 8u32);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `cache_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i80dbb8799c706199(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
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
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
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
			v32 = i2a9d3e5bddec47bb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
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
						v55 = idb1fe969baa08339(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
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

/// `rel_claim_rows`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i810b7efbb00caf59(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v25: bool;
	let mut v26: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v76: u32;
	let mut v77: bool;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v187: u64;
	let mut v188: u32;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v87: R<2>;
	let mut v88: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v92: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v142: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v164: u32;
	let mut v123: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v167: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v134: u32;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v25 = false;
		v26 = a3.wrapping_add(40u32);
		v30 = (((a0.wrapping_add(((v26.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(((v26.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = v26.wrapping_add(24u32);
		v38 = (((v35 & ((!7u32)))) as i64);
		v41 = (((a0.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v48 = a0.wrapping_add(((v26.wrapping_add(12u32) as u64)));
		v49 = (((v48 as u64)) as *const u32).read_unaligned();
		v50 = v49.checked_div(4u32).unwrap_or(0);
		v53 = 1u64.wrapping_shl(((v50 as u64)) as u32).wrapping_sub(1u64);
		v54 = (v30 as u64);
		v55 = v53.wrapping_shl(v54 as u32);
		v57 = (v49.checked_rem(4u32).unwrap_or(0) as u64);
		v63 = v55.wrapping_add(v57.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v50).wrapping_sub(2u32) as u64)) as u32)));
		v64 = (a4 as u64);
		if ((v63 < v64)) {
			(v67, v68, v69, v70) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v76 = (1u64.wrapping_shl(((v30.wrapping_add(v68.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64)) as u32) as u32);
					v77 = any(&v67);
					if v77 {
						if ((0u32 < v34)) {
							(v87, v88, v89, v90) = (v67, 0u32, v69, v70);
							'l13: loop {
								'b19: {
									v92 = v45.wrapping_add(v88.wrapping_mul(776u32));
									v96 = (((base_on(&v87, (a0.wrapping_add(((v92.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v97 = v76.wrapping_mul(v96);
									if ((v97 >= 16384u32)) {
										v113 = 16384u32;
										break 'b19;
									} else {
										v113 = 64u32;
										break 'b19;
									}
								}
								'b26: {
									v114 = i0ea8af255f7529e4(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v87, a1, a2, v97, v113);
									v116 = ceq_r(v114, splat(4294967295u32 as u32));
									v117 = and_r(v87, v116);
									v118 = bsl_r(v117, splat(if false { u32::MAX } else { 0 }), v89);
									v119 = orr_r(v90, v117);
									v120 = bic_r(v87, v119);
									v121 = any(&v120);
									if v121 {
										v123 = v92.wrapping_add(8u32);
										v127 = a0.wrapping_add(((v123.wrapping_add(8u32.wrapping_mul(v68)) as u64)));
										v128 = cat_w(v114, R([vdupq_n_u32(0); 2]));
										(((v127 as u64)) as *mut i64).write_unaligned((l64(sub64(v128, splat64(((v92 as i64)) as u64)))[last(&v120)] as i64));
										break 'b26;
									} else {
										break 'b26;
									}
								}
								if v121 {
									v134 = v88.wrapping_add(1u32);
									if v121 {
										if ((v134 < v34)) {
											(v87, v88, v89, v90) = (v120, v134, v118, v119);
											continue 'l13;
										} else {
											(v100, v101) = (v119, v118);
											break 'b11;
										}
									} else {
										(v100, v101) = (v119, v118);
										break 'b11;
									}
								} else {
									(v100, v101) = (v119, v118);
									break 'b11;
								}
							}
						} else {
							(v100, v101) = (v70, v69);
							break 'b11;
						}
					} else {
						(v100, v101) = (v70, v69);
						break 'b11;
					}
				}
				'b18: {
					v102 = bic_r(v67, v100);
					v103 = any(&v102);
					if v103 {
						v142 = v68.wrapping_add(1u32);
						(((v48 as u64)) as *mut u32).write_unaligned(v142);
						v146 = a0.wrapping_add(((v26.wrapping_add(4u32) as u64)));
						v147 = v142.checked_div(4u32).unwrap_or(0);
						v151 = 1u64.wrapping_shl(((v147 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v153 = (v142.checked_rem(4u32).unwrap_or(0) as u64);
						(((v146 as u64)) as *mut u32).write_unaligned(((v151.wrapping_add(v153.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v147).wrapping_sub(2u32) as u64)) as u32))) as u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				if v103 {
					v164 = v68.wrapping_add(1u32);
					if v103 {
						v167 = v164.checked_div(4u32).unwrap_or(0);
						v171 = 1u64.wrapping_shl(((v167 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v173 = (v164.checked_rem(4u32).unwrap_or(0) as u64);
						if ((v171.wrapping_add(v173.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v167).wrapping_sub(2u32) as u64)) as u32))) < v64)) {
							(v67, v68, v69, v70) = (v102, v164, v101, v100);
							continue 'l3;
						} else {
							(v79, v80) = (v100, v101);
							break 'b4;
						}
					} else {
						(v79, v80) = (v100, v101);
						break 'b4;
					}
				} else {
					(v79, v80) = (v100, v101);
					break 'b4;
				}
			}
		} else {
			(v79, v80) = (v14, splat(if v25 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v81 = bic_r(v4, v79);
		v82 = any(&v81);
		if v82 {
			v187 = a0.wrapping_add(((v26.wrapping_add(0u32) as u64)));
			v188 = (((v187 as u64)) as *const u32).read_unaligned();
			(((v187 as u64)) as *mut u32).write_unaligned(v188.wrapping_add(a4));
			v191 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v80);
			v194 = v191;
			break 'b12;
		} else {
			v194 = v80;
			break 'b12;
		}
	}
	return v194;
}

/// `ix_place_pass`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i810fdd53181bdf48(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, a4, a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, a4);
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i07648013cea987d7(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `src_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i81444db4c39c0ee1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v6: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v30: R<4>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: u32;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v60: u64;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: u32;
	let mut v67: R<4>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v71: R<4>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v75: R<4>;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v86: u32;
	let mut v90: R<4>;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: R<2>;
	let mut v97: u32;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: bool;
	let mut v118: R<4>;
	let mut v123: u32;
	let mut v126: u32;
	v6 = k;
	v21 = fla((cx.fp as u64).wrapping_add(6400), 216);
	cpy(at((cx.fp as u64).wrapping_add(6400), iota(0), 216), [(a0 as u64); 8], &v6, 176);
	v23 = fla((cx.fp as u64).wrapping_add(6584), 216);
	v25 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v26 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v25);
	{ let i = words2(iota(0)); stj_u64(v6, splat64(v26.wrapping_add(432u64) as u64), |j| (((cx.fp as u64).wrapping_add(6584)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	if a3 {
		v30 = fla((cx.fp as u64).wrapping_add(6576), 216);
		v32 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v33 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v32);
		{ let i = words2(iota(0)); stj_u64(v6, splat64(v33 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v35 = fla((cx.fp as u64).wrapping_add(6592), 216);
		v36 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		{ let i = words2(iota(0)); stj_u64(v6, add64(v36, splat64(344u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(6608), 216);
		v40 = (((a2 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v6, splat(v40 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v42 = fla((cx.fp as u64).wrapping_add(6612), 216);
		v43 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 216);
		v45 = lda_u32(add64(v43, splat64(336u64 as u64)), v6);
		v47 = lda_u32(add64(v43, splat64(332u64 as u64)), v6);
		v49 = clt_r(v45, v47);
		v50 = bic_r(v6, v49);
		{ let i = words2(iota(0)); stj_u32(v6, bsl_r(v50, v47, v45), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v53 = fla((cx.fp as u64).wrapping_add(6600), 216);
		{ let i = words2(iota(0)); stj_u32(v6, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v55 = fla((cx.fp as u64).wrapping_add(6604), 216);
		{ let i = words2(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v57 = fla((cx.fp as u64).wrapping_add(19968), 216);
		cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
		return ;
	} else {
		'b5: {
			v60 = (cx.fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v60 as u64) as *mut u8, 20);
			v62 = fla((cx.fp as u64).wrapping_add(6576), 216);
			{ let i = words2(iota(0)); stj_u64(v6, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v64 = fla((cx.fp as u64).wrapping_add(6600), 216);
			v65 = (((v60 as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v6, splat(v65 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v67 = fla((cx.fp as u64).wrapping_add(6604), 216);
			v68 = (cx.fp as u64).wrapping_add(13316);
			v69 = (((v68 as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v6, splat(v69 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v71 = fla((cx.fp as u64).wrapping_add(6608), 216);
			v72 = (cx.fp as u64).wrapping_add(13320);
			v73 = (((v72 as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v6, splat(v73 as u32), |j| (((cx.fp as u64).wrapping_add(6608)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v75 = fla((cx.fp as u64).wrapping_add(6592), 216);
			v76 = (((v60 as u64)) as *const u32).read_unaligned();
			v77 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v76);
			v78 = (((v60 as u64)) as *const u32).read_unaligned();
			v79 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v78);
			v81 = (((v79.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v81 == 810440018u32)) {
				v86 = 344u32;
				break 'b5;
			} else {
				v86 = 432u32;
				break 'b5;
			}
		}
		'b9: {
			{ let i = words2(iota(0)); stj_u64(v6, splat64(v77.wrapping_add(((v86 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(6612), 216);
			{ let i = words2(iota(0)); stj_u32(v6, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v92 = (((v60 as u64)) as *const u32).read_unaligned();
			v93 = (((v68 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v93)) {
				(v96, v97) = (splat(v92 as u32), 0u32);
				'l8: loop {
					v98 = fla((cx.fp as u64).wrapping_add(14592), 80);
					v99 = fla((cx.fp as u64).wrapping_add(17152), 80);
					i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, a0, v96);
					v101 = fla((cx.fp as u64).wrapping_add(35840), 80);
					cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(35840), &v6, 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(17152), &v6, 80);
					v105 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v107 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v109 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v110 = sub_r(v107, v105);
					v111 = i73dc42a164bd9452(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v6, v98);
					v112 = add_r(v110, v111);
					v113 = ld_u32(((cx.fp as u64).wrapping_add(6612)) as *const u8, iota(0), 216);
					{ let i = words2(iota(0)); stj_u32(v6, add_r(v113, v112), |j| (((cx.fp as u64).wrapping_add(6612)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					v116 = any(&v6);
					if v116 {
						v123 = v97.wrapping_add(1u32);
						if v116 {
							v126 = (((v68 as u64)) as *const u32).read_unaligned();
							if ((v123 < v126)) {
								(v96, v97) = (v109, v123);
								continue 'l8;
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
			} else {
				break 'b9;
			}
		}
		v118 = fla((cx.fp as u64).wrapping_add(19968), 216);
		cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(6400), &v6, 216);
		return ;
	}
}

/// `sk_byte`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i815f24177b7fec2a(cx: Cx, k: R<2>, a0: u64) -> u8 {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v25: u8;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u8;
	'b3: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = (((v8 as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 >= v11)) {
			(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v25 = 0u8;
			break 'b3;
		} else {
			v17 = (((a0 as u64)) as *const u64).read_unaligned();
			v18 = (((v8 as u64)) as *const u32).read_unaligned();
			(((v8 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(1u32));
			v23 = (((v17.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `kill_rank`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8173d0030edb44bd(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = icc675475d89395b3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `merge_ranges_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i819ae68972eec508(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u64;
	let mut v121: R<4>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v139: R<4>;
	let mut v143: R<4>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v181: R<4>;
	let mut v183: R<4>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	v6 = k;
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(100864);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i9259c3eb7fbfa711(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v6, a5, a3, a27);
	v56 = ceq_r(v54, splat(4294967295u32 as u32));
	v57 = and_r(v6, v56);
	v58 = bic_r(v6, v57);
	v59 = any(&v58);
	if v59 {
		'b5: {
			v61 = (words2(v54)[first(&v58) & 7] as u32);
			v62 = ibe1fddae42840961(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v58, a5, a3, v61);
			v64 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
			v65 = mul_r(v54, v64);
			v68 = add64(splat64(a1 as u64), mul64(cat_w(v65, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v70 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
			v73 = add64(splat64(a2 as u64), cat_w(mul_r(v54, v70), R([vdupq_n_u32(0); 2])));
			v77 = mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
			v79 = mul64(cat_w(v77, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
			v80 = add64(splat64(a4 as u64), v79);
			v81 = add64(splat64(a5 as u64), v79);
			v84 = add_r(mul_r(sub_r(splat(a27 as u32), v62), splat(8u32 as u32)), a28);
			v85 = lda_u32(a3, v58);
			v90 = lda_u32(add64(v80, mul64(cat_w(add_r(splat(0u32 as u32), v85), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v58);
			v91 = cge_r(v84, v90);
			v92 = v91;
			v93 = bic_r(v58, v92);
			v94 = any(&v93);
			if v94 {
				v98 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v93, v77), 4);
				v99 = cne_r(v98, splat(0u32 as u32));
				v100 = v99;
				v101 = bic_r(v93, v100);
				v103 = ld_u32(base_on(&v101, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v101, v77), 4);
				v106 = bsl_r(v93, orr_r(v99, cne_r(v103, splat(0u32 as u32))), v91);
				v109 = v106;
				break 'b5;
			} else {
				v109 = v91;
				break 'b5;
			}
		}
		v110 = v109;
		v111 = and_r(v58, v110);
		v112 = orr_r(v57, v111);
		v113 = bic_r(v58, v112);
		v114 = any(&v113);
		if v114 {
			'b10: {
				v116 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v117 = fla((cx.fp as u64).wrapping_add(26880), 216);
				v118 = (l64(v68)[first(&v113) & 7] as u64);
				v119 = (l64(v73)[first(&v113) & 7] as u64);
				i81444db4c39c0ee1(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v48, v118, v119, false);
				v121 = fla((cx.fp as u64).wrapping_add(103936), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(103936), &v113, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v113, 216);
				v125 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v126 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v127 = add64(v68, splat64(4u64 as u64));
				v128 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v113, v65), 4);
				v129 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v48, v128);
				v130 = fla((cx.fp as u64).wrapping_add(35840), 64);
				v131 = (l64(v129)[first(&v113) & 7] as u64);
				v133 = eq64(v129, splat64(v131 as u64));
				v134 = bic_r(v113, v133);
				v135 = any(&v134);
				if v135 {
					i4899fe51838f4ccf(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v129, v125);
					v139 = fla((cx.fp as u64).wrapping_add(87040), 64);
					cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(87040), &v113, 64);
					break 'b10;
				} else {
					ief1b1165bfe1b058(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v131, v125);
					v143 = fla((cx.fp as u64).wrapping_add(87040), 64);
					cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(87040), &v113, 64);
					break 'b10;
				}
			}
			'b13: {
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v113, 64);
				v148 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v149 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v113, v65), 4);
				v150 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v48, v149);
				v151 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v153 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v113, v65), 4);
				v154 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v48, v153);
				v155 = fla((cx.fp as u64).wrapping_add(83968), 64);
				cpyb((cx.fp as u64).wrapping_add(83968), (cx.fp as u64).wrapping_add(33792), &v113, 64);
				v157 = ld_u64(((cx.fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
				v159 = lda_u32(add64(v157, splat64(4u64 as u64)), v113);
				v160 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i84b44fb37cc81e53(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v154, v116, v159);
				v162 = fla((cx.fp as u64).wrapping_add(110080), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(110080), &v113, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v113, 104);
				v166 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v168 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v169 = fla((cx.fp as u64).wrapping_add(83968), 216);
				cpyb((cx.fp as u64).wrapping_add(83968), (cx.fp as u64).wrapping_add(19968), &v113, 216);
				v171 = fla((cx.fp as u64).wrapping_add(84152), 216);
				v172 = ld_u64(((cx.fp as u64).wrapping_add(84152)) as *const u8, iota(0), 216);
				v174 = lda_u32(add64(v172, splat64(0u64 as u64)), v113);
				v177 = clt_r(v84, add_r(v174, splat(8u32 as u32)));
				v178 = and_r(v113, v177);
				v179 = any(&v178);
				if v179 {
					v181 = fla((cx.fp as u64).wrapping_add(44800), 288);
					ib373bfe992dac104(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v178, v116, v150);
					v183 = fla((cx.fp as u64).wrapping_add(109056), 288);
					cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(109056), &v178, 288);
					i45133918a72ffedb(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v178, v150, v151, v181, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v188 = fla((cx.fp as u64).wrapping_add(54016), 216);
			i9b99187d01bd97ca(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v116);
			v190 = fla((cx.fp as u64).wrapping_add(99840), 216);
			cpyb((cx.fp as u64).wrapping_add(54016), (cx.fp as u64).wrapping_add(99840), &v113, 216);
			v192 = ld_u32(((cx.fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
			v193 = fla((cx.fp as u64).wrapping_add(60928), 216);
			i9b99187d01bd97ca(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v113, v116);
			cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(99840), &v113, 216);
			v197 = ld_u32(((cx.fp as u64).wrapping_add(60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v198 = add_r(v192, v197);
			cpyb((cx.fp as u64).wrapping_add(83968), (cx.fp as u64).wrapping_add(33792), &v113, 64);
			v200 = ld_u64(((cx.fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
			v202 = lda_u32(add64(v200, splat64(4u64 as u64)), v113);
			v205 = clt_r(v84, mul_r(v198, v202));
			v206 = and_r(v113, v205);
			v207 = any(&v206);
			if v207 {
				v209 = fla((cx.fp as u64).wrapping_add(67840), 480);
				ia02bf9809737fde7(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v206, v116, v150);
				v211 = fla((cx.fp as u64).wrapping_add(121344), 480);
				cpyb((cx.fp as u64).wrapping_add(67840), (cx.fp as u64).wrapping_add(121344), &v206, 480);
				v214 = lda_u32(add64(v148, splat64(36u64 as u64)), v206);
				v216 = cne_r(v214, splat(0u32 as u32));
				v217 = bic_r(v206, v216);
				i370eae3089d8ffd8(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v206, v150, v151, v209, bsl_r(v217, v166, v168), v84);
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

/// `runs_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i81a209ee110aa96a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<4>;
	v0 = k;
	v10 = (l64(a0)[first(&v0) & 7] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v0);
			v24 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 2]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
			sta_u32(v48, v29, (lo::<2, 4>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		i9e88467719bc5898(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
		return ;
	}
}

/// `semi_change_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i81ced67ee9776f7f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `killed_above`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i81ef3b787f398e59(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: i32;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: u32;
	'b4: {
		v2 = k;
		v10 = 0i32;
		v14 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
		v15 = i064df1aabec4223f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v14, a3);
		v17 = ceq_r(v15, R([vdupq_n_u32(0); 2]));
		v18 = and_r(v2, v17);
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(if true { u32::MAX } else { 0 }), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(splat(v27 as u32), a1);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							'b12: {
								v45 = add64(a0, splat64((((v27 as u64)).wrapping_mul(80u64)) as u64));
								v46 = fla((cx.fp as u64).wrapping_add(2048), 80);
								cpy(at((cx.fp as u64).wrapping_add(2048), iota(0), 80), l64(v45), &v39, 80);
								v48 = fla((cx.fp as u64).wrapping_add(4608), 80);
								cpy(at((cx.fp as u64).wrapping_add(4608), iota(0), 80), l64(v14), &v39, 80);
								v50 = fla((cx.fp as u64).wrapping_add(2112), 80);
								v51 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(2112)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
								v52 = v51;
								v53 = and_r(v39, v52);
								v54 = bic_r(v39, v52);
								v55 = any(&v53);
								if v55 {
									v58 = i5031cc834addbcae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, v46, v48, a3);
									v60 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v58.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v63 = v60;
									break 'b12;
								} else {
									v63 = splat(v10 as u32);
									break 'b12;
								}
							}
							'b15: {
								v64 = any(&v54);
								if v64 {
									v66 = icdc636a0fa74017b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v54, v46, a2, a3);
									v68 = bsl_r(v54, and_r(v66, splat(1)), v63);
									v71 = v68;
									break 'b15;
								} else {
									v71 = v63;
									break 'b15;
								}
							}
							v73 = cne_r(v71, R([vdupq_n_u32(0); 2]));
							v74 = and_r(v39, v73);
							v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v28);
							v76 = orr_r(v29, v74);
							v77 = bic_r(v39, v76);
							v78 = any(&v77);
							if v78 {
								v80 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v77, v80, v75, v76);
								continue 'l3;
							} else {
								(v32, v33) = (v76, v75);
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
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(if false { u32::MAX } else { 0 }), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v24;
}

/// `extra_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8201f3a8107350d9(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v42: u8;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: u32;
	let mut v56: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (0u32, a1, v5, v11);
			'l3: loop {
				'b9: {
					v21 = 64u32.wrapping_add(v16.wrapping_mul(16u32));
					v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v24 == 32u32)) {
						v35 = v17.wrapping_sub(1u32);
						if ((v17 == 0u32)) {
							v42 = (((a0.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u8).read_unaligned();
							v43 = (v42 as u32);
							v44 = orr_r(v18, v1);
							(v47, v48, v49) = (v44, v35, v43);
							break 'b9;
						} else {
							(v47, v48, v49) = (v18, v35, v19);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v18, v17, v19);
						break 'b9;
					}
				}
				v50 = bic_r(v1, v47);
				v51 = any(&v50);
				if v51 {
					v53 = v16.wrapping_add(1u32);
					if v51 {
						v56 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v53 < v56)) {
							(v16, v17, v18, v19) = (v53, v48, v47, v49);
							continue 'l3;
						} else {
							(v27, v28, v29) = (v47, v48, v49);
							break 'b4;
						}
					} else {
						(v27, v28, v29) = (v47, v48, v49);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v47, v48, v49);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v5, a1, v11);
			break 'b4;
		}
	}
	v30 = bic_r(v1, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `ch_projects`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i82956a2cc830246d(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v16: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: u32;
	let mut v36: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: bool;
	let mut v40: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v55: u32;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: R<2>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v78: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v193: u32;
	let mut v110: u32;
	let mut v100: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v117: bool;
	let mut v185: u32;
	let mut v135: bool;
	let mut v119: u32;
	let mut v129: bool;
	let mut v123: u32;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v142: u32;
	let mut v146: u32;
	let mut v147: bool;
	let mut v150: bool;
	let mut v181: bool;
	let mut v182: R<2>;
	let mut v155: u32;
	let mut v159: u32;
	let mut v160: bool;
	let mut v163: bool;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v167: u32;
	let mut v170: bool;
	let mut v174: bool;
	let mut v177: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = false;
		v20 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = a1.wrapping_add(48u32);
		v22 = (0u32 < v20);
		if v22 {
			(v24, v25) = (v21, 0u32);
			'l3: loop {
				v29 = (((a0.wrapping_add(((v24.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v33 = v24.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v29))));
				v34 = any(&v3);
				if v34 {
					v44 = v25.wrapping_add(1u32);
					if v34 {
						if ((v44 < v20)) {
							(v24, v25) = (v33, v44);
							continue 'l3;
						} else {
							v36 = v33;
							break 'b4;
						}
					} else {
						v36 = v33;
						break 'b4;
					}
				} else {
					v36 = v33;
					break 'b4;
				}
			}
		} else {
			v36 = v21;
			break 'b4;
		}
	}
	'b12: {
		v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v22 {
			(v52, v53, v54, v55) = (v21, v10, v16, 0u32);
			'l11: loop {
				'b18: {
					v58 = (((a0.wrapping_add(((v52 as u64))) as u64)) as *const u32).read_unaligned();
					v62 = (((a0.wrapping_add(((v52.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v62)) {
						(v72, v73, v74) = (0u32, v53, v54);
						'l17: loop {
							'b35: {
								'b25: {
									v78 = v52.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v72))));
									v80 = a0.wrapping_add(((v78 as u64)));
									v81 = (((v80 as u64)) as *const u32).read_unaligned();
									if ((v81 == 6u32)) {
										'b28: {
											if ((v58 == 1u32)) {
												break 'b28;
											} else {
												if ((v58 == 2u32)) {
													break 'b28;
												} else {
													break 'b25;
												}
											}
										}
										v100 = orr_r(v73, v3);
										(v95, v96) = (v100, true);
										break 'b35;
									} else {
										break 'b25;
									}
								}
								v110 = (((v80 as u64)) as *const u32).read_unaligned();
								if ((v110 != 1u32)) {
									(v95, v96) = (v73, v74);
									break 'b35;
								} else {
									if ((v58 == 9u32)) {
										(v95, v96) = (v73, v74);
										break 'b35;
									} else {
										'b44: {
											v117 = (0u32 < v40);
											if v117 {
												v135 = true;
												break 'b44;
											} else {
												v135 = v117;
												break 'b44;
											}
										}
										'b50: {
											if v135 {
												v119 = 0u32;
												'l49: loop {
													'b55: {
														v123 = v36.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v119))));
														v126 = (((a0.wrapping_add(((v123 as u64))) as u64)) as *const u32).read_unaligned();
														v127 = (v126 == 2u32);
														if v127 {
															v142 = (((a0.wrapping_add(((v123.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v146 = (((a0.wrapping_add(((v78.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v147 = (v142 == v146);
															v150 = v147;
															break 'b55;
														} else {
															v150 = v127;
															break 'b55;
														}
													}
													'b58: {
														if v150 {
															v155 = (((a0.wrapping_add(((v123.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v159 = (((a0.wrapping_add(((v78.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v160 = (v155 == v159);
															v163 = v160;
															break 'b58;
														} else {
															v163 = v150;
															break 'b58;
														}
													}
													v164 = bic_r(v3, v73);
													v165 = any(&v164);
													if v165 {
														v167 = v119.wrapping_add(1u32);
														if v165 {
															'b65: {
																v170 = (v167 < v40);
																if v170 {
																	v174 = if any(&v164) { ((!v163)) } else { v170 };
																	v177 = v174;
																	break 'b65;
																} else {
																	v177 = v170;
																	break 'b65;
																}
															}
															if v177 {
																v119 = v167;
																continue 'l49;
															} else {
																v129 = v163;
																break 'b50;
															}
														} else {
															v129 = v163;
															break 'b50;
														}
													} else {
														v129 = v163;
														break 'b50;
													}
												}
											} else {
												v129 = false;
												break 'b50;
											}
										}
										v130 = bic_r(v3, v73);
										if ((!v129)) {
											v181 = if any(&v130) { true } else { v74 };
											v182 = orr_r(v73, v130);
											(v95, v96) = (v182, v181);
											break 'b35;
										} else {
											(v95, v96) = (v73, v74);
											break 'b35;
										}
									}
								}
							}
							v97 = bic_r(v3, v95);
							v98 = any(&v97);
							if v98 {
								v185 = v72.wrapping_add(1u32);
								if v98 {
									if ((v185 < v62)) {
										(v72, v73, v74) = (v185, v95, v96);
										continue 'l17;
									} else {
										(v84, v85) = (v95, v96);
										break 'b18;
									}
								} else {
									(v84, v85) = (v95, v96);
									break 'b18;
								}
							} else {
								(v84, v85) = (v95, v96);
								break 'b18;
							}
						}
					} else {
						(v84, v85) = (v53, v54);
						break 'b18;
					}
				}
				v89 = v52.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v62))));
				v90 = bic_r(v3, v84);
				v91 = any(&v90);
				if v91 {
					v193 = v55.wrapping_add(1u32);
					if v91 {
						if ((v193 < v20)) {
							(v52, v53, v54, v55) = (v89, v84, v85, v193);
							continue 'l11;
						} else {
							(v65, v66) = (v84, v85);
							break 'b12;
						}
					} else {
						(v65, v66) = (v84, v85);
						break 'b12;
					}
				} else {
					(v65, v66) = (v84, v85);
					break 'b12;
				}
			}
		} else {
			(v65, v66) = (v10, v16);
			break 'b12;
		}
	}
	v67 = bic_r(v3, v65);
	return (if any(&v67) { false } else { v66 });
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i82f6b4923017ed0d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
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
			v20 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `order_seal_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i832434174784638e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v5, v95);
		v97 = bic_r(v5, v96);
		v98 = any(&v97);
		if v98 {
			v109 = fla((cx.fp as u64).wrapping_add(24576), 144);
			ie1b33a47897a589a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v50, v64, v67);
			v111 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v97, 144);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
			v116 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
			v118 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v119 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v50, v118);
			v120 = v119.wrapping_add(352u64);
			(((v120 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v116, splat(384u32 as u32)), R([vdupq_n_u32(0); 2])))[last(&v97)] as u64));
			v124 = (((cx.fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v97) as u64 * 144)) as *const u32).read_unaligned();
			i8d4b02a6b253dd9a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v97, v119, v124);
			return ;
		} else {
			return ;
		}
	}
}

/// `plan_lines_fold_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i833d3990266e19c5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
			if ((v113 != 0u64)) {
				v118 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v119 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v118);
				ie69539cb33ce5611(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v119, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v81)));
				return ;
			} else {
				if v101 {
					v125 = fla((cx.fp as u64).wrapping_add(19968), 216);
					i2dd0ab8c7e8fa20f(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, splat64(v53 as u64), splat64(v70 as u64));
					v127 = fla((cx.fp as u64).wrapping_add(43008), 216);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(43008), &v100, 216);
					v130 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v131 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v130);
					v133 = (((v67.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v134 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v133);
					v136 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v137 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v53, v136);
					i6852f3d0cef60c53(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v100, v125, v131, v134, v137, v81);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `wv_xvalue`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8384163e54fef397(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v14: u32;
	let mut v15: i64;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v62: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v234: R<4>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v15 = 0i64;
		v26 = (l64(a0)[first(&v1) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			'b6: {
				v32 = and_r(a1, splat(255u32 as u32));
				v34 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v38 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(253u32 as u32));
				v39 = and_r(v1, v38);
				v40 = any(&v39);
				if v40 {
					v47 = lda_u64(add64(a0, splat64(232u64 as u64)), v39);
					v48 = add64(a0, splat64(192u64 as u64));
					v49 = lda_u64(v48, v39);
					v50 = lda_u64(v48, v39);
					v52 = lda_u32(add64(a0, splat64(200u64 as u64)), v39);
					v53 = add_r(splat(4u32 as u32), v32);
					v55 = lda_u32(add64(v50, splat64(324u64 as u64)), v39);
					v62 = lda_u32(add64(v49, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v55, v52), v53))), R([vdupq_n_u32(0); 2]))), v39);
					v67 = lda_u64(add64(v47, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v62)), R([vdupq_n_u32(0); 2]))), v39);
					v68 = v67;
					(v71, v72) = (v39, v68);
					break 'b6;
				} else {
					(v71, v72) = (v4, splat64(v15 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v1, v71);
			v74 = any(&v73);
			if v74 {
				'b11: {
					v76 = add64(a0, splat64(176u64 as u64));
					v77 = lda_u64(v76, v73);
					v78 = add64(a0, splat64(192u64 as u64));
					v79 = lda_u64(v78, v73);
					v80 = lda_u64(v78, v73);
					v81 = add64(a0, splat64(200u64 as u64));
					v82 = lda_u32(v81, v73);
					v84 = lda_u32(add64(v80, splat64(324u64 as u64)), v73);
					v91 = lda_u32(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v84, v82), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v73);
					v92 = ic6b76e2314ef4355(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v73, v77, v91, v32);
					v93 = add64(a0, splat64(184u64 as u64));
					v94 = lda_u64(v93, v73);
					v95 = lda_u64(v76, v73);
					v99 = lda_u32(add64(v95, cat_w(add_r(v92, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
					v100 = i24d97a396c04279d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v73, v94, v99);
					v101 = lda_u64(v76, v73);
					v103 = cat_w(add_r(v92, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v105 = lda_u32(add64(v101, v103), v73);
					v109 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v105.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v110 = and_r(v73, v109);
					v111 = bic_r(v73, v109);
					v112 = any(&v110);
					if v112 {
						v115 = lda_u64(v93, v110);
						v117 = ib9a7520307c2cc58(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v110, v115, add64(a0, splat64(208u64 as u64)), v100);
						v120 = v117;
						break 'b11;
					} else {
						v120 = splat(v14 as u32);
						break 'b11;
					}
				}
				'b14: {
					v121 = bsl_r(v111, splat(4294967295u32 as u32), v120);
					v123 = cne_r(v121, splat(4294967295u32 as u32));
					v124 = and_r(v73, v123);
					v125 = any(&v124);
					if v125 {
						v127 = add64(a0, splat64(208u64 as u64));
						v128 = fla((cx.fp as u64).wrapping_add(17920), 56);
						cpy(at((cx.fp as u64).wrapping_add(17920), iota(0), 56), l64(v127), &v124, 56);
						v130 = ld_u64(((cx.fp as u64).wrapping_add(17920)) as *const u8, iota(0), 56);
						v131 = fla((cx.fp as u64).wrapping_add(17952), 56);
						v132 = ld_u32(((cx.fp as u64).wrapping_add(17952)) as *const u8, iota(0), 56);
						v137 = lda_u32(add64(v130, mul64(cat_w(add_r(v132, v121), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v124);
						v138 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, a0, v137);
						v139 = lda_u64(v78, v124);
						v140 = lda_u64(v78, v124);
						v141 = lda_u32(v81, v124);
						v142 = add_r(splat(4u32 as u32), v32);
						v144 = lda_u32(add64(v140, splat64(324u64 as u64)), v124);
						v151 = lda_u32(add64(v139, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v144, v141), v142))), R([vdupq_n_u32(0); 2]))), v124);
						v152 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v124, v138, v151, v34);
						v153 = bsl_w(v124, v152, v72);
						v154 = orr_r(v71, v124);
						(v157, v158) = (v154, v153);
						break 'b14;
					} else {
						(v157, v158) = (v71, v72);
						break 'b14;
					}
				}
				v159 = bic_r(v73, v157);
				v160 = any(&v159);
				if v160 {
					'b19: {
						v162 = lda_u64(v78, v159);
						v163 = lda_u64(v78, v159);
						v164 = lda_u32(v81, v159);
						v166 = lda_u32(add64(v163, splat64(324u64 as u64)), v159);
						v173 = lda_u32(add64(v162, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v166, v164), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v159);
						v174 = v173;
						v175 = lda_u64(v76, v159);
						v177 = lda_u32(add64(v175, v103), v159);
						v180 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
						v181 = v180;
						v182 = and_r(v159, v181);
						v183 = any(&v182);
						if v183 {
							v186 = lda_u64(v76, v182);
							v188 = lda_u32(add64(v186, v103), v182);
							v192 = bsl_r(v182, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v188.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v180);
							v195 = v192;
							break 'b19;
						} else {
							v195 = v180;
							break 'b19;
						}
					}
					'b22: {
						v196 = v195;
						v197 = and_r(v159, v196);
						v199 = bsl_r(v197, sub_r(R([vdupq_n_u32(0); 2]), v174), v174);
						v200 = lda_u64(v78, v159);
						v201 = lda_u64(v78, v159);
						v202 = lda_u32(v81, v159);
						v203 = add_r(splat(4u32 as u32), v32);
						v205 = lda_u32(add64(v201, splat64(324u64 as u64)), v159);
						v212 = lda_u32(add64(v200, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v205, v202), v203))), R([vdupq_n_u32(0); 2]))), v159);
						v213 = lda_u64(v93, v159);
						v214 = add64(a0, splat64(208u64 as u64));
						v215 = i25179db753a6860f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v159, v213, v214, v100);
						v217 = cne_r(and_r(v212, splat(2147483648u32 as u32)), splat(0u32 as u32));
						v220 = and_r(v217, cne_r(v215, splat(4294967295u32 as u32)));
						v221 = and_r(v159, v220);
						v222 = any(&v221);
						if v222 {
							v224 = if910b309a49c1694(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v221, a0, v214, v215, v212, v34);
							v225 = bsl_w(v221, v224, v158);
							v226 = orr_r(v157, v221);
							(v229, v230) = (v226, v225);
							break 'b22;
						} else {
							(v229, v230) = (v157, v158);
							break 'b22;
						}
					}
					v231 = bic_r(v159, v229);
					v232 = any(&v231);
					if v232 {
						v234 = lda_u64(v76, v231);
						v236 = lda_u32(add64(v234, v103), v231);
						v239 = iacc8e3bae7e2e971(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v231, a0, v100, and_r(R(core::array::from_fn(|r| vshlq_u32(v236.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v199);
						v240 = lda_u64(v93, v231);
						v241 = if6b89ad45525fbae(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v231, a0, v240, v100, v239, v212, v34);
						v242 = bsl_w(v231, v241, v230);
						v44 = v242;
						break 'b5;
					} else {
						v44 = v230;
						break 'b5;
					}
				} else {
					v44 = v158;
					break 'b5;
				}
			} else {
				v44 = v72;
				break 'b5;
			}
		} else {
			v42 = i8400812f0d8907d7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v26, a1);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i839fe111697bf98a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		ie6c0bb9264eb0079(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (cx.fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v19, v15);
		v22 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	return v36;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83ceeb8a9ed84bd2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v26: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v45: R<2>;
	let mut v50: R<2>;
	let mut v53: u32;
	v1 = k;
	v19 = eor_r(splat(2654435769u32 as u32), a9);
	(v21, v22, v23) = (v1, 0u32, v19);
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v30 = add_r(a8, splat(8u32 as u32));
				v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v30), 1);
				v35 = clt_r(splat(v22 as u32), v33);
				v36 = and_r(v21, v35);
				v37 = any(&v36);
				if v37 {
					v40 = i93f78443e7183091(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v36, a0, a1, a2, a3, a4, a5, a6, a7, a8, v22);
					v41 = v40;
					v45 = bsl_r(v36, mul_r(eor_r(v23, (lo::<2, 4>(v41))), splat(2246822519u32 as u32)), v23);
					v50 = bsl_r(v36, mul_r(eor_r(v45, (lo::<2, 4>(shr64(v41, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v23);
					if v37 {
						v53 = v22.wrapping_add(1u32);
						(v21, v22, v23) = (v36, v53, v50);
						continue 'l1;
					} else {
						v26 = v50;
						break 'b6;
					}
				} else {
					v26 = v23;
					break 'b6;
				}
			} else {
				v26 = v23;
				break 'b6;
			}
		}
		return eor_r(v26, R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `wv_xvalue`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8400812f0d8907d7(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v14: u32;
	let mut v15: i64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: u32;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: u64;
	let mut v70: u32;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<4>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: u64;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: u32;
	let mut v148: u32;
	let mut v149: i32;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: u32;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: u64;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	'b3: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v15 = 0i64;
		v27 = (((a0.wrapping_add(232u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v36 = and_r(a1, splat(255u32 as u32));
		v38 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v42 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(253u32 as u32));
		v43 = and_r(v1, v42);
		v44 = any(&v43);
		if v44 {
			v46 = add_r(splat(4u32 as u32), v36);
			v48 = (((v29.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v52 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v48.wrapping_mul(v31) as u32), v46)));
			v55 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v43, v52), 1);
			v57 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v55));
			v60 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v43, v57), 1);
			v61 = v60;
			(v64, v65) = (v43, v61);
			break 'b3;
		} else {
			(v64, v65) = (v8, splat64(v15 as u64));
			break 'b3;
		}
	}
	'b8: {
		v66 = bic_r(v1, v64);
		v67 = any(&v66);
		if v67 {
			'b9: {
				v69 = v29.wrapping_add(324u64);
				v70 = (((v69 as u64)) as *const u32).read_unaligned();
				v77 = (((v29.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v70.wrapping_mul(v31).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v78 = i9e8ad89e0b990fc5(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v66, v33, v77, v36);
				v79 = add_r(v78, splat(4u32 as u32));
				v82 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v66, v79), 1);
				v83 = ia3a41aa1ee65f989(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v66, v35, v82);
				v84 = add_r(v78, splat(12u32 as u32));
				v86 = add64(splat64(v33 as u64), cat_w(v84, R([vdupq_n_u32(0); 2])));
				v87 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v66, v84), 1);
				v91 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v92 = and_r(v66, v91);
				v93 = bic_r(v66, v91);
				v94 = any(&v92);
				if v94 {
					v100 = ia7c5ecb452126170(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v92, v35, a0.wrapping_add(208u64), v83);
					v103 = v100;
					break 'b9;
				} else {
					v103 = splat(v14 as u32);
					break 'b9;
				}
			}
			'b12: {
				v104 = bsl_r(v93, splat(4294967295u32 as u32), v103);
				v106 = cne_r(v104, splat(4294967295u32 as u32));
				v107 = and_r(v66, v106);
				v108 = any(&v107);
				if v108 {
					v110 = a0.wrapping_add(208u64);
					v111 = fla((cx.fp as u64).wrapping_add(17920), 56);
					cpy(at((cx.fp as u64).wrapping_add(17920), iota(0), 56), [(v110 as u64); 8], &v107, 56);
					v113 = ld_u64(((cx.fp as u64).wrapping_add(17920)) as *const u8, iota(0), 56);
					v114 = fla((cx.fp as u64).wrapping_add(17952), 56);
					v115 = ld_u32(((cx.fp as u64).wrapping_add(17952)) as *const u8, iota(0), 56);
					v120 = lda_u32(add64(v113, mul64(cat_w(add_r(v115, v104), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v107);
					v121 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v107, a0, v120);
					v122 = add_r(splat(4u32 as u32), v36);
					v123 = (((v69 as u64)) as *const u32).read_unaligned();
					v127 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v123.wrapping_mul(v31) as u32), v122)));
					v130 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v107, v127), 1);
					v131 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v107, v121, v130, v38);
					v132 = bsl_w(v107, v131, v65);
					v133 = orr_r(v64, v107);
					(v136, v137) = (v133, v132);
					break 'b12;
				} else {
					(v136, v137) = (v64, v65);
					break 'b12;
				}
			}
			v138 = bic_r(v66, v136);
			v139 = any(&v138);
			if v139 {
				'b17: {
					v141 = (((v69 as u64)) as *const u32).read_unaligned();
					v148 = (((v29.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v141.wrapping_mul(v31).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v149 = (v148 as i32);
					v150 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v138, v84), 1);
					v153 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v150.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v154 = v153;
					v155 = and_r(v138, v154);
					v156 = any(&v155);
					if v156 {
						v159 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v155, v84), 1);
						v163 = bsl_r(v155, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v159.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v153);
						v166 = v163;
						break 'b17;
					} else {
						v166 = v153;
						break 'b17;
					}
				}
				'b20: {
					v167 = v166;
					v168 = and_r(v138, v167);
					v170 = bsl_r(v168, splat(v149.wrapping_neg() as u32), splat(v149 as u32));
					v171 = add_r(splat(4u32 as u32), v36);
					v172 = (((v69 as u64)) as *const u32).read_unaligned();
					v176 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v172.wrapping_mul(v31) as u32), v171)));
					v179 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v138, v176), 1);
					v180 = a0.wrapping_add(208u64);
					v181 = ia82504eb3846cd3f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v138, v35, v180, v83);
					v183 = cne_r(and_r(v179, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v186 = and_r(v183, cne_r(v181, splat(4294967295u32 as u32)));
					v187 = and_r(v138, v186);
					v188 = any(&v187);
					if v188 {
						v190 = if910b309a49c1694(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v187, splat64(a0 as u64), splat64(v180 as u64), v181, v179, v38);
						v191 = bsl_w(v187, v190, v137);
						v192 = orr_r(v136, v187);
						(v195, v196) = (v192, v191);
						break 'b20;
					} else {
						(v195, v196) = (v136, v137);
						break 'b20;
					}
				}
				v197 = bic_r(v138, v195);
				v198 = any(&v197);
				if v198 {
					v200 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v197, v84), 1);
					v203 = icb0e1ae319dc8f30(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v197, a0, v83, and_r(R(core::array::from_fn(|r| vshlq_u32(v200.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v170);
					v204 = iacc7b465ebf876e5(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v197, a0, v35, v83, v203, v179, v38);
					v205 = bsl_w(v197, v204, v196);
					v97 = v205;
					break 'b8;
				} else {
					v97 = v196;
					break 'b8;
				}
			} else {
				v97 = v137;
				break 'b8;
			}
		} else {
			v97 = v65;
			break 'b8;
		}
	}
	return v97;
}

