//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `text_hex`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4dbac992fba32d50(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v103: R<2>;
	'b5: {
		v4 = k;
		v16 = (l64(a0)[first(&v4) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = any(&v19);
		if v20 {
			v22 = clt_r(a1, a2);
			v23 = v22;
			v24 = and_r(v4, v23);
			v27 = lda_u8(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v24);
			v31 = and_r(v22, ceq_r(v27, splat((43i64 as i32) as u32)));
			v32 = and_r(v4, v31);
			v34 = bsl_r(v32, add_r(a1, splat(1u32 as u32)), a1);
			v36 = ceq_r(v34, a2);
			v37 = and_r(v4, v36);
			v38 = bic_r(v4, v37);
			v39 = any(&v38);
			if v39 {
				(v47, v48, v49, v50, v51) = (v38, v34, splat(4294967295u32 as u32), v37, splat64(0u64 as u64));
				'l6: loop {
					'b11: {
						v52 = any(&v47);
						if v52 {
							v62 = clt_r(v48, a2);
							v63 = and_r(v47, v62);
							v64 = any(&v63);
							if v64 {
								v69 = lda_u8(add64(a0, cat_w(v48, R([vdupq_n_u32(0); 2]))), v63);
								v70 = v69;
								v71 = sub_r(v70, splat(48u32 as u32));
								v73 = clt_r(v71, splat(10u32 as u32));
								v74 = bic_r(v63, v73);
								v76 = sub_r(orr_r(v70, splat(32u32 as u32)), splat(97u32 as u32));
								v78 = clt_r(v76, splat(6u32 as u32));
								v79 = bic_r(v74, v78);
								v82 = bsl_r(v74, bsl_r(v79, splat(16u32 as u32), add_r(v76, splat(10u32 as u32))), v71);
								v84 = ceq_r(v82, splat(16u32 as u32));
								v85 = and_r(v63, v84);
								v86 = bsl_r(v85, splat(4294967295u32 as u32), v49);
								v87 = orr_r(v50, v85);
								v88 = bic_r(v63, v87);
								v89 = mul64(v51, splat64(16u64 as u64));
								v92 = bsl_w(v88, add64(v89, cat_w(v82, R([vdupq_n_u32(0); 2]))), v51);
								v94 = lt64(splat64(4294967295u64 as u64), v92);
								v95 = and_r(v88, v94);
								v96 = bsl_r(v95, splat(4294967295u32 as u32), v86);
								v97 = orr_r(v87, v95);
								v98 = bic_r(v63, v97);
								v99 = any(&v98);
								if v99 {
									v103 = bsl_r(v98, add_r(v48, splat(1u32 as u32)), v48);
									(v47, v48, v49, v50, v51) = (v98, v103, v96, v97, v92);
									continue 'l6;
								} else {
									(v54, v55, v56) = (v97, v92, v96);
									break 'b11;
								}
							} else {
								(v54, v55, v56) = (v50, v51, v49);
								break 'b11;
							}
						} else {
							(v54, v55, v56) = (v50, v51, v49);
							break 'b11;
						}
					}
					v57 = bic_r(v38, v54);
					v59 = bsl_r(v57, (lo::<2, 4>(v55)), v56);
					v43 = v59;
					break 'b5;
				}
			} else {
				v43 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v41 = i6a72c398e85c0f9d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v16, a1, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `ch_derived`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4e1555bb93ac1805(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v62: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: u32;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(176u64 as u64));
			v18 = lda_u32(v17, v2);
			v20 = ceq_r(v18, splat(4294967295u32 as u32));
			v21 = and_r(v2, v20);
			v22 = bic_r(v2, v21);
			v23 = any(&v22);
			if v23 {
				'b10: {
					v29 = lda_u32(v17, v22);
					v31 = ceq_r(v29, splat(4294967295u32 as u32));
					v32 = bic_r(v22, v31);
					v33 = any(&v32);
					if v33 {
						'b11: {
							v36 = fla((cx.fp as u64).wrapping_add(14080), 80);
							v37 = (l64(a0)[first(&v32) & 7] as u64);
							v39 = eq64(a0, splat64(v37 as u64));
							v40 = bic_r(v32, v39);
							v41 = any(&v40);
							if v41 {
								i4645fe5f6341f6c1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v32, a0, v29);
								v47 = fla((cx.fp as u64).wrapping_add(26112), 80);
								cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v32, 80);
								break 'b11;
							} else {
								i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v32, v37, v29);
								v51 = fla((cx.fp as u64).wrapping_add(26112), 80);
								cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v32, 80);
								break 'b11;
							}
						}
						v55 = ld_u32(((cx.fp as u64).wrapping_add(14080).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v56 = bsl_r(v32, v55, splat(0u32 as u32));
						v44 = v56;
						break 'b10;
					} else {
						v44 = splat(0u32 as u32);
						break 'b10;
					}
				}
				(v58, v59, v60, v61) = (v22, 0u32, splat(if false { u32::MAX } else { 0 }), v21);
				'l12: loop {
					'b17: {
						v62 = any(&v58);
						if v62 {
							v70 = clt_r(splat(v59 as u32), v44);
							v71 = and_r(v58, v70);
							v72 = any(&v71);
							if v72 {
								'b20: {
									v75 = lda_u32(v17, v71);
									v76 = i19f649a549571273(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v71, a0, v75, splat(v59 as u32));
									v77 = v76;
									v78 = and_r(v71, v77);
									v79 = any(&v78);
									if v79 {
										v82 = lda_u32(v17, v78);
										v83 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v78, a0, v82, splat(v59 as u32), splat(2u32 as u32));
										v85 = bsl_r(v78, eq64(v83, a1), v76);
										v88 = v85;
										break 'b20;
									} else {
										v88 = v76;
										break 'b20;
									}
								}
								v89 = v88;
								v90 = and_r(v71, v89);
								v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), v60);
								v92 = orr_r(v61, v90);
								v93 = bic_r(v71, v92);
								v94 = any(&v93);
								if v94 {
									v96 = v59.wrapping_add(1u32);
									(v58, v59, v60, v61) = (v93, v96, v91, v92);
									continue 'l12;
								} else {
									(v64, v65) = (v92, v91);
									break 'b17;
								}
							} else {
								(v64, v65) = (v61, v60);
								break 'b17;
							}
						} else {
							(v64, v65) = (v61, v60);
							break 'b17;
						}
					}
					v66 = bic_r(v22, v64);
					v67 = bsl_r(v66, splat(if false { u32::MAX } else { 0 }), v65);
					v27 = v67;
					break 'b5;
				}
			} else {
				v27 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v25 = i120aed953baeb82c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `chains_place`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4e801958c5d82608(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i6cba321365f9da70(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `delta_key_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4eb7189dc9ad456d(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v59: u8;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v75: bool;
	let mut v79: bool;
	let mut v82: bool;
	'b3: {
		v9 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v54 = true;
						break 'b8;
					} else {
						v54 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v54 {
						(v36, v37, v38) = (0u32, v13, v17);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v37, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v37, v38);
										break 'b17;
									}
								} else {
									(v67, v68) = (v37, v38);
									break 'b17;
								}
							}
							v69 = bic_r(v9, v67);
							v70 = any(&v69);
							if v70 {
								v72 = v36.wrapping_add(1u32);
								if v70 {
									'b24: {
										v75 = (v72 < v33);
										if v75 {
											v79 = if any(&v69) { ((v72 < 4u32)) } else { v75 };
											v82 = v79;
											break 'b24;
										} else {
											v82 = v75;
											break 'b24;
										}
									}
									if v82 {
										(v36, v37, v38) = (v72, v67, v68);
										continue 'l11;
									} else {
										(v47, v48) = (v67, v68);
										break 'b12;
									}
								} else {
									(v47, v48) = (v67, v68);
									break 'b12;
								}
							} else {
								(v47, v48) = (v67, v68);
								break 'b12;
							}
						}
					} else {
						(v47, v48) = (v13, v17);
						break 'b12;
					}
				}
				v49 = bic_r(v9, v47);
				v50 = if any(&v49) { false } else { v48 };
				v29 = v50;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `wv_xfits`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4ec34d4d4799b158(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v32: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v20 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v24, v25, v26, v27) = (v2, 0u32, splat(if v18 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v35 = add_r(a1, splat(8u32 as u32));
				v38 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v24, v35), 1);
				v40 = clt_r(splat(v25 as u32), v38);
				v41 = and_r(v24, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v47 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v25)));
						v48 = add_r(a1, splat(v47 as u32));
						v51 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v41, v48), 1);
						v53 = ceq_r(v51, splat(3u32 as u32));
						v54 = and_r(v41, v53);
						v55 = bic_r(v41, v53);
						v56 = any(&v54);
						if v56 {
							v59 = i0bada4e7de4e227b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, v25);
							v60 = add_r(v48, splat(4u32 as u32));
							v63 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v54, v60), 1);
							v66 = i0ba5252747f45301(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v68 = ne64(v59, v66);
							v69 = and_r(v54, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v26);
							v71 = orr_r(v27, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v26, v27);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v55);
						if v76 {
							'b15: {
								v78 = ide6d2579ea37a18d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, a1, v25);
								v79 = v78;
								v80 = and_r(v55, v79);
								v81 = any(&v80);
								if v81 {
									v89 = i0bada4e7de4e227b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v80, a0, v22, a2, a3, a4, v25);
									v90 = ifb9776f1d7664a12(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v80, a0, a1, v25);
									v92 = bsl_r(v80, ne64(v89, v90), v78);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v78;
									break 'b15;
								}
							}
							v96 = v95;
							v97 = and_r(v55, v96);
							v98 = bsl_r(v97, splat(if false { u32::MAX } else { 0 }), v74);
							v99 = orr_r(v75, v97);
							(v84, v85) = (v99, v98);
							break 'b14;
						} else {
							(v84, v85) = (v75, v74);
							break 'b14;
						}
					}
					v86 = bic_r(v41, v84);
					v87 = any(&v86);
					if v87 {
						v101 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27) = (v86, v101, v85, v84);
						continue 'l1;
					} else {
						(v30, v31) = (v84, v85);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v2, v30);
		return bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
	}
}

/// `wv_xprobe`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4f097c3b487542b2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: bool;
	let mut v116: u32;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	v2 = k;
	v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v19, v20, v21, v22, v23, v24, v25) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v26 = any(&v19);
			if v26 {
				v54 = add_r(a1, splat(8u32 as u32));
				v57 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v19, v54), 1);
				v58 = clt_r(splat(v20 as u32), v57);
				v61 = and_r(v58, clt_r(v21, splat(2u32 as u32)));
				v62 = and_r(v19, v61);
				v63 = any(&v62);
				if v63 {
					'b9: {
						v66 = i4c7506acf17ed8a3(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v62, v17, a2, v20);
						v67 = ceq_r(v66, splat(4294967295u32 as u32));
						v68 = v67;
						v69 = bic_r(v62, v68);
						v70 = any(&v69);
						if v70 {
							v73 = ide6d2579ea37a18d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v69, a0, a1, v20);
							v75 = bsl_r(v69, ceq_r(v73, R([vdupq_n_u32(0); 2])), v67);
							v78 = v75;
							break 'b9;
						} else {
							v78 = v67;
							break 'b9;
						}
					}
					'b14: {
						v79 = v78;
						v80 = and_r(v62, v79);
						v81 = bic_r(v62, v80);
						v82 = any(&v81);
						if v82 {
							'b15: {
								v85 = ceq_r(v21, splat(0u32 as u32));
								v86 = and_r(v81, v85);
								v87 = bic_r(v81, v85);
								v88 = any(&v86);
								if v88 {
									v97 = bsl_r(v86, v66, v22);
									v98 = ifb9776f1d7664a12(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v86, a0, a1, v20);
									v99 = bsl_w(v86, v98, v23);
									(v102, v103) = (v97, v99);
									break 'b15;
								} else {
									(v102, v103) = (v22, v23);
									break 'b15;
								}
							}
							'b20: {
								v104 = any(&v87);
								if v104 {
									v106 = bsl_r(v87, v66, v24);
									v107 = ifb9776f1d7664a12(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v87, a0, a1, v20);
									v108 = bsl_w(v87, v107, v25);
									(v111, v112) = (v106, v108);
									break 'b20;
								} else {
									(v111, v112) = (v24, v25);
									break 'b20;
								}
							}
							v114 = bsl_r(v81, add_r(v21, splat(1u32 as u32)), v21);
							(v91, v92, v93, v94, v95) = (v114, v102, v103, v111, v112);
							break 'b14;
						} else {
							(v91, v92, v93, v94, v95) = (v21, v22, v23, v24, v25);
							break 'b14;
						}
					}
					if v63 {
						v116 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22, v23, v24, v25) = (v62, v116, v91, v92, v93, v94, v95);
						continue 'l1;
					} else {
						(v28, v29, v30, v31, v32) = (v91, v92, v94, v93, v95);
						break 'b6;
					}
				} else {
					(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
					break 'b6;
				}
			} else {
				(v28, v29, v30, v31, v32) = (v21, v22, v24, v23, v25);
				break 'b6;
			}
		}
		v33 = fla((cx.fp as u64).wrapping_add(11264), 368);
		v34 = fla((cx.fp as u64).wrapping_add(23040), 368);
		i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v2, a0, a3);
		v36 = fla((cx.fp as u64).wrapping_add(64512), 368);
		cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(64512), &v2, 368);
		cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(23040), &v2, 368);
		v39 = fla((cx.fp as u64).wrapping_add(11568), 368);
		{ let i = words2(iota(0)); stj_u32(v2, v28, |j| (((cx.fp as u64).wrapping_add(11568)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(11544), 368);
		v42 = cat_w(v29, R([vdupq_n_u32(0); 2]));
		{ let i = words2(iota(0)); stj_u64(v2, orr_r(v42, shl64(cat_w(v30, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11544)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(11528), 368);
		{ let i = words2(iota(0)); stj_u64(v2, v31, |j| (((cx.fp as u64).wrapping_add(11528)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v49 = fla((cx.fp as u64).wrapping_add(11536), 368);
		{ let i = words2(iota(0)); stj_u64(v2, v32, |j| (((cx.fp as u64).wrapping_add(11536)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
		v51 = fla((cx.fp as u64).wrapping_add(34816), 368);
		cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4f2eaa11988cd5d5(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: i64;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v135: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v194: R<2>;
	let mut v198: R<2>;
	let mut v199: u32;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v232: R<4>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v261: R<2>;
	let mut v300: R<2>;
	let mut v301: u32;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v305: bool;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v443: R<2>;
	let mut v444: u32;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v452: bool;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v334: u32;
	let mut v338: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v466: bool;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v388: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v426: u32;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v1351: R<2>;
	let mut v1352: bool;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v1402: R<2>;
	let mut v1404: R<2>;
	let mut v1405: R<2>;
	let mut v1408: R<2>;
	let mut v1409: R<2>;
	let mut v480: bool;
	let mut v483: R<2>;
	let mut v1410: R<2>;
	let mut v1411: bool;
	let mut v505: R<2>;
	let mut v503: R<2>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v1456: R<2>;
	let mut v1457: u32;
	let mut v1458: R<2>;
	let mut v1459: R<2>;
	let mut v1460: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v713: R<2>;
	let mut v1461: bool;
	let mut v511: bool;
	let mut v714: R<4>;
	let mut v715: R<4>;
	let mut v716: R<2>;
	let mut v717: R<4>;
	let mut v719: R<2>;
	let mut v720: R<4>;
	let mut v721: R<2>;
	let mut v722: R<4>;
	let mut v723: R<2>;
	let mut v724: R<4>;
	let mut v725: R<4>;
	let mut v726: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: bool;
	let mut v1470: R<2>;
	let mut v1471: R<2>;
	let mut v1472: bool;
	let mut v1463: R<2>;
	let mut v1464: R<2>;
	let mut v1465: R<2>;
	let mut v517: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v513: R<2>;
	let mut v732: R<4>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v1476: R<2>;
	let mut v1478: R<2>;
	let mut v1479: R<2>;
	let mut v1480: R<2>;
	let mut v1481: R<2>;
	let mut v1482: R<2>;
	let mut v1483: bool;
	let mut v1466: R<2>;
	let mut v1467: bool;
	let mut v526: u64;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v567: R<2>;
	let mut v568: u32;
	let mut v569: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v1486: R<4>;
	let mut v1487: R<4>;
	let mut v1488: R<2>;
	let mut v1489: R<2>;
	let mut v1491: R<2>;
	let mut v1493: R<2>;
	let mut v1494: R<2>;
	let mut v1495: R<2>;
	let mut v1496: bool;
	let mut v1499: R<2>;
	let mut v1500: R<2>;
	let mut v1501: R<2>;
	let mut v1584: R<2>;
	let mut v1586: R<2>;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v545: R<2>;
	let mut v546: bool;
	let mut v549: R<2>;
	let mut v570: bool;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v1505: R<4>;
	let mut v1506: R<2>;
	let mut v1508: R<2>;
	let mut v1509: R<2>;
	let mut v1510: R<2>;
	let mut v1511: R<2>;
	let mut v1512: R<2>;
	let mut v1513: R<2>;
	let mut v1519: R<2>;
	let mut v1520: R<2>;
	let mut v1523: R<2>;
	let mut v1524: R<2>;
	let mut v1525: R<2>;
	let mut v1526: R<2>;
	let mut v1502: R<2>;
	let mut v1503: bool;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v581: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v572: R<2>;
	let mut v765: R<2>;
	let mut v768: R<2>;
	let mut v761: R<2>;
	let mut v762: bool;
	let mut v1528: R<2>;
	let mut v1529: R<2>;
	let mut v1530: R<2>;
	let mut v1531: R<2>;
	let mut v1532: R<2>;
	let mut v1534: R<2>;
	let mut v1535: R<2>;
	let mut v1536: R<2>;
	let mut v1537: R<2>;
	let mut v1538: R<2>;
	let mut v1539: bool;
	let mut v1575: u32;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v564: u32;
	let mut v589: u64;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v784: u32;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v1348: u32;
	let mut v1543: R<2>;
	let mut v1559: R<4>;
	let mut v1560: R<4>;
	let mut v1567: R<4>;
	let mut v1568: R<4>;
	let mut v600: u32;
	let mut v603: R<4>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v615: R<2>;
	let mut v616: bool;
	let mut v790: bool;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v623: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: bool;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v624: R<4>;
	let mut v625: R<2>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: bool;
	let mut v806: R<4>;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: bool;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v634: R<2>;
	let mut v637: R<2>;
	let mut v638: u32;
	let mut v639: R<2>;
	let mut v818: R<4>;
	let mut v819: R<4>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: bool;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: bool;
	let mut v640: bool;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: bool;
	let mut v834: R<2>;
	let mut v835: bool;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v870: R<2>;
	let mut v642: bool;
	let mut v843: R<4>;
	let mut v844: R<2>;
	let mut v846: R<2>;
	let mut v849: R<2>;
	let mut v858: u32;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v646: R<2>;
	let mut v649: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v881: R<2>;
	let mut v882: u32;
	let mut v883: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: bool;
	let mut v884: bool;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v905: bool;
	let mut v886: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v960: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v666: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v676: R<2>;
	let mut v677: bool;
	let mut v680: R<4>;
	let mut v909: R<2>;
	let mut v912: R<2>;
	let mut v887: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v979: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v985: bool;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: bool;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v703: R<2>;
	let mut v681: R<4>;
	let mut v686: R<2>;
	let mut v688: R<2>;
	let mut v690: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: bool;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v990: bool;
	let mut v993: R<2>;
	let mut v1023: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: bool;
	let mut v704: R<4>;
	let mut v706: u32;
	let mut v921: R<4>;
	let mut v922: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: bool;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: bool;
	let mut v1013: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1005: R<2>;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: bool;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v930: R<2>;
	let mut v933: R<2>;
	let mut v936: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1020: R<2>;
	let mut v1014: R<2>;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1093: R<2>;
	let mut v1094: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1101: R<2>;
	let mut v1104: R<2>;
	let mut v1048: R<4>;
	let mut v1061: R<4>;
	let mut v1063: R<2>;
	let mut v1071: R<4>;
	let mut v1072: R<4>;
	let mut v1079: R<4>;
	let mut v1203: R<2>;
	let mut v1204: u32;
	let mut v1205: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: bool;
	let mut v1021: R<2>;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v1108: bool;
	let mut v1206: bool;
	let mut v943: u32;
	let mut v1110: R<4>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1114: R<2>;
	let mut v1115: R<2>;
	let mut v1116: bool;
	let mut v1119: R<2>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1227: bool;
	let mut v1208: R<2>;
	let mut v1126: R<4>;
	let mut v1127: R<4>;
	let mut v1128: R<2>;
	let mut v1130: R<2>;
	let mut v1133: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1123: R<2>;
	let mut v1124: bool;
	let mut v1230: R<4>;
	let mut v1232: R<2>;
	let mut v1233: R<4>;
	let mut v1234: R<4>;
	let mut v1235: R<2>;
	let mut v1236: R<2>;
	let mut v1238: R<2>;
	let mut v1242: R<4>;
	let mut v1245: R<2>;
	let mut v1246: R<2>;
	let mut v1247: bool;
	let mut v1218: R<2>;
	let mut v1220: R<2>;
	let mut v1221: R<2>;
	let mut v1222: R<2>;
	let mut v1134: R<2>;
	let mut v1135: R<2>;
	let mut v1136: bool;
	let mut v1185: R<2>;
	let mut v1188: R<2>;
	let mut v1250: R<4>;
	let mut v1251: R<2>;
	let mut v1252: R<2>;
	let mut v1255: R<2>;
	let mut v1256: R<2>;
	let mut v1257: R<2>;
	let mut v1258: R<2>;
	let mut v1263: R<4>;
	let mut v1264: R<2>;
	let mut v1265: R<2>;
	let mut v1266: bool;
	let mut v1269: R<2>;
	let mut v1270: R<2>;
	let mut v1138: R<4>;
	let mut v1139: R<4>;
	let mut v1140: R<2>;
	let mut v1142: R<2>;
	let mut v1143: R<2>;
	let mut v1144: bool;
	let mut v1193: R<2>;
	let mut v1194: R<2>;
	let mut v1195: R<2>;
	let mut v1196: R<2>;
	let mut v1197: R<2>;
	let mut v1198: R<2>;
	let mut v1199: R<2>;
	let mut v1309: R<2>;
	let mut v1310: R<2>;
	let mut v1311: R<2>;
	let mut v1312: R<2>;
	let mut v1313: R<2>;
	let mut v1314: R<2>;
	let mut v1315: bool;
	let mut v1271: R<2>;
	let mut v1273: R<2>;
	let mut v1276: R<2>;
	let mut v1277: R<2>;
	let mut v1280: R<2>;
	let mut v1292: R<4>;
	let mut v1293: R<4>;
	let mut v1300: R<4>;
	let mut v1301: R<4>;
	let mut v1306: R<2>;
	let mut v1307: bool;
	let mut v1152: R<2>;
	let mut v1154: R<2>;
	let mut v1155: R<2>;
	let mut v1156: R<2>;
	let mut v1157: R<2>;
	let mut v1158: bool;
	let mut v1319: R<2>;
	let mut v1322: R<2>;
	let mut v1323: R<2>;
	let mut v1324: R<2>;
	let mut v1325: bool;
	let mut v1345: u32;
	let mut v1162: R<2>;
	let mut v1164: R<2>;
	let mut v1165: R<2>;
	let mut v1167: R<2>;
	let mut v1168: R<2>;
	let mut v1170: R<2>;
	let mut v1171: R<2>;
	let mut v1176: R<2>;
	let mut v1179: R<2>;
	let mut v1328: R<2>;
	let mut v1331: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1182: R<2>;
	let mut v1332: bool;
	let mut v1335: R<2>;
	let mut v1336: R<2>;
	let mut v1339: R<2>;
	let mut v1342: R<2>;
	'b5: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v37 = 0u32;
		v43 = 0i64;
		v59 = (l64(a0)[first(&v24) & 7] as u64);
		v61 = eq64(a0, splat64(v59 as u64));
		v62 = bic_r(v24, v61);
		v63 = (l64(a1)[first(&v24) & 7] as u64);
		v65 = eq64(a1, splat64(v63 as u64));
		v66 = bic_r(v24, v65);
		v67 = orr_r(v62, v66);
		v68 = (l64(a5)[first(&v24) & 7] as u64);
		v70 = eq64(a5, splat64(v68 as u64));
		v71 = bic_r(v24, v70);
		v72 = orr_r(v67, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i94958e2e818b194b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
			v77 = ceq_r(v75, splat(4294967295u32 as u32));
			v78 = and_r(v24, v77);
			v79 = bic_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v86 = add64(a0, splat64(176u64 as u64));
				v87 = lda_u32(v86, v79);
				v88 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v87, a2, splat(0u32 as u32));
				v89 = lda_u32(v86, v79);
				v90 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v89, a2, splat(1u32 as u32));
				v91 = lda_u32(v86, v79);
				v92 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v91, a2, splat(2u32 as u32));
				v93 = iba071bf40bb531bb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, a1, v88, v90);
				v95 = lda_u32(add64(a1, splat64(436u64 as u64)), v79);
				v96 = cat_w(v95, R([vdupq_n_u32(0); 2]));
				v98 = lda_u32(add64(a1, splat64(432u64 as u64)), v79);
				v99 = cat_w(v98, R([vdupq_n_u32(0); 2]));
				v101 = lda_u32(add64(a1, splat64(440u64 as u64)), v79);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 2]));
				v103 = fla((cx.fp as u64).wrapping_add(12544), 4);
				v104 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let i = words2(iota(0)); stj_u32(v79, v104, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				(v108, v109, v110, v111, v112, v113, v114, v115) = (v79, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v116 = any(&v108);
						if v116 {
							v154 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v156 = cne_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v108, v156);
							v158 = any(&v157);
							if v158 {
								v161 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v162 = add64(a0, splat64(180u64 as u64));
								v163 = lda_u32(v162, v157);
								v164 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v163, v161, splat(2u32 as u32));
								v165 = bsl_w(v157, v164, v109);
								v166 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v167 = lda_u32(v162, v157);
								v168 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v167, v166, splat(3u32 as u32));
								v169 = bsl_w(v157, v168, v110);
								v170 = bsl_r(v157, splat(if false { u32::MAX } else { 0 }), v111);
								v171 = lda_u32(v162, v157);
								v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v173 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a0, v171, v172, splat(4u32 as u32));
								v174 = i014d6016b5efcb27(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a1, v173);
								v176 = ceq_r(v174, R([vdupq_n_u32(0); 2]));
								v177 = and_r(v157, v176);
								v179 = bsl_r(v177, add_r(v112, splat(1u32 as u32)), v112);
								v180 = cgt_r(a3, splat(0u32 as u32));
								v183 = and_r(v180, ceq_r(v179, a3));
								v184 = and_r(v177, v183);
								v185 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v186 = bsl_r(v184, v185, v113);
								v187 = bsl_r(v184, v114, v115);
								v189 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
								v190 = bic_r(v157, v78);
								v191 = any(&v190);
								if v191 {
									v194 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v190, a0, v88, v90, v170, v165, v169);
									{ let i = words2(iota(0)); stj_u32(v190, v194, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v108, v109, v110, v111, v112, v113, v114, v115) = (v190, v165, v169, v170, v179, v186, v189, v187);
									continue 'l6;
								} else {
									(v118, v119, v120, v121) = (v179, v187, v189, v186);
									break 'b11;
								}
							} else {
								(v118, v119, v120, v121) = (v112, v115, v114, v113);
								break 'b11;
							}
						} else {
							(v118, v119, v120, v121) = (v112, v115, v114, v113);
							break 'b11;
						}
					}
					'b18: {
						v122 = ceq_r(v93, R([vdupq_n_u32(0); 2]));
						v125 = and_r(v122, ceq_r(a3, add_r(v118, splat(1u32 as u32))));
						v126 = ((-1i64 as i32) as i64);
						v127 = i6425cbd36bd29bc5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64));
						v130 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v130, v79, (lo::<2, 4>(v88)));
						v135 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v135, v79, (lo::<2, 4>(v90)));
						v140 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v141 = lo::<2, 4>(v92);
						sta_u32(v140, v79, v141);
						v145 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
						v146 = add64(a0, splat64(204u64 as u64));
						v147 = lda_u32(v146, v79);
						v149 = ceq_r(v147, splat(4294967295u32 as u32));
						v150 = and_r(v79, v149);
						v151 = bic_r(v79, v150);
						v152 = any(&v151);
						if v152 {
							'b19: {
								v198 = lda_u32(v146, v151);
								v199 = (words2(v198)[first(&v151) & 7] as u32);
								v200 = i3bb9bfd15b86a7c7(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v151, a0, v199, 0u32, v88);
								v202 = ceq_r(v200, splat(4294967295u32 as u32));
								v203 = bic_r(v151, v202);
								v204 = any(&v203);
								if v204 {
									v254 = lda_u32(v146, v203);
									v255 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v203, a0, v254, v200, splat(1u32 as u32));
									v257 = bsl_r(v203, (lo::<2, 4>(v255)), splat(4294967295u32 as u32));
									v260 = v257;
									break 'b19;
								} else {
									v260 = splat(4294967295u32 as u32);
									break 'b19;
								}
							}
							v261 = bsl_r(v151, v260, splat(4294967295u32 as u32));
							v207 = v261;
							break 'b18;
						} else {
							v207 = splat(4294967295u32 as u32);
							break 'b18;
						}
					}
					'b23: {
						sta_u32(v145, v79, v207);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, v119);
						v215 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
						v216 = v93;
						v217 = bic_r(v79, v216);
						v218 = v125;
						v219 = bic_r(v217, v218);
						sta_u32(v215, v79, bsl_r(v217, bsl_r(v219, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v225 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v226 = bic_r(v79, v218);
						sta_u32(v225, v79, add_r(v120, bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32))));
						v232 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v232, v79, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, v127);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, a3);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, splat(0u32 as u32));
						{ let i = words2(iota(0)); stj_u32(v79, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v251 = and_r(v79, v218);
						v252 = any(&v251);
						if v252 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, v141);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, v127);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(0u32 as u32));
							(v300, v301, v302, v303, v304) = (v251, 0u32, splat(0u32 as u32), v78, splat(0u32 as u32));
							'l22: loop {
								'b30: {
									v305 = any(&v300);
									if v305 {
										v314 = clt_r(splat(v301 as u32), v127);
										v315 = and_r(v300, v314);
										v316 = any(&v315);
										if v316 {
											'b40: {
												v320 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v301 as i64)) as u64));
												v322 = ceq_r(v320, splat(4294967295u32 as u32));
												v323 = and_r(v315, v322);
												v324 = bsl_r(v323, splat(8u32 as u32), v302);
												v325 = orr_r(v303, v323);
												v326 = bic_r(v315, v325);
												v327 = any(&v326);
												if v327 {
													'b46: {
														v330 = cat_w(v320, R([vdupq_n_u32(0); 2]));
														v331 = fla((cx.fp as u64).wrapping_add(14080), 8);
														v332 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a0, v88, v330, v331);
														v334 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
														v338 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334) as u32)), R([vdupq_n_u32(0); 2])));
														sta_u32(v338, v326, splat(0u32 as u32));
														v341 = ceq_r(v332, splat(1u32 as u32));
														v342 = and_r(v326, v341);
														v343 = bic_r(v326, v341);
														v344 = any(&v342);
														if v344 {
															v353 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															v354 = iea462cc8a5394938(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v342, a1, a4, v334, v353);
															v356 = cne_r(v354, splat(4294967295u32 as u32));
															v357 = and_r(v342, v356);
															v358 = bic_r(v342, v356);
															v359 = bsl_r(v357, splat(3u32 as u32), v332);
															v365 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v354, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v357);
															v366 = bsl_r(v357, v365, splat(0u32 as u32));
															v367 = any(&v358);
															if v367 {
																v388 = bsl_r(v358, splat(((65024u32 | v301.wrapping_shl(16u32 as u32))) as u32), v366);
																(v370, v371) = (v359, v388);
																break 'b46;
															} else {
																(v370, v371) = (v359, v366);
																break 'b46;
															}
														} else {
															(v370, v371) = (v332, splat(0u32 as u32));
															break 'b46;
														}
													}
													v373 = ceq_r(v370, splat(6u32 as u32));
													v374 = and_r(v343, v373);
													v375 = bic_r(v343, v373);
													v376 = bsl_r(v374, splat(6u32 as u32), v324);
													v377 = orr_r(v325, v374);
													v379 = ceq_r(v370, splat(0u32 as u32));
													v380 = and_r(v375, v379);
													v381 = bsl_r(v380, splat(8u32 as u32), v376);
													v382 = orr_r(v377, v380);
													v383 = bic_r(v326, v382);
													v384 = any(&v383);
													if v384 {
														v391 = ceq_r(v370, splat(4u32 as u32));
														v394 = orr_r(v391, ceq_r(v370, splat(5u32 as u32)));
														v395 = and_r(v383, v394);
														v398 = bsl_r(v395, orr_r(v304, splat(1u32.wrapping_shl(v301 as u32) as u32)), v304);
														sta_u32(v338, v383, v370);
														sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v383, v371);
														v410 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v411 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v410, v383, (lo::<2, 4>(v411)));
														v418 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v419 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v418, v383, (lo::<2, 4>(shr64(v419, (32u64 as u32) % 64))));
														(v347, v348, v349) = (v382, v381, v398);
														break 'b40;
													} else {
														(v347, v348, v349) = (v382, v381, v304);
														break 'b40;
													}
												} else {
													(v347, v348, v349) = (v325, v324, v304);
													break 'b40;
												}
											}
											v350 = bic_r(v315, v347);
											v351 = any(&v350);
											if v351 {
												v426 = v301.wrapping_add(1u32);
												(v300, v301, v302, v303, v304) = (v350, v426, v348, v347, v349);
												continue 'l22;
											} else {
												(v307, v308, v309) = (v347, v349, v348);
												break 'b30;
											}
										} else {
											(v307, v308, v309) = (v303, v304, v302);
											break 'b30;
										}
									} else {
										(v307, v308, v309) = (v303, v304, v302);
										break 'b30;
									}
								}
								v310 = bic_r(v251, v307);
								v311 = any(&v310);
								if v311 {
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v310, v308);
									v436 = bsl_r(v310, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v127))), splat(12u32 as u32));
									{ let i = words2(iota(0)); stj_u32(v310, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v438 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v293, v294, v295, v296) = (v307, v436, v309, v438);
									break 'b23;
								} else {
									(v293, v294, v295, v296) = (v307, splat(12u32 as u32), v309, splat(if true { u32::MAX } else { 0 }));
									break 'b23;
								}
							}
						} else {
							(v293, v294, v295, v296) = (v78, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b23;
						}
					}
					v297 = bic_r(v79, v293);
					v298 = any(&v297);
					if v298 {
						(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v297, 0u32, splat64(0u64 as u64), v294, v293, v295, splat(v37 as u32), splat(v37 as u32), v296);
						'l31: loop {
							'b43: {
								v452 = any(&v443);
								if v452 {
									v461 = clt_r(splat(v444 as u32), v120);
									v462 = and_r(v443, v461);
									v463 = any(&v462);
									if v463 {
										'b55: {
											v466 = (v444 == 0u32);
											if v466 {
												v470 = bsl_r(v462, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
												v473 = v470;
												break 'b55;
											} else {
												v473 = splat(if v466 { u32::MAX } else { 0 });
												break 'b55;
											}
										}
										'b63: {
											v474 = v473;
											v475 = and_r(v462, v474);
											v476 = bic_r(v462, v474);
											v477 = bsl_r(v475, v119, splat(4294967295u32 as u32));
											v478 = any(&v476);
											if v478 {
												'b66: {
													v480 = (v444 > 0u32);
													if v480 {
														v505 = splat(if v480 { u32::MAX } else { 0 });
														break 'b66;
													} else {
														v503 = bsl_r(v476, cne_r(v121, splat(4294967295u32 as u32)), splat(if v480 { u32::MAX } else { 0 }));
														v505 = v503;
														break 'b66;
													}
												}
												v506 = orr_r(v505, v125);
												(v508, v509, v510) = (v476, 0u32, v477);
												'l70: loop {
													'b83: {
														v511 = any(&v508);
														if v511 {
															v517 = clt_r(splat(v509 as u32), v120);
															v521 = and_r(and_r(v517, ceq_r(v510, splat(4294967295u32 as u32))), v506);
															v522 = and_r(v508, v521);
															v523 = any(&v522);
															if v523 {
																'b99: {
																	v526 = (v509 as u64);
																	v529 = eq64(and_r(shr64(v445, (v526 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v530 = v529;
																	v531 = and_r(v522, v530);
																	v532 = any(&v531);
																	if v532 {
																		'b108: {
																			v535 = cne_r(a7, splat(4294967295u32 as u32));
																			v538 = and_r(v535, splat(if ((v509 < 64u32)) { u32::MAX } else { 0 }));
																			v539 = and_r(v531, v538);
																			v540 = bic_r(v531, v538);
																			v545 = lda_u32(add64(a5, cat_w(add_r(a7, splat(4u32.wrapping_mul(v509) as u32)), R([vdupq_n_u32(0); 2]))), v539);
																			v546 = any(&v540);
																			if v546 {
																				v556 = icb434ce01828c263(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v540, a0, v88, v90, splat(v509 as u32));
																				v557 = bsl_r(v540, v556, v545);
																				v560 = v557;
																				break 'b108;
																			} else {
																				v560 = v545;
																				break 'b108;
																			}
																		}
																		v561 = i330e2d20030f37b1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v531, a0, a1, a4, v446, v88, v90, v560, v93, v125, v92);
																		v562 = bsl_r(v531, v561, v529);
																		v549 = v562;
																		break 'b99;
																	} else {
																		v549 = v529;
																		break 'b99;
																	}
																}
																v550 = v549;
																v551 = and_r(v522, v550);
																v552 = bsl_r(v551, splat(v509 as u32), v510);
																v553 = bic_r(v522, v447);
																v554 = any(&v553);
																if v554 {
																	v564 = v509.wrapping_add(1u32);
																	(v508, v509, v510) = (v553, v564, v552);
																	continue 'l70;
																} else {
																	v513 = v552;
																	break 'b83;
																}
															} else {
																v513 = v510;
																break 'b83;
															}
														} else {
															v513 = v510;
															break 'b83;
														}
													}
													v514 = bic_r(v476, v447);
													v515 = cne_r(v513, splat(4294967295u32 as u32));
													(v567, v568, v569) = (v514, 0u32, v513);
													'l91: loop {
														'b113: {
															v570 = any(&v567);
															if v570 {
																v581 = clt_r(splat(v568 as u32), v120);
																v584 = and_r(v581, ceq_r(v569, splat(4294967295u32 as u32)));
																v585 = and_r(v567, v584);
																v586 = any(&v585);
																if v586 {
																	v589 = (v568 as u64);
																	v593 = eq64(and_r(shr64(v445, (v589 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v594 = and_r(v585, v593);
																	v595 = bsl_r(v594, splat(v568 as u32), v569);
																	v596 = bic_r(v585, v447);
																	v597 = any(&v596);
																	if v597 {
																		v600 = v568.wrapping_add(1u32);
																		(v567, v568, v569) = (v596, v600, v595);
																		continue 'l91;
																	} else {
																		v572 = v595;
																		break 'b113;
																	}
																} else {
																	v572 = v569;
																	break 'b113;
																}
															} else {
																v572 = v569;
																break 'b113;
															}
														}
														v574 = and_r(cne_r(v572, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
														v577 = and_r(v574, ceq_r(v515, R([vdupq_n_u32(0); 2])));
														v578 = and_r(v514, v577);
														v579 = any(&v578);
														if v579 {
															'b128: {
																v603 = add64(a0, splat64(180u64 as u64));
																v604 = lda_u32(v603, v578);
																v605 = cne_r(a7, splat(4294967295u32 as u32));
																v608 = and_r(v605, clt_r(v572, splat(64u32 as u32)));
																v609 = and_r(v578, v608);
																v610 = bic_r(v578, v608);
																v615 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v572)), R([vdupq_n_u32(0); 2]))), v609);
																v616 = any(&v610);
																if v616 {
																	v619 = icb434ce01828c263(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v610, a0, v88, v90, v572);
																	v620 = bsl_r(v610, v619, v615);
																	v623 = v620;
																	break 'b128;
																} else {
																	v623 = v615;
																	break 'b128;
																}
															}
															v624 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v578, a0, v604, v623, splat(4u32 as u32));
															v625 = ne64(v624, v96);
															v627 = and_r(v625, ne64(v624, v99));
															v630 = and_r(v627, ne64(v624, v102));
															v631 = and_r(v578, v630);
															v632 = any(&v631);
															if v632 {
																v634 = bsl_r(v631, splat(4294967295u32 as u32), v572);
																(v637, v638, v639) = (v631, 0u32, v634);
																'l138: loop {
																	v640 = any(&v637);
																	if v640 {
																		'b156: {
																			v642 = (v638 < 64u32);
																			if v642 {
																				v646 = bsl_r(v637, ceq_r(v639, splat(4294967295u32 as u32)), splat(if v642 { u32::MAX } else { 0 }));
																				v649 = v646;
																				break 'b156;
																			} else {
																				v649 = splat(if v642 { u32::MAX } else { 0 });
																				break 'b156;
																			}
																		}
																		v650 = v649;
																		v651 = and_r(v637, v650);
																		v652 = any(&v651);
																		if v652 {
																			'b175: {
																				v657 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v638 as u32)), R([vdupq_n_u32(0); 2]))), v651);
																				v658 = v657;
																				v659 = clt_r(v658, v120);
																				v660 = v659;
																				v661 = and_r(v651, v660);
																				v662 = bic_r(v651, v660);
																				v663 = any(&v661);
																				if v663 {
																					'b181: {
																						v666 = lda_u32(v603, v661);
																						v669 = and_r(v605, clt_r(v658, splat(64u32 as u32)));
																						v670 = and_r(v661, v669);
																						v671 = bic_r(v661, v669);
																						v676 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v658)), R([vdupq_n_u32(0); 2]))), v670);
																						v677 = any(&v671);
																						if v677 {
																							v699 = icb434ce01828c263(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v671, a0, v88, v90, v658);
																							v700 = bsl_r(v671, v699, v676);
																							v703 = v700;
																							break 'b181;
																						} else {
																							v703 = v676;
																							break 'b181;
																						}
																					}
																					v704 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v661, a0, v666, v703, splat(4u32 as u32));
																					v680 = v704;
																					break 'b175;
																				} else {
																					v680 = splat64(v43 as u64);
																					break 'b175;
																				}
																			}
																			v681 = bsl_w(v662, v96, v680);
																			v686 = and_r(v659, eq64(and_r(shrv64(v445, and_r(lo::<2, 4>(cat_w(v657, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v688 = and_r(v686, ne64(v681, v96));
																			v690 = and_r(v688, ne64(v681, v99));
																			v693 = and_r(v690, ne64(v681, v102));
																			v694 = and_r(v651, v693);
																			v695 = bsl_r(v694, v658, v639);
																			v696 = bic_r(v651, v447);
																			v697 = any(&v696);
																			if v697 {
																				v706 = v638.wrapping_add(1u32);
																				(v637, v638, v639) = (v696, v706, v695);
																				continue 'l138;
																			} else {
																				v483 = v695;
																				break 'b63;
																			}
																		} else {
																			v483 = v639;
																			break 'b63;
																		}
																	} else {
																		v483 = v639;
																		break 'b63;
																	}
																}
															} else {
																v483 = v572;
																break 'b63;
															}
														} else {
															v483 = v572;
															break 'b63;
														}
													}
												}
											} else {
												v483 = v477;
												break 'b63;
											}
										}
										'b71: {
											v487 = bsl_w(v462, orr_r(v445, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v483, R([vdupq_n_u32(0); 2]))), splat(63)))), v445);
											v488 = cne_r(a7, splat(4294967295u32 as u32));
											v491 = and_r(v488, clt_r(v483, splat(64u32 as u32)));
											v492 = and_r(v462, v491);
											v493 = bic_r(v462, v491);
											v498 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v483)), R([vdupq_n_u32(0); 2]))), v492);
											v499 = any(&v493);
											if v499 {
												v709 = icb434ce01828c263(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v493, a0, v88, v90, v483);
												v710 = bsl_r(v493, v709, v498);
												v713 = v710;
												break 'b71;
											} else {
												v713 = v498;
												break 'b71;
											}
										}
										'b84: {
											v714 = fla((cx.fp as u64).wrapping_add(14080), 8);
											v715 = add64(a0, splat64(180u64 as u64));
											v716 = lda_u32(v715, v462);
											v717 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v716, v713, splat(2u32 as u32));
											{ let i = words2(iota(0)); stj_u64(v462, v717, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v719 = lda_u32(v715, v462);
											v720 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v719, v713, splat(3u32 as u32));
											v721 = lda_u32(v715, v462);
											v722 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v721, v713, splat(4u32 as u32));
											v723 = lda_u32(v715, v462);
											v724 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v723, v713, splat(5u32 as u32));
											v725 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
											v726 = i6425cbd36bd29bc5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v88, v90, v725, v720);
											v728 = eq64(v722, v102);
											v729 = and_r(v462, v728);
											v730 = any(&v729);
											if v730 {
												v732 = fla((cx.fp as u64).wrapping_add(15360), 4);
												{ let i = words2(iota(0)); stj_u32(v729, v446, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v734 = ice28f0bca527842a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v729, a0, a1, a4, v446, v88, v90, v713, v103, v732);
												v736 = cne_r(v734, splat(0u32 as u32));
												v737 = and_r(v729, v736);
												v738 = bsl_r(v737, v734, v448);
												v739 = orr_r(v447, v737);
												v740 = bic_r(v729, v739);
												v741 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
												v742 = bsl_r(v740, v741, v446);
												(v745, v746, v747, v748) = (v740, v739, v742, v738);
												break 'b84;
											} else {
												(v745, v746, v747, v748) = (v34, v447, v446, v448);
												break 'b84;
											}
										}
										'b104: {
											v749 = bic_r(v462, v745);
											v750 = bic_r(v749, v746);
											v751 = any(&v750);
											if v751 {
												'b114: {
													if v466 {
														v765 = bsl_r(v750, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
														v768 = v765;
														break 'b114;
													} else {
														v768 = splat(if v466 { u32::MAX } else { 0 });
														break 'b114;
													}
												}
												v769 = ceq_r(v121, splat(4294967295u32 as u32));
												v770 = eq64(v722, v96);
												v772 = orr_r(v769, v770);
												v773 = bic_r(v750, v772);
												v774 = v768;
												v775 = bic_r(v773, v774);
												v777 = clt_r(v483, v119);
												v778 = bic_r(v775, v777);
												v781 = bsl_r(v773, bsl_r(v775, bsl_r(v778, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v783, v784, v785, v786, v787, v788, v789) = (v750, 0u32, v748, v746, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v449);
												'l123: loop {
													'b131: {
														v790 = any(&v783);
														if v790 {
															v801 = clt_r(splat(v784 as u32), v726);
															v802 = and_r(v783, v801);
															v803 = any(&v802);
															if v803 {
																'b141: {
																	v806 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v808 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v802, a0, v88, v90, v806, v720, splat64(((v784 as i64)) as u64));
																	v810 = ceq_r(v808, splat(4294967295u32 as u32));
																	v811 = and_r(v802, v810);
																	v812 = bsl_r(v811, splat(8u32 as u32), v785);
																	v813 = orr_r(v786, v811);
																	v814 = bic_r(v802, v813);
																	v815 = any(&v814);
																	if v815 {
																		v818 = cat_w(v808, R([vdupq_n_u32(0); 2]));
																		v819 = fla((cx.fp as u64).wrapping_add(16896), 8);
																		v820 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v814, a0, v88, v818, v819);
																		v822 = ceq_r(v820, splat(0u32 as u32));
																		v823 = and_r(v814, v822);
																		v824 = bsl_r(v823, splat(8u32 as u32), v812);
																		v825 = orr_r(v813, v823);
																		v826 = bic_r(v814, v825);
																		v827 = any(&v826);
																		if v827 {
																			'b153: {
																				v837 = ceq_r(v820, splat(1u32 as u32));
																				v838 = v837;
																				v839 = and_r(v826, v838);
																				v840 = any(&v839);
																				if v840 {
																					v843 = ld64n((cx.fp as u64).wrapping_add(16896) as u64);
																					v844 = ica753dedf41e0542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v839, a1, a4, v747, v843);
																					v846 = bsl_r(v839, ceq_r(v844, splat(4294967295u32 as u32)), v837);
																					v849 = v846;
																					break 'b153;
																				} else {
																					v849 = v837;
																					break 'b153;
																				}
																			}
																			v850 = v849;
																			v851 = and_r(v826, v850);
																			v852 = bsl_r(v851, splat(if true { u32::MAX } else { 0 }), v787);
																			v854 = ceq_r(v820, splat(6u32 as u32));
																			v855 = and_r(v826, v854);
																			v856 = bsl_r(v855, splat(if true { u32::MAX } else { 0 }), v788);
																			(v830, v831, v832, v833) = (v825, v824, v852, v856);
																			break 'b141;
																		} else {
																			(v830, v831, v832, v833) = (v825, v824, v787, v788);
																			break 'b141;
																		}
																	} else {
																		(v830, v831, v832, v833) = (v813, v812, v787, v788);
																		break 'b141;
																	}
																}
																v834 = bic_r(v802, v830);
																v835 = any(&v834);
																if v835 {
																	v858 = v784.wrapping_add(1u32);
																	(v783, v784, v785, v786, v787, v788, v789) = (v834, v858, v831, v830, v832, v833, v808);
																	continue 'l123;
																} else {
																	(v792, v793, v794, v795, v796) = (v830, v831, v832, v833, v808);
																	break 'b131;
																}
															} else {
																(v792, v793, v794, v795, v796) = (v786, v785, v787, v788, v789);
																break 'b131;
															}
														} else {
															(v792, v793, v794, v795, v796) = (v786, v785, v787, v788, v789);
															break 'b131;
														}
													}
													v797 = bic_r(v750, v792);
													v798 = any(&v797);
													if v798 {
														'b150: {
															v861 = v770;
															v862 = bic_r(v797, v861);
															v863 = any(&v862);
															if v863 {
																v866 = iabe8cc8c17c29fb6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v862, a1, v724, v726);
																v867 = bsl_r(v862, v866, splat(4294967295u32 as u32));
																v870 = v867;
																break 'b150;
															} else {
																v870 = splat(4294967295u32 as u32);
																break 'b150;
															}
														}
														'b158: {
															v871 = and_r(v797, v861);
															v872 = any(&v871);
															if v872 {
																(v881, v882, v883) = (v871, 0u32, splat(4294967295u32 as u32));
																'l157: loop {
																	'b169: {
																		v884 = any(&v881);
																		if v884 {
																			'b176: {
																				v905 = (v882 < 6u32);
																				if v905 {
																					v909 = bsl_r(v881, ceq_r(v883, splat(4294967295u32 as u32)), splat(if v905 { u32::MAX } else { 0 }));
																					v912 = v909;
																					break 'b176;
																				} else {
																					v912 = splat(if v905 { u32::MAX } else { 0 });
																					break 'b176;
																				}
																			}
																			v913 = v912;
																			v914 = and_r(v881, v913);
																			v915 = any(&v914);
																			if v915 {
																				'b199: {
																					v921 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v882))) as u64)) as u64));
																					v922 = lda_u32(v921, v914);
																					v924 = ne64(cat_w(v922, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v925 = v924;
																					v926 = and_r(v914, v925);
																					v927 = any(&v926);
																					if v927 {
																						v930 = lda_u32(v921, v926);
																						v933 = bsl_r(v926, eq64(cat_w(v930, R([vdupq_n_u32(0); 2])), v724), v924);
																						v936 = v933;
																						break 'b199;
																					} else {
																						v936 = v924;
																						break 'b199;
																					}
																				}
																				v937 = v936;
																				v938 = and_r(v914, v937);
																				v939 = bsl_r(v938, splat(v882 as u32), v883);
																				v940 = bic_r(v914, v792);
																				v941 = any(&v940);
																				if v941 {
																					v943 = v882.wrapping_add(1u32);
																					(v881, v882, v883) = (v940, v943, v939);
																					continue 'l157;
																				} else {
																					v886 = v939;
																					break 'b169;
																				}
																			} else {
																				v886 = v883;
																				break 'b169;
																			}
																		} else {
																			v886 = v883;
																			break 'b169;
																		}
																	}
																	v887 = bic_r(v871, v792);
																	v889 = ceq_r(v886, splat(4294967295u32 as u32));
																	v890 = and_r(v887, v889);
																	v891 = bsl_r(v890, splat(7u32 as u32), v793);
																	v892 = orr_r(v792, v890);
																	v893 = bic_r(v887, v745);
																	v894 = bic_r(v893, v892);
																	v896 = orr_r(v794, v795);
																	v897 = and_r(v894, v896);
																	v898 = bsl_r(v897, splat(5u32 as u32), v891);
																	v899 = orr_r(v892, v897);
																	v900 = bic_r(v894, v745);
																	v901 = bic_r(v900, v899);
																	v902 = bsl_r(v901, splat(5u32 as u32), v796);
																	v903 = bsl_r(v901, v886, v450);
																	(v876, v877, v878, v879) = (v898, v899, v902, v903);
																	break 'b158;
																}
															} else {
																(v876, v877, v878, v879) = (v793, v792, v796, v450);
																break 'b158;
															}
														}
														'b172: {
															if v863 {
																v947 = eq64(v722, v99);
																v948 = and_r(v862, v947);
																v949 = bic_r(v862, v947);
																v952 = and_r(ceq_r(v768, R([vdupq_n_u32(0); 2])), v794);
																v953 = and_r(v948, v952);
																v954 = bsl_r(v953, splat(4u32 as u32), v876);
																v955 = orr_r(v877, v953);
																v956 = bic_r(v948, v745);
																v957 = bic_r(v956, v955);
																v958 = bic_r(v957, v774);
																v960 = bsl_r(v957, bsl_r(v958, splat(4u32 as u32), splat(1u32 as u32)), v878);
																v962 = ceq_r(v870, splat(4294967295u32 as u32));
																v963 = bic_r(v957, v962);
																v965 = bsl_r(v957, bsl_r(v963, v870, splat(255u32 as u32)), v879);
																v966 = bsl_r(v957, splat(1u32 as u32), splat(0u32 as u32));
																v967 = any(&v949);
																if v967 {
																	'b188: {
																		v979 = and_r(v795, v122);
																		v982 = orr_r(v794, and_r(v979, ceq_r(v125, R([vdupq_n_u32(0); 2]))));
																		v983 = v982;
																		v984 = bic_r(v949, v983);
																		v985 = any(&v984);
																		if v985 {
																			'b195: {
																				v988 = v122;
																				v989 = and_r(v984, v988);
																				v990 = any(&v989);
																				if v990 {
																					'b200: {
																						v1007 = eq64(v724, v92);
																						v1008 = v1007;
																						v1009 = bic_r(v989, v1008);
																						v1010 = any(&v1009);
																						if v1010 {
																							v1016 = i4e1555bb93ac1805(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1009, a0, v724);
																							v1017 = bsl_r(v1009, v1016, v1007);
																							v1020 = v1017;
																							break 'b200;
																						} else {
																							v1020 = v1007;
																							break 'b200;
																						}
																					}
																					v1021 = bsl_r(v989, v1020, v122);
																					v1013 = v1021;
																					break 'b195;
																				} else {
																					v1013 = v122;
																					break 'b195;
																				}
																			}
																			v1014 = bsl_r(v984, v1013, v982);
																			v993 = v1014;
																			break 'b188;
																		} else {
																			v993 = v982;
																			break 'b188;
																		}
																	}
																	v996 = orr_r(v768, and_r(v993, v451));
																	v997 = bic_r(v949, v996);
																	v998 = v993;
																	v999 = bic_r(v997, v998);
																	v1002 = bsl_r(v949, bsl_r(v997, bsl_r(v999, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v960);
																	v1003 = bic_r(v949, v962);
																	v1005 = bsl_r(v949, bsl_r(v1003, v870, splat(255u32 as u32)), v965);
																	(v970, v971, v972, v973, v974) = (v955, v1002, v1005, v966, v954);
																	break 'b172;
																} else {
																	(v970, v971, v972, v973, v974) = (v955, v960, v965, v966, v954);
																	break 'b172;
																}
															} else {
																(v970, v971, v972, v973, v974) = (v877, v878, v879, splat(0u32 as u32), v876);
																break 'b172;
															}
														}
														v975 = bic_r(v797, v745);
														v976 = bic_r(v975, v970);
														v977 = any(&v976);
														if v977 {
															'b198: {
																v1023 = ceq_r(v971, splat(1u32 as u32));
																v1026 = orr_r(v1023, ceq_r(v971, splat(2u32 as u32)));
																v1027 = and_r(v976, v1026);
																v1028 = any(&v1027);
																if v1028 {
																	'b201: {
																		v1032 = ceq_r(v870, splat(4294967295u32 as u32));
																		v1033 = bic_r(v1027, v1032);
																		v1034 = any(&v1033);
																		if v1034 {
																			v1090 = ceq_r(v870, splat(2u32 as u32));
																			v1091 = bic_r(v1033, v1090);
																			v1093 = ceq_r(v870, splat(3u32 as u32));
																			v1094 = bic_r(v1091, v1093);
																			v1096 = ceq_r(v870, splat(6u32 as u32));
																			v1097 = bic_r(v1094, v1096);
																			v1101 = bsl_r(v1033, bsl_r(v1091, bsl_r(v1094, bsl_r(v1097, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1104 = v1101;
																			break 'b201;
																		} else {
																			v1104 = splat(4294967295u32 as u32);
																			break 'b201;
																		}
																	}
																	'b211: {
																		v1106 = cne_r(v1104, splat(4294967295u32 as u32));
																		v1107 = and_r(v1027, v1106);
																		v1108 = any(&v1107);
																		if v1108 {
																			'b215: {
																				v1110 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																				v1112 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1107, a0, v88, v90, v1110, v720, cat_w(v1104, R([vdupq_n_u32(0); 2])));
																				v1113 = cne_r(v1112, splat(4294967295u32 as u32));
																				v1114 = v1113;
																				v1115 = and_r(v1107, v1114);
																				v1116 = any(&v1115);
																				if v1116 {
																					v1126 = cat_w(v1112, R([vdupq_n_u32(0); 2]));
																					v1127 = fla((cx.fp as u64).wrapping_add(18688), 8);
																					v1128 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1115, a0, v88, v1126, v1127);
																					v1130 = bsl_r(v1115, ceq_r(v1128, splat(1u32 as u32)), v1113);
																					v1133 = v1130;
																					break 'b215;
																				} else {
																					v1133 = v1113;
																					break 'b215;
																				}
																			}
																			v1134 = v1133;
																			v1135 = and_r(v1107, v1134);
																			v1136 = any(&v1135);
																			if v1136 {
																				v1138 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1139 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																				v1140 = ica753dedf41e0542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1135, a1, a4, v747, v1139);
																				v1142 = cne_r(v1140, splat(4294967295u32 as u32));
																				v1143 = and_r(v1135, v1142);
																				v1144 = any(&v1143);
																				if v1144 {
																					'b236: {
																						v1152 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1140, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1143);
																						v1154 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1152.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1155 = clt_r(v1154, splat(6u32 as u32));
																						v1156 = v1155;
																						v1157 = and_r(v1143, v1156);
																						v1158 = any(&v1157);
																						if v1158 {
																							v1162 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1152.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1164 = ceq_r(v1154, splat(2u32 as u32));
																							v1165 = bic_r(v1157, v1164);
																							v1167 = ceq_r(v1154, splat(3u32 as u32));
																							v1168 = bic_r(v1165, v1167);
																							v1170 = ceq_r(v1154, splat(6u32 as u32));
																							v1171 = bic_r(v1168, v1170);
																							v1176 = bsl_r(v1157, ceq_r(v1162, bsl_r(v1165, bsl_r(v1168, bsl_r(v1171, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1155);
																							v1179 = v1176;
																							break 'b236;
																						} else {
																							v1179 = v1155;
																							break 'b236;
																						}
																					}
																					v1180 = v1179;
																					v1181 = and_r(v1143, v1180);
																					v1182 = bsl_r(v1181, v1152, splat(4294967295u32 as u32));
																					v1119 = v1182;
																					break 'b211;
																				} else {
																					v1119 = splat(4294967295u32 as u32);
																					break 'b211;
																				}
																			} else {
																				v1119 = splat(4294967295u32 as u32);
																				break 'b211;
																			}
																		} else {
																			v1119 = splat(4294967295u32 as u32);
																			break 'b211;
																		}
																	}
																	'b222: {
																		v1121 = cne_r(v1119, splat(4294967295u32 as u32));
																		v1122 = and_r(v1027, v1121);
																		v1123 = bic_r(v1027, v1121);
																		v1124 = any(&v1122);
																		if v1124 {
																			v1185 = bsl_r(v1122, and_r(v1119, splat(255u32 as u32)), splat(255u32 as u32));
																			v1188 = v1185;
																			break 'b222;
																		} else {
																			v1188 = splat(255u32 as u32);
																			break 'b222;
																		}
																	}
																	v1193 = orr_r(ceq_r(and_r(v93, ceq_r(v870, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v768);
																	v1194 = and_r(v1123, v1193);
																	v1195 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	v1196 = bsl_r(v1194, v1195, splat(4294967295u32 as u32));
																	v1197 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	v1198 = bsl_r(v1194, v1197, v1188);
																	v1199 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	{ let i = words2(iota(0)); stj_u32(v1194, add_r(v1199, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1037, v1038) = (v1196, v1198);
																	break 'b198;
																} else {
																	(v1037, v1038) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b198;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v747)), R([vdupq_n_u32(0); 2]))), v976, v971);
															v1048 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1048, v976, (lo::<2, 4>(v724)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v976, v726);
															v1061 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1063 = orr_r(v972, R(core::array::from_fn(|r| vshlq_u32(v781.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1061, v976, orr_r(v1063, R(core::array::from_fn(|r| vshlq_u32(v973.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1071 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1072 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															sta_u32(v1071, v976, (lo::<2, 4>(v1072)));
															v1079 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1079, v976, (lo::<2, 4>(v720)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v976, v1037);
															(v1203, v1204, v1205) = (v976, 0u32, splat(0u32 as u32));
															'l202: loop {
																'b214: {
																	v1206 = any(&v1203);
																	if v1206 {
																		v1225 = clt_r(splat(v1204 as u32), v726);
																		v1226 = and_r(v1203, v1225);
																		v1227 = any(&v1226);
																		if v1227 {
																			'b225: {
																				v1230 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																				v1232 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1226, a0, v88, v90, v1230, v720, splat64(((v1204 as i64)) as u64));
																				v1233 = cat_w(v1232, R([vdupq_n_u32(0); 2]));
																				v1234 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1235 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1226, a0, v88, v1233, v1234);
																				v1236 = add_r(v747, splat(8u32 as u32));
																				v1238 = add_r(v1236, splat(4u32.wrapping_mul(v1204) as u32));
																				v1242 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1238)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1242, v1226, splat(0u32 as u32));
																				v1245 = ceq_r(v1235, splat(1u32 as u32));
																				v1246 = and_r(v1226, v1245);
																				v1247 = any(&v1246);
																				if v1247 {
																					v1250 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																					v1251 = ica753dedf41e0542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1246, a1, a4, v1238, v1250);
																					v1252 = cne_r(v1251, splat(4294967295u32 as u32));
																					v1255 = and_r(v1252, cge_r(v1251, v747));
																					v1256 = and_r(v1246, v1255);
																					v1257 = bic_r(v1246, v1255);
																					v1258 = bsl_r(v1256, splat(3u32 as u32), v1235);
																					v1263 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1251, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																					v1264 = lda_u32(v1263, v1256);
																					v1265 = bsl_r(v1256, v1264, splat(0u32 as u32));
																					v1266 = any(&v1257);
																					if v1266 {
																						v1309 = v1252;
																						v1310 = and_r(v1257, v1309);
																						v1311 = bic_r(v1257, v1309);
																						v1312 = bsl_r(v1310, splat(2u32 as u32), v1258);
																						v1313 = lda_u32(v1263, v1310);
																						v1314 = bsl_r(v1310, v1313, v1265);
																						v1315 = any(&v1311);
																						if v1315 {
																							'b237: {
																								v1319 = and_r(v93, cne_r(v870, splat(4294967295u32 as u32)));
																								v1322 = and_r(v1319, splat(if ((v1204 == 0u32)) { u32::MAX } else { 0 }));
																								v1323 = and_r(v1311, v1322);
																								v1324 = bic_r(v1311, v1322);
																								v1325 = any(&v1323);
																								if v1325 {
																									v1328 = bsl_r(v1323, splat(65535u32 as u32), v1314);
																									v1331 = v1328;
																									break 'b237;
																								} else {
																									v1331 = v1314;
																									break 'b237;
																								}
																							}
																							v1332 = any(&v1324);
																							if v1332 {
																								v1335 = ceq_r(v870, splat(4294967295u32 as u32));
																								v1336 = bic_r(v1324, v1335);
																								v1339 = orr_r(v1038, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1336, v870, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1342 = bsl_r(v1324, orr_r(v1339, splat(v1204.wrapping_shl(16u32 as u32) as u32)), v1331);
																								(v1269, v1270) = (v1312, v1342);
																								break 'b225;
																							} else {
																								(v1269, v1270) = (v1312, v1331);
																								break 'b225;
																							}
																						} else {
																							(v1269, v1270) = (v1312, v1314);
																							break 'b225;
																						}
																					} else {
																						(v1269, v1270) = (v1258, v1265);
																						break 'b225;
																					}
																				} else {
																					(v1269, v1270) = (v1235, splat(0u32 as u32));
																					break 'b225;
																				}
																			}
																			v1271 = ceq_r(v1269, splat(2u32 as u32));
																			v1273 = orr_r(v1271, ceq_r(v1269, splat(4u32 as u32)));
																			v1276 = orr_r(v1273, ceq_r(v1269, splat(5u32 as u32)));
																			v1277 = and_r(v1226, v1276);
																			v1280 = bsl_r(v1277, orr_r(v1205, splat(1u32.wrapping_shl(v1204 as u32) as u32)), v1205);
																			sta_u32(v1242, v1226, v1269);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1238, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1226, v1270);
																			v1292 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1238, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1293 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			sta_u32(v1292, v1226, (lo::<2, 4>(v1293)));
																			v1300 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1238, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1301 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			sta_u32(v1300, v1226, (lo::<2, 4>(shr64(v1301, (32u64 as u32) % 64))));
																			v1306 = bic_r(v1226, v970);
																			v1307 = any(&v1306);
																			if v1307 {
																				v1345 = v1204.wrapping_add(1u32);
																				(v1203, v1204, v1205) = (v1306, v1345, v1280);
																				continue 'l202;
																			} else {
																				v1208 = v1280;
																				break 'b214;
																			}
																		} else {
																			v1208 = v1205;
																			break 'b214;
																		}
																	} else {
																		v1208 = v1205;
																		break 'b214;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v747, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v976, v1208);
																v1218 = bsl_r(v976, add_r(v747, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v726))), v747);
																v1220 = ne64(v722, v96);
																v1221 = and_r(v976, v1220);
																v1222 = bsl_r(v1221, splat(if false { u32::MAX } else { 0 }), v451);
																(v755, v756, v757, v758, v759, v760) = (v970, v1218, v974, v971, v972, v1222);
																break 'b104;
															}
														} else {
															(v755, v756, v757, v758, v759, v760) = (v970, v747, v974, v971, v972, v451);
															break 'b104;
														}
													} else {
														(v755, v756, v757, v758, v759, v760) = (v792, v747, v793, v796, v450, v451);
														break 'b104;
													}
												}
											} else {
												(v755, v756, v757, v758, v759, v760) = (v746, v747, v748, v449, v450, v451);
												break 'b104;
											}
										}
										v761 = bic_r(v462, v755);
										v762 = any(&v761);
										if v762 {
											v1348 = v444.wrapping_add(1u32);
											(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v761, v1348, v487, v756, v755, v757, v758, v759, v760);
											continue 'l31;
										} else {
											(v454, v455, v456) = (v755, v756, v757);
											break 'b43;
										}
									} else {
										(v454, v455, v456) = (v447, v446, v448);
										break 'b43;
									}
								} else {
									(v454, v455, v456) = (v447, v446, v448);
									break 'b43;
								}
							}
							v457 = bic_r(v297, v454);
							v458 = any(&v457);
							if v458 {
								'b60: {
									v1351 = and_r(v457, v218);
									v1352 = any(&v1351);
									if v1352 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1351, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, v141);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1351, splat(0u32 as u32));
										v1402 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
										sta_u32(v232, v1351, v1402);
										v1404 = bsl_r(v1351, splat(0u32 as u32), v456);
										v1405 = orr_r(v454, v1351);
										(v1408, v1409) = (v1405, v1404);
										break 'b60;
									} else {
										(v1408, v1409) = (v454, v456);
										break 'b60;
									}
								}
								v1410 = bic_r(v457, v1408);
								v1411 = any(&v1410);
								if v1411 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1410, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1410, v141);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1410, v127);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1410, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1410, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1410, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1410, splat(4294967295u32 as u32));
									(v1456, v1457, v1458, v1459, v1460) = (v1410, 0u32, v1409, v1408, splat(0u32 as u32));
									'l69: loop {
										'b80: {
											v1461 = any(&v1456);
											if v1461 {
												v1470 = clt_r(splat(v1457 as u32), v127);
												v1471 = and_r(v1456, v1470);
												v1472 = any(&v1471);
												if v1472 {
													'b96: {
														v1476 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1471, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v1457 as i64)) as u64));
														v1478 = ceq_r(v1476, splat(4294967295u32 as u32));
														v1479 = and_r(v1471, v1478);
														v1480 = bsl_r(v1479, splat(8u32 as u32), v1458);
														v1481 = orr_r(v1459, v1479);
														v1482 = bic_r(v1471, v1481);
														v1483 = any(&v1482);
														if v1483 {
															'b105: {
																v1486 = cat_w(v1476, R([vdupq_n_u32(0); 2]));
																v1487 = fla((cx.fp as u64).wrapping_add(14080), 8);
																v1488 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1482, a0, v88, v1486, v1487);
																v1489 = add_r(v455, splat(8u32 as u32));
																v1491 = add_r(v1489, splat(4u32.wrapping_mul(v1457) as u32));
																v1493 = ceq_r(v1488, splat(1u32 as u32));
																v1494 = and_r(v1482, v1493);
																v1495 = bic_r(v1482, v1493);
																v1496 = any(&v1494);
																if v1496 {
																	v1505 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v1506 = ica753dedf41e0542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1494, a1, a4, v455, v1505);
																	v1508 = ceq_r(v1506, splat(4294967295u32 as u32));
																	v1509 = and_r(v1494, v1508);
																	v1510 = bsl_r(v1509, splat(6u32 as u32), v1480);
																	v1511 = orr_r(v1481, v1509);
																	v1512 = bic_r(v1494, v1511);
																	v1513 = bsl_r(v1512, splat(2u32 as u32), v1488);
																	v1519 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1506, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1512);
																	v1520 = bsl_r(v1512, v1519, splat(0u32 as u32));
																	(v1523, v1524, v1525, v1526) = (v1513, v1510, v1511, v1520);
																	break 'b105;
																} else {
																	(v1523, v1524, v1525, v1526) = (v1488, v1480, v1481, splat(0u32 as u32));
																	break 'b105;
																}
															}
															v1528 = ceq_r(v1523, splat(6u32 as u32));
															v1529 = and_r(v1495, v1528);
															v1530 = bic_r(v1495, v1528);
															v1531 = bsl_r(v1529, splat(6u32 as u32), v1524);
															v1532 = orr_r(v1525, v1529);
															v1534 = ceq_r(v1523, splat(0u32 as u32));
															v1535 = and_r(v1530, v1534);
															v1536 = bsl_r(v1535, splat(8u32 as u32), v1531);
															v1537 = orr_r(v1532, v1535);
															v1538 = bic_r(v1482, v1537);
															v1539 = any(&v1538);
															if v1539 {
																v1543 = bsl_r(v1538, orr_r(v1460, splat(1u32.wrapping_shl(v1457 as u32) as u32)), v1460);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1491)), R([vdupq_n_u32(0); 2]))), v1538, v1523);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1491, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1538, v1526);
																v1559 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1491, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1560 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1559, v1538, (lo::<2, 4>(v1560)));
																v1567 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1491, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1568 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1567, v1538, (lo::<2, 4>(shr64(v1568, (32u64 as u32) % 64))));
																(v1499, v1500, v1501) = (v1537, v1536, v1543);
																break 'b96;
															} else {
																(v1499, v1500, v1501) = (v1537, v1536, v1460);
																break 'b96;
															}
														} else {
															(v1499, v1500, v1501) = (v1481, v1480, v1460);
															break 'b96;
														}
													}
													v1502 = bic_r(v1471, v1499);
													v1503 = any(&v1502);
													if v1503 {
														v1575 = v1457.wrapping_add(1u32);
														(v1456, v1457, v1458, v1459, v1460) = (v1502, v1575, v1500, v1499, v1501);
														continue 'l69;
													} else {
														(v1463, v1464, v1465) = (v1499, v1501, v1500);
														break 'b80;
													}
												} else {
													(v1463, v1464, v1465) = (v1459, v1460, v1458);
													break 'b80;
												}
											} else {
												(v1463, v1464, v1465) = (v1459, v1460, v1458);
												break 'b80;
											}
										}
										v1466 = bic_r(v1410, v1463);
										v1467 = any(&v1466);
										if v1467 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1466, v1464);
											v1584 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
											sta_u32(v232, v1466, v1584);
											v1586 = bsl_r(v1466, splat(0u32 as u32), v1465);
											v84 = v1586;
											break 'b5;
										} else {
											v84 = v1465;
											break 'b5;
										}
									}
								} else {
									v84 = v1409;
									break 'b5;
								}
							} else {
								v84 = v456;
								break 'b5;
							}
						}
					} else {
						v84 = v295;
						break 'b5;
					}
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v82 = ib91baa87e2548b22(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v59, v63, a2, a3, a4, v68, a6, a7, a8);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4f3764c14abc0ace(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v20: u32;
	let mut v25: u32;
	'b3: {
		v0 = k;
		v15 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v15 == 17u32)) {
			v18 = i4320cbb4a25f3690(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = v18;
			break 'b3;
		} else {
			v20 = i2e02b9bbbc8d9ff5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			if ((v20 > 1u32)) {
				v25 = a3.wrapping_add(1u32);
				v23 = v25;
				break 'b3;
			} else {
				v23 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4f94ae626d24512a(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: bool, a4: i64, a5: i64) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(8960), 368);
			v19 = fla((cx.fp as u64).wrapping_add(40704), 368);
			v20 = fla((cx.fp as u64).wrapping_add(52480), 368);
			i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v2, a0, splat(v14 as u32));
			v22 = fla((cx.fp as u64).wrapping_add(94208), 368);
			cpyb((cx.fp as u64).wrapping_add(52480), (cx.fp as u64).wrapping_add(94208), &v2, 368);
			cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52480), &v2, 368);
			v25 = fla((cx.fp as u64).wrapping_add(41008), 368);
			{ let i = words2(iota(0)); stj_u32(v2, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(41008)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v27 = fla((cx.fp as u64).wrapping_add(40984), 368);
			{ let i = words2(iota(0)); stj_u64(v2, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(40984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v29 = fla((cx.fp as u64).wrapping_add(40968), 368);
			{ let i = words2(iota(0)); stj_u64(v2, a1, |j| (((cx.fp as u64).wrapping_add(40968)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v31 = fla((cx.fp as u64).wrapping_add(40976), 368);
			{ let i = words2(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(40976)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v33 = fla((cx.fp as u64).wrapping_add(64512), 368);
			cpyb((cx.fp as u64).wrapping_add(64512), (cx.fp as u64).wrapping_add(40704), &v2, 368);
			v35 = fla((cx.fp as u64).wrapping_add(20736), 368);
			cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(64512), &v2, 368);
			cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20736), &v2, 368);
			v38 = ia17054bbfa63e32c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v2, v18);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v51, a0, v14, v43, 2u32);
							v56 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v51, a0, v14, v43, 3u32);
							v57 = (!a3);
							if v57 {
								v60 = lt64s(splat64(a4 as u64), v55);
								v61 = eq64(splat64(a4 as u64), v55);
								v66 = bsl_r(v51, ceq_r(orr_r(v60, and_r(v61, lt64s(splat64(a5 as u64), v56))), R([vdupq_n_u32(0); 2])), splat(if v57 { u32::MAX } else { 0 }));
								v69 = v66;
								break 'b11;
							} else {
								v69 = splat(if v57 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v70 = v69;
							v71 = and_r(v51, v70);
							v72 = bic_r(v51, v71);
							v73 = any(&v72);
							if v73 {
								'b17: {
									v75 = ceq_r(v44, splat(4294967295u32 as u32));
									v76 = v75;
									v77 = bic_r(v72, v76);
									v78 = any(&v77);
									if v78 {
										v85 = lt64s(v55, v45);
										v86 = eq64(v55, v45);
										v90 = bsl_r(v77, orr_r(v85, and_r(v86, lt64s(v56, v46))), v75);
										v93 = v90;
										break 'b17;
									} else {
										v93 = v75;
										break 'b17;
									}
								}
								v94 = v93;
								v95 = and_r(v72, v94);
								v96 = bsl_r(v95, v43, v44);
								v97 = bsl_w(v95, v55, v45);
								v98 = bsl_w(v95, v56, v46);
								(v81, v82, v83) = (v96, v97, v98);
								break 'b16;
							} else {
								(v81, v82, v83) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v100 = ia17054bbfa63e32c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v51, v18);
							(v42, v43, v44, v45, v46) = (v51, v100, v81, v82, v83);
							continue 'l4;
						} else {
							v40 = v81;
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

