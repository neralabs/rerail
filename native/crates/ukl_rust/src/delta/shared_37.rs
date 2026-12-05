//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `blob_find`, called.
pub(super) unsafe fn i996e91694f2ea180(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: R<4>;
	let mut v20: i64;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v48: R<2>;
	let mut v62: bool;
	let mut v73: bool;
	let mut v64: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v111: u64;
	let mut v112: R<2>;
	let mut v115: R<4>;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v122: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v93: i64;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v100: u32;
	let mut v134: R<2>;
	v4 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	v18 = fla((cx.fp as u64).wrapping_add(6400), 352);
	v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
	v21 = fla((cx.fp as u64).wrapping_add(36608), 352);
	v22 = fla((cx.fp as u64).wrapping_add(47872), 352);
	i7727a0e11780b2b7(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v4, a0, a1);
	v24 = fla((cx.fp as u64).wrapping_add(88064), 352);
	cpyb((cx.fp as u64).wrapping_add(47872), (cx.fp as u64).wrapping_add(88064), &v4, 352);
	cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(47872), &v4, 352);
	v27 = fla((cx.fp as u64).wrapping_add(36908), 352);
	{ let i = words2(iota(0)); stj_u32(v4, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(36908)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(36888), 352);
	{ let i = words2(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(36888)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(36872), 352);
	{ let i = words2(iota(0)); stj_u64(v4, splat64(v20 as u64), |j| (((cx.fp as u64).wrapping_add(36872)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(59392), (cx.fp as u64).wrapping_add(36608), &v4, 352);
	v35 = fla((cx.fp as u64).wrapping_add(17664), 352);
	cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v4, 352);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v4, 352);
	v38 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, v18);
	(v40, v41, v42, v43) = (v4, v38, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v44 = any(&v40);
			if v44 {
				v52 = cne_r(v41, splat(4294967295u32 as u32));
				v53 = and_r(v40, v52);
				v54 = any(&v53);
				if v54 {
					(v59, v60, v61) = (v53, 1u32, splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b12: {
							v62 = any(&v59);
							if v62 {
								'b13: {
									v73 = (v60 < 4u32);
									if v73 {
										v76 = bsl_r(v59, v61, splat(if v73 { u32::MAX } else { 0 }));
										v79 = v76;
										break 'b13;
									} else {
										v79 = splat(if v73 { u32::MAX } else { 0 });
										break 'b13;
									}
								}
								v80 = v79;
								v81 = and_r(v59, v80);
								v82 = any(&v81);
								if v82 {
									v84 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v81, a0, a1, v41);
									v85 = fla((cx.fp as u64).wrapping_add(36608), 80);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v81, a0, v84);
									v87 = fla((cx.fp as u64).wrapping_add(48640), 80);
									cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v81, 80);
									v89 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v81, v85, v41, splat(v60 as u32));
									v93 = (((a2.wrapping_add((((v60 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
									v95 = bsl_r(v81, eq64(v89, splat64(v93 as u64)), v61);
									v96 = bic_r(v81, v42);
									v97 = any(&v96);
									if v97 {
										v100 = v60.wrapping_add(1u32);
										(v59, v60, v61) = (v96, v100, v95);
										continue 'l7;
									} else {
										v64 = v95;
										break 'b12;
									}
								} else {
									v64 = v61;
									break 'b12;
								}
							} else {
								v64 = v61;
								break 'b12;
							}
						}
						'b18: {
							v65 = bic_r(v53, v42);
							v67 = ceq_r(v64, R([vdupq_n_u32(0); 2]));
							v68 = and_r(v65, v67);
							v69 = bic_r(v65, v68);
							v70 = bic_r(v69, v42);
							v71 = any(&v70);
							if v71 {
								v103 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, a0, a1, v41);
								v104 = fla((cx.fp as u64).wrapping_add(36608), 80);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, a0, v103);
								v106 = fla((cx.fp as u64).wrapping_add(48640), 80);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v70, 80);
								v108 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, v104, v41, splat(4u32 as u32));
								(((a3 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v108)))[last(&v70)] as u32));
								v111 = a3.wrapping_add(4u64);
								v112 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, a0, a1, v41);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, a0, v112);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v70, 80);
								v115 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, v104, v41, splat(5u32 as u32));
								(((v111 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v115)))[last(&v70)] as u32));
								v118 = a3.wrapping_add(8u64);
								v119 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, a0, a1, v41);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, a0, v119);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v70, 80);
								v122 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, v104, v41, splat(6u32 as u32));
								(((v118 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v122)))[last(&v70)] as u32));
								v125 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v43);
								v126 = orr_r(v42, v70);
								(v129, v130) = (v126, v125);
								break 'b18;
							} else {
								(v129, v130) = (v42, v43);
								break 'b18;
							}
						}
						v131 = bic_r(v53, v129);
						v132 = any(&v131);
						if v132 {
							v134 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v131, v18);
							(v40, v41, v42, v43) = (v131, v134, v129, v130);
							continue 'l1;
						} else {
							(v46, v47) = (v129, v130);
							break 'b6;
						}
					}
				} else {
					(v46, v47) = (v42, v43);
					break 'b6;
				}
			} else {
				(v46, v47) = (v42, v43);
				break 'b6;
			}
		}
		v48 = bic_r(v4, v46);
		return bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v47);
	}
}

/// `bi_kept`, called.
pub(super) unsafe fn i99c052df0736a797(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v8: u32;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	'b3: {
		v0 = k;
		v6 = (((a1 as u64)) as *const u32).read_unaligned();
		v8 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v9 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v0, a0, v6, a2);
		v10 = cne_r(v9, splat(4294967295u32 as u32));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = fla((cx.fp as u64).wrapping_add(13056), 80);
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v12, a0, v9);
			v17 = fla((cx.fp as u64).wrapping_add(25088), 80);
			cpyb((cx.fp as u64).wrapping_add(13056), (cx.fp as u64).wrapping_add(25088), &v12, 80);
			v19 = i25071f056442ebb2(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v12, splat64(a0 as u64), splat(v6 as u32), v9, v15, a2);
			v20 = bsl_r(v12, v19, v10);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v10;
			break 'b3;
		}
	}
	'b8: {
		v24 = v23;
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			'b9: {
				v28 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v25, a0, v8, a2);
				v29 = cne_r(v28, splat(4294967295u32 as u32));
				v30 = v29;
				v31 = and_r(v25, v30);
				v32 = any(&v31);
				if v32 {
					v37 = fla((cx.fp as u64).wrapping_add(13056), 80);
					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v31, a0, v28);
					v39 = fla((cx.fp as u64).wrapping_add(25088), 80);
					cpyb((cx.fp as u64).wrapping_add(13056), (cx.fp as u64).wrapping_add(25088), &v31, 80);
					v41 = i25071f056442ebb2(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v31, splat64(a0 as u64), splat(v8 as u32), v28, v37, a2);
					v42 = bsl_r(v31, v41, v29);
					v45 = v42;
					break 'b9;
				} else {
					v45 = v29;
					break 'b9;
				}
			}
			v46 = bsl_r(v25, v45, v23);
			v35 = v46;
			break 'b8;
		} else {
			v35 = v23;
			break 'b8;
		}
	}
	return v35;
}

/// `sk_page_add`, called.
pub(super) unsafe fn i9a29af91e538d2d5(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: i64;
	let mut v19: R<4>;
	let mut v20: i64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u64;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: u64;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v68: R<2>;
	'b5: {
		v6 = k;
		v17 = a0.wrapping_add(24u64);
		v18 = (((v17 as u64)) as *const i64).read_unaligned();
		v19 = sub64(a1, splat64(v18 as u64));
		v20 = (((v17 as u64)) as *const i64).read_unaligned();
		v21 = ge64s(a1, splat64(v20 as u64));
		v23 = and_r(v21, ge64s(v19, splat64((0i64 as i64) as u64)));
		v26 = and_r(v23, lt64s(v19, splat64((4096i64 as i64) as u64)));
		v27 = bic_r(v6, v26);
		v29 = bsl_r(v27, splat(4294967295u32 as u32), (lo::<2, 4>(v19)));
		v31 = ceq_r(v29, splat(4294967295u32 as u32));
		v32 = and_r(v6, v31);
		v33 = bic_r(v6, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = a0.wrapping_add(2384u64);
				v39 = add64(splat64(v36 as u64), mul64(cat_w(v29, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v40 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
				v41 = cat_w(v40, R([vdupq_n_u32(0); 2]));
				v43 = eq64(v41, splat64(0u64 as u64));
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					v50 = a0.wrapping_add(32u64);
					v51 = (((v50 as u64)) as *const u64).read_unaligned();
					(((v50 as u64)) as *mut u64).write_unaligned(v51.wrapping_add(1u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v56 = a0.wrapping_add(40u64);
			v58 = mul64(mul64(splat64(2u64 as u64), v41), splat64(a2 as u64));
			v60 = add64(v58, splat64(a2.wrapping_mul(a2) as u64));
			v61 = (((v56 as u64)) as *const u64).read_unaligned();
			(((v56 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v61 as u64), v60))[last(&v33)] as u64));
			v64 = (a2 as u32);
			v65 = ld_u32((0u64.wrapping_add((v36 as u64))) as *const u8, ix_on(v33, v29), 4);
			{ let i = words2(v29); stj_u32(v33, add_r(v65, splat(v64 as u32)), |j| ((0u64.wrapping_add((v36 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v68 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v68;
			break 'b5;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v48;
}

/// `src_get`, called.
pub(super) unsafe fn i9a2aa153e249a1c1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: i64;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v55: bool;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v13, v16, a1, a2);
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b11: {
				v25 = fla((cx.fp as u64).wrapping_add(7680), 80);
				v26 = fla((cx.fp as u64).wrapping_add(7168), 4);
				v27 = fla((cx.fp as u64).wrapping_add(7424), 1);
				v28 = fla((cx.fp as u64).wrapping_add(10240), 80);
				icef255b80c627c6f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, a0, a1, v26, v27);
				v30 = fla((cx.fp as u64).wrapping_add(29184), 80);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(29184), &v22, 80);
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v22, 80);
				v33 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v34 = v33;
				v35 = and_r(v22, v34);
				v36 = bic_r(v22, v34);
				v37 = any(&v35);
				if v37 {
					'b12: {
						v43 = lda_u32(add64(a0, splat64(192u64 as u64)), v35);
						v44 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(4 * r))));
						v45 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v35, a0, v43, v44);
						v46 = fla((cx.fp as u64).wrapping_add(19712), 80);
						v47 = (l64(a0)[first(&v35) & 7] as u64);
						v49 = eq64(a0, splat64(v47 as u64));
						v50 = bic_r(v35, v49);
						v51 = any(&v50);
						if v51 {
							i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v35, a0, v45);
							v58 = fla((cx.fp as u64).wrapping_add(31744), 80);
							cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(31744), &v35, 80);
							break 'b12;
						} else {
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v35, v47, v45);
							v62 = fla((cx.fp as u64).wrapping_add(31744), 80);
							cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(31744), &v35, 80);
							break 'b12;
						}
					}
					v65 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v35, v46, v44, a2);
					v54 = v65;
					break 'b11;
				} else {
					v54 = splat64(v7 as u64);
					break 'b11;
				}
			}
			'b15: {
				v55 = any(&v36);
				if v55 {
					v67 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(4 * r))));
					v68 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v36, v25, v67, a2);
					v69 = bsl_w(v36, v68, v54);
					v72 = v69;
					break 'b15;
				} else {
					v72 = v54;
					break 'b15;
				}
			}
			v73 = bsl_w(v22, v72, v21);
			v40 = v73;
			break 'b8;
		} else {
			v40 = v21;
			break 'b8;
		}
	}
	return v40;
}

/// `killed_above`, called.
pub(super) unsafe fn i9a940003ad38d511(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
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
		v15 = ia48004150b2f0934(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v14, a3);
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
									v58 = i1e4c9ea4e8714516(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, v46, v48, a3);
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
									v66 = icd4d75a845eb4e45(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v54, v46, a2, a3);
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

/// `consolidate_ranks_items_n`, called.
pub(super) unsafe fn i9ac1eadfe43cdb00(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v46: u32;
	let mut v37: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v43: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v63: u64;
	let mut v65: u32;
	let mut v66: u32;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		ideedcaf93ef28f91(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, true);
		v13 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v46 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v37 = (((v16 as u64)) as *const u64).read_unaligned();
				v39 = (((v37.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
				v41 = (((v29 as u64)) as *const u64).read_unaligned();
				v43 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v39 > v43)) {
					v50 = v39;
					break 'b6;
				} else {
					v50 = v43;
					break 'b6;
				}
			}
			v51 = (cx.fp as u64).wrapping_add(25088);
			idfbfbd1117623065(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v10);
			v53 = (cx.fp as u64).wrapping_add(54784);
			core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 216);
			v55 = (((v51 as u64)) as *const u32).read_unaligned();
			v56 = (cx.fp as u64).wrapping_add(32000);
			idfbfbd1117623065(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v10);
			core::ptr::copy((v53 as u64) as *const u8, (v56 as u64) as *mut u8, 216);
			v60 = (((v56.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v61 = v55.wrapping_add(v60);
			core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v63 = (((v29 as u64)) as *const u64).read_unaligned();
			v65 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v66 = v61.wrapping_mul(v65);
			if ((v50 > v66)) {
				v46 = v50;
				break 'b3;
			} else {
				v46 = v66;
				break 'b3;
			}
		}
	}
	return v46;
}

/// `same_key`, called.
pub(super) unsafe fn i9ae6f86f3a388c85(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v33: u64;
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
	let mut v48: u32;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, 0u32, splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(splat(v16 as u32), a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v33 = (4u32.wrapping_mul(v16) as u64);
					v36 = and_r((lo::<2, 4>(shr64(a1, (v33 as u32) % 64))), splat(15u32 as u32));
					v37 = i9a2aa153e249a1c1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a3, v36);
					v38 = i9a2aa153e249a1c1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18) = (v44, v48, v42, v43);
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

/// `semi_change_header_inner`, called.
pub(super) unsafe fn i9b0672f9e49f3f46(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v108: R<2>;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v136: R<2>;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v137: R<2>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u64;
	let mut v164: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v304: u64;
	v36 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (cx.fp as u64).wrapping_add(7936);
	v81 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v83 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v83 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	core::ptr::copy((v81 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v108 = add_r(splat(a27.wrapping_sub(v90).wrapping_mul(8u32) as u32), a28);
			v113 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v108, splat(v113 as u32));
			v115 = v114;
			v116 = bic_r(v36, v115);
			v117 = any(&v116);
			if v117 {
				'b8: {
					v120 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v121 = (v120 != 0u32);
					if v121 {
						v136 = splat(if v121 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v132 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v134 = bsl_r(v116, splat(if ((v132 != 0u32)) { u32::MAX } else { 0 }), splat(if v121 { u32::MAX } else { 0 }));
						v136 = v134;
						break 'b8;
					}
				}
				v137 = bsl_r(v116, v136, v114);
				v124 = v137;
				break 'b7;
			} else {
				v124 = v114;
				break 'b7;
			}
		}
		v125 = v124;
		v126 = and_r(v36, v125);
		v127 = bic_r(v36, v126);
		v128 = any(&v127);
		if v128 {
			'b13: {
				v139 = v97.wrapping_add(56u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				if ((((v140.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v146 = v94.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v147);
					v150 = (((v97.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, ((v150 as u32)));
					ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v148, v152);
					v154 = (((v146 as u64)) as *const u32).read_unaligned();
					v155 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v154);
					v156 = (((v80 as u64)) as *const u64).read_unaligned();
					v157 = (((v146 as u64)) as *const u32).read_unaligned();
					v158 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v156, v157);
					v160 = (((v158.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v155, v160);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v164 = (((v139 as u64)) as *const u32).read_unaligned();
			if ((((v164.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
				v169 = v94.wrapping_add(16u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v170);
				(((v171.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
				v174 = (((v169 as u64)) as *const u32).read_unaligned();
				v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v174);
				(((v175.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v178 = (((v169 as u64)) as *const u32).read_unaligned();
				v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v178);
				(((v179.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v182 = (((v169 as u64)) as *const u32).read_unaligned();
				v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v182);
				(((v183.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v186 = (((v169 as u64)) as *const u32).read_unaligned();
				v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v186);
				(((v187.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v190 = (((v169 as u64)) as *const u32).read_unaligned();
				v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v190);
				(((v191.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v194 = (((v169 as u64)) as *const u32).read_unaligned();
				v195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v194);
				(((v195.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v198 = (((v169 as u64)) as *const u32).read_unaligned();
				v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v198);
				(((v199.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v202 = (((v169 as u64)) as *const u32).read_unaligned();
				v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v202);
				(((v203.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v206 = (((v169 as u64)) as *const u32).read_unaligned();
				v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v206);
				(((v207.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v210 = (((v169 as u64)) as *const u32).read_unaligned();
				v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v210);
				(((v211.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v214 = (((v169 as u64)) as *const u32).read_unaligned();
				v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v214);
				(((v215.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v218 = (((v169 as u64)) as *const u32).read_unaligned();
				v219 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v218);
				(((v219.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
				v222 = (((v169 as u64)) as *const u32).read_unaligned();
				v223 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v222);
				(((v223.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v226 = (((v169 as u64)) as *const u32).read_unaligned();
				v227 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v226);
				(((v227.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = (((v169 as u64)) as *const u32).read_unaligned();
				v231 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v230);
				(((v231.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v234 = (((v169 as u64)) as *const u32).read_unaligned();
				v235 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v234);
				(((v235.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v238 = (((v169 as u64)) as *const u32).read_unaligned();
				v239 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v238);
				(((v239.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v242 = (((v169 as u64)) as *const u32).read_unaligned();
				v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v242);
				(((v243.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v246 = (((v169 as u64)) as *const u32).read_unaligned();
				v247 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v246);
				(((v247.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v250 = (((v169 as u64)) as *const u32).read_unaligned();
				v251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v250);
				(((v251.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v254 = (((v169 as u64)) as *const u32).read_unaligned();
				v255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v254);
				(((v255.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v258 = (((v169 as u64)) as *const u32).read_unaligned();
				v259 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v258);
				(((v259.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v262 = (((v169 as u64)) as *const u32).read_unaligned();
				v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v262);
				(((v263.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v266 = (((v169 as u64)) as *const u32).read_unaligned();
				v267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v266);
				(((v267.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v270 = (((v169 as u64)) as *const u32).read_unaligned();
				v271 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v270);
				(((v271.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v274 = (((v169 as u64)) as *const u32).read_unaligned();
				v275 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v274);
				(((v275.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v278 = (((v169 as u64)) as *const u32).read_unaligned();
				v279 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v278);
				(((v279.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v282 = (((v169 as u64)) as *const u32).read_unaligned();
				v283 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v282);
				(((v283.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v286 = (((v169 as u64)) as *const u32).read_unaligned();
				v287 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v286);
				(((v287.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v290 = (((v169 as u64)) as *const u32).read_unaligned();
				v291 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v290);
				(((v291.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v294 = (((v169 as u64)) as *const u32).read_unaligned();
				v295 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v294);
				(((v295.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v298 = (((v169 as u64)) as *const u32).read_unaligned();
				v299 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v298);
				v300 = (((v80 as u64)) as *const u64).read_unaligned();
				v301 = (((v169 as u64)) as *const u32).read_unaligned();
				v302 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v300, v301);
				v304 = (((v302.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v299, v304);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_encsum`, called.
pub(super) unsafe fn i9b40207e68d9aa15(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	v0 = k;
	v8 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
	v9 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
	v10 = add64(a0, splat64(336u64 as u64));
	v11 = lda_u32(v10, v0);
	v12 = bsl_r(v0, { let w0 = words2(v9); let w1 = words2(v11); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v13 = lda_u32(v10, v0);
	v14 = bsl_r(v0, { let w0 = words2(v9); let w1 = words2(v13); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v15 = add64(a0, splat64(240u64 as u64));
	v17 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
	v18 = i2799fd9fe30ef827(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, v15, v17, v14);
	v20 = cge_r(v8, v18);
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v21);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla((cx.fp as u64).wrapping_add(12288), 32);
			v26 = (l64(v15)[first(&v22) & 7] as u64);
			v28 = eq64(v15, splat64(v26 as u64));
			v29 = bic_r(v22, v28);
			v30 = any(&v29);
			if v30 {
				i188e6830dfb1bddf(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v22, v15, v14, v8, v12);
				v34 = fla((cx.fp as u64).wrapping_add(18944), 32);
				cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(18944), &v22, 32);
				break 'b5;
			} else {
				i4c866704357c4359(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v22, v26, v14, v8, v12);
				v38 = fla((cx.fp as u64).wrapping_add(18944), 32);
				cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(18944), &v22, 32);
				break 'b5;
			}
		}
		v41 = fla((cx.fp as u64).wrapping_add(13824), 104);
		cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 104), l64(v15), &v22, 104);
		v43 = fla((cx.fp as u64).wrapping_add(13864), 104);
		v44 = ld_u32(((cx.fp as u64).wrapping_add(13864)) as *const u8, iota(0), 104);
		v45 = fla((cx.fp as u64).wrapping_add(13920), 104);
		v46 = ld_u32(((cx.fp as u64).wrapping_add(13920)) as *const u8, iota(0), 104);
		i173c327645b53a76(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v22, a0, v25, add_r(v44, mul_r(add_r(mul_r(add_r(mul_r(v14, v46), v12), splat(6u32 as u32)), v8), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `fx_own`, called.
pub(super) unsafe fn i9b8910276b3dc34b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v11 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32))));
		v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-3)))), splat(v11 as u32)));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v18, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v9 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `wv_cell`, called.
pub(super) unsafe fn i9b8c3cc2e999e14a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: i64;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v219: u64;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: i64;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v241: R<4>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v252: u64;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v275: R<4>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: R<2>;
	let mut v288: R<4>;
	let mut v293: u64;
	let mut v295: R<2>;
	let mut v300: R<2>;
	let mut v302: R<4>;
	let mut v303: R<2>;
	let mut v289: R<2>;
	let mut v291: R<4>;
	'b5: {
		v2 = k;
		v33 = ceq_r(a5, splat(0u32 as u32));
		v34 = and_r(v2, v33);
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v39 = ceq_r(a3, splat(6u32 as u32));
			v40 = and_r(v35, v39);
			v41 = a1.wrapping_add(16u64);
			v42 = (((base_on(&v40, (v41 as u64)) as u64)) as *const u64).read_unaligned();
			v43 = ceq_r(a5, splat(1u32 as u32));
			v44 = v43;
			v45 = bic_r(v40, v44);
			v46 = bsl_r(v45, splat(324u32 as u32), splat(320u32 as u32));
			v49 = ld_u32(base_on(&v40, 0u64.wrapping_add((v42 as u64))), ix_on(v40, v46), 1);
			v51 = bsl_w(v40, cat_w(v49, R([vdupq_n_u32(0); 2])), a2);
			v52 = orr_r(v34, v40);
			v53 = bic_r(v35, v52);
			v54 = any(&v53);
			if v54 {
				'b8: {
					v59 = cle_r(a3, splat(1u32 as u32));
					v60 = ceq_r(a5, splat(2u32 as u32));
					v62 = and_r(v59, v60);
					v63 = and_r(v53, v62);
					v64 = any(&v63);
					if v64 {
						v68 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						v69 = a1.wrapping_add(8u64);
						v70 = (((v69 as u64)) as *const u64).read_unaligned();
						v71 = a1.wrapping_add(32u64);
						v72 = (((v69 as u64)) as *const u64).read_unaligned();
						v73 = i8b76d6bda485f325(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v63, v70, v71, v72, a4);
						v75 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v73));
						v78 = ld_u32((0u64.wrapping_add((v68 as u64))) as *const u8, ix_on(v63, v75), 1);
						v81 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v78, splat(65535u32 as u32))));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v81), 1);
						v86 = bsl_w(v63, cat_w(v84, R([vdupq_n_u32(0); 2])), v51);
						v87 = orr_r(v52, v63);
						(v90, v91) = (v87, v86);
						break 'b8;
					} else {
						(v90, v91) = (v52, v51);
						break 'b8;
					}
				}
				v92 = bic_r(v53, v90);
				v93 = any(&v92);
				if v93 {
					'b13: {
						v95 = ceq_r(a3, splat(0u32 as u32));
						v96 = ceq_r(a5, splat(3u32 as u32));
						v98 = and_r(v95, v96);
						v99 = and_r(v92, v98);
						v100 = any(&v99);
						if v100 {
							v103 = a1.wrapping_add(8u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							v105 = a1.wrapping_add(32u64);
							v106 = (((v103 as u64)) as *const u64).read_unaligned();
							v107 = i34d30b9adc805378(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v99, v104, v105, v106, a4);
							v109 = bsl_w(v99, cat_w(v107, R([vdupq_n_u32(0); 2])), v91);
							v110 = orr_r(v90, v99);
							(v113, v114) = (v110, v109);
							break 'b13;
						} else {
							(v113, v114) = (v90, v91);
							break 'b13;
						}
					}
					v115 = bic_r(v92, v113);
					v116 = any(&v115);
					if v116 {
						'b18: {
							v120 = and_r(v95, ceq_r(a5, splat(4u32 as u32)));
							v121 = and_r(v115, v120);
							v122 = any(&v121);
							if v122 {
								v125 = a1.wrapping_add(8u64);
								v126 = (((v125 as u64)) as *const u64).read_unaligned();
								v127 = a1.wrapping_add(32u64);
								v128 = (((v125 as u64)) as *const u64).read_unaligned();
								v129 = ie2dd0d4180262535(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v121, v126, v127, v128, a4);
								v131 = bsl_w(v121, cat_w(v129, R([vdupq_n_u32(0); 2])), v114);
								v132 = orr_r(v113, v121);
								(v135, v136) = (v132, v131);
								break 'b18;
							} else {
								(v135, v136) = (v113, v114);
								break 'b18;
							}
						}
						v137 = bic_r(v115, v135);
						v138 = any(&v137);
						if v138 {
							'b23: {
								v140 = ceq_r(a3, splat(2u32 as u32));
								v141 = ceq_r(a3, splat(3u32 as u32));
								v144 = and_r(orr_r(v140, v141), v43);
								v145 = and_r(v137, v144);
								v146 = any(&v145);
								if v146 {
									v149 = a1.wrapping_add(8u64);
									v150 = (((v149 as u64)) as *const u64).read_unaligned();
									v151 = a1.wrapping_add(32u64);
									v152 = (((v149 as u64)) as *const u64).read_unaligned();
									v153 = idbffe2530f711401(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v145, v150, v151, v152, a4);
									v155 = ceq_r(v153, splat(4294967295u32 as u32));
									v156 = bic_r(v145, v155);
									v157 = bsl_r(v156, v153, splat(4294967295u32 as u32));
									v159 = ceq_r(v157, splat(4294967295u32 as u32));
									v160 = bic_r(v145, v159);
									v161 = ((-1i64 as i32) as i64);
									v164 = bsl_w(v145, bsl_w(v160, cat_w(v157, R([vdupq_n_u32(0); 2])), splat64(v161 as u64)), v136);
									v165 = orr_r(v135, v145);
									(v168, v169) = (v165, v164);
									break 'b23;
								} else {
									(v168, v169) = (v135, v136);
									break 'b23;
								}
							}
							v170 = bic_r(v137, v168);
							v171 = any(&v170);
							if v171 {
								'b28: {
									v174 = and_r(v140, v60);
									v175 = and_r(v170, v174);
									v176 = any(&v175);
									if v176 {
										v180 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
										v181 = a1.wrapping_add(8u64);
										v182 = (((v181 as u64)) as *const u64).read_unaligned();
										v183 = a1.wrapping_add(32u64);
										v184 = (((v181 as u64)) as *const u64).read_unaligned();
										v185 = i8b76d6bda485f325(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v175, v182, v183, v184, a4);
										v187 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v185));
										v190 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v175, v187), 1);
										v196 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v190, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v199 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v175, v196), 1);
										v201 = bsl_w(v175, cat_w(v199, R([vdupq_n_u32(0); 2])), v169);
										v202 = orr_r(v168, v175);
										(v205, v206) = (v202, v201);
										break 'b28;
									} else {
										(v205, v206) = (v168, v169);
										break 'b28;
									}
								}
								v207 = bic_r(v170, v205);
								v208 = any(&v207);
								if v208 {
									'b35: {
										v211 = and_r(v141, v96);
										v212 = and_r(v207, v211);
										v213 = any(&v212);
										if v213 {
											'b36: {
												v216 = a1.wrapping_add(8u64);
												v217 = (((v216 as u64)) as *const u64).read_unaligned();
												v218 = a1.wrapping_add(32u64);
												v219 = (((v216 as u64)) as *const u64).read_unaligned();
												v220 = idbffe2530f711401(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v212, v217, v218, v219, a4);
												v222 = ceq_r(v220, splat(4294967295u32 as u32));
												v223 = bic_r(v212, v222);
												v224 = bsl_r(v223, v220, splat(4294967295u32 as u32));
												v226 = ceq_r(v224, splat(4294967295u32 as u32));
												v227 = bic_r(v212, v226);
												v228 = ((-1i64 as i32) as i64);
												v229 = any(&v227);
												if v229 {
													v237 = i6a69d70dbe11db12(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v227, a1, v224, a4);
													v238 = bsl_w(v227, v237, splat64(v228 as u64));
													v241 = v238;
													break 'b36;
												} else {
													v241 = splat64(v228 as u64);
													break 'b36;
												}
											}
											v242 = bsl_w(v212, v241, v206);
											v243 = orr_r(v205, v212);
											(v232, v233) = (v243, v242);
											break 'b35;
										} else {
											(v232, v233) = (v205, v206);
											break 'b35;
										}
									}
									v234 = bic_r(v207, v232);
									v235 = any(&v234);
									if v235 {
										'b41: {
											v247 = and_r(ceq_r(a3, splat(4u32 as u32)), v60);
											v248 = and_r(v234, v247);
											v249 = any(&v248);
											if v249 {
												v252 = (((v41 as u64)) as *const u64).read_unaligned();
												v254 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v257 = ld_u32((0u64.wrapping_add((v252 as u64))) as *const u8, ix_on(v248, v254), 1);
												v259 = bsl_w(v248, cat_w(v257, R([vdupq_n_u32(0); 2])), v233);
												v260 = orr_r(v232, v248);
												(v263, v264) = (v260, v259);
												break 'b41;
											} else {
												(v263, v264) = (v232, v233);
												break 'b41;
											}
										}
										v265 = bic_r(v234, v263);
										v266 = any(&v265);
										if v266 {
											'b48: {
												v270 = and_r(ceq_r(a3, splat(5u32 as u32)), v60);
												v271 = and_r(v265, v270);
												v272 = any(&v271);
												if v272 {
													v275 = fla((cx.fp as u64).wrapping_add(1536), 8);
													{ let i = words2(iota(0)); stj_u64(v271, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v277 = i4eab099b0638e843(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v271, splat64(a1 as u64), a4, v275);
													v278 = v277;
													v279 = and_r(v271, v278);
													v280 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
													v281 = bsl_w(v279, v280, v264);
													v282 = orr_r(v263, v279);
													v283 = bic_r(v271, v282);
													v284 = any(&v283);
													if v284 {
														v293 = (((v41 as u64)) as *const u64).read_unaligned();
														v295 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v300 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v293 as u64))) as *const u8, ix_on(v283, v295), 1);
														v302 = bsl_w(v283, cat_w(v300, R([vdupq_n_u32(0); 2])), v281);
														v303 = orr_r(v282, v283);
														(v287, v288) = (v303, v302);
														break 'b48;
													} else {
														(v287, v288) = (v282, v281);
														break 'b48;
													}
												} else {
													(v287, v288) = (v263, v264);
													break 'b48;
												}
											}
											v289 = bic_r(v265, v287);
											v291 = bsl_w(v289, cat_w(a4, R([vdupq_n_u32(0); 2])), v288);
											v57 = v291;
											break 'b5;
										} else {
											v57 = v264;
											break 'b5;
										}
									} else {
										v57 = v233;
										break 'b5;
									}
								} else {
									v57 = v206;
									break 'b5;
								}
							} else {
								v57 = v169;
								break 'b5;
							}
						} else {
							v57 = v136;
							break 'b5;
						}
					} else {
						v57 = v114;
						break 'b5;
					}
				} else {
					v57 = v91;
					break 'b5;
				}
			} else {
				v57 = v51;
				break 'b5;
			}
		} else {
			v57 = a2;
			break 'b5;
		}
	}
	return v57;
}

/// `layer_get`, called.
pub(super) unsafe fn i9ba623327101c7bb(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i31bb9a796b0b0a89(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i4deaafff6fa74b1a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i65098c2bc2c09166(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `wave_head_header_inner`, called.
pub(super) unsafe fn i9bc0b74095d34c83(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v145: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v163: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v192: u32;
	let mut v196: u32;
	let mut v178: u32;
	let mut v204: u32;
	let mut v199: u32;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v217: u32;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v227: u64;
	let mut v240: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v246: u32;
	let mut v250: u32;
	let mut v232: u32;
	let mut v258: u32;
	let mut v253: u32;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v271: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v281: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u32;
	let mut v300: u32;
	let mut v304: u32;
	let mut v286: u32;
	let mut v312: u32;
	let mut v307: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v325: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v335: u64;
	let mut v348: u64;
	let mut v349: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v354: u32;
	let mut v358: u32;
	let mut v340: u32;
	let mut v366: u32;
	let mut v361: u32;
	let mut v368: u32;
	let mut v369: u64;
	let mut v370: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u32;
	let mut v384: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v389: u64;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: u32;
	let mut v412: u32;
	let mut v394: u32;
	let mut v420: u32;
	let mut v415: u32;
	let mut v422: u32;
	let mut v423: u64;
	let mut v424: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v433: u32;
	let mut v436: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v439: u64;
	let mut v440: u32;
	let mut v441: u64;
	let mut v443: u64;
	let mut v456: u64;
	let mut v457: u32;
	let mut v458: u64;
	let mut v460: u32;
	let mut v462: u32;
	let mut v466: u32;
	let mut v448: u32;
	let mut v474: u32;
	let mut v469: u32;
	let mut v476: u32;
	let mut v477: u64;
	let mut v478: u32;
	let mut v481: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v487: u32;
	let mut v490: u64;
	let mut v491: u32;
	let mut v492: u64;
	let mut v493: u64;
	let mut v494: u32;
	let mut v495: u64;
	let mut v497: u64;
	let mut v510: u64;
	let mut v511: u32;
	let mut v512: u64;
	let mut v514: u32;
	let mut v516: u32;
	let mut v520: u32;
	let mut v502: u32;
	let mut v523: u32;
	let mut v525: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v530: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v536: u32;
	let mut v539: u64;
	let mut v540: u32;
	let mut v541: u64;
	let mut v542: u64;
	let mut v543: u32;
	let mut v544: u64;
	let mut v546: u64;
	let mut v551: u32;
	v13 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v13, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v13, v111);
		v113 = bic_r(v13, v112);
		v114 = any(&v113);
		if v114 {
			'b15: {
				v125 = v83.wrapping_add(16u64);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v126.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v132 = v80.wrapping_add(52u64);
						v133 = (((v132 as u64)) as *const u32).read_unaligned();
						v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v133);
						v136 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v138 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v142 = v136.wrapping_add(128u32.wrapping_mul(v138.wrapping_mul(8u32).wrapping_add(0u32)));
						if v114 {
							v150 = 0u32;
							'l16: loop {
								v152 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v153 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v152);
								v154 = 4u32.wrapping_mul(v150);
								v157 = v153.wrapping_add(((344u32.wrapping_add(v154) as u64)));
								v158 = (((v132 as u64)) as *const u32).read_unaligned();
								v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v158);
								v163 = (((v159.wrapping_add(((v142.wrapping_add(v154) as u64))) as u64)) as *const u32).read_unaligned();
								(((v157 as u64)) as *mut u32).write_unaligned(v163);
								if v114 {
									v178 = v150.wrapping_add(1u32);
									if v114 {
										if ((v178 < 32u32)) {
											v150 = v178;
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
					v166 = v80.wrapping_add(20u64);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v167);
					v169 = (((v66 as u64)) as *const u64).read_unaligned();
					v170 = (((v166 as u64)) as *const u32).read_unaligned();
					v171 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v169, v170);
					v173 = (((v171.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v168, v173);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v145 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v145.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v186 = v80.wrapping_add(52u64);
						v187 = (((v186 as u64)) as *const u32).read_unaligned();
						v188 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v187);
						v190 = (((v188.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v192 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v196 = v190.wrapping_add(128u32.wrapping_mul(v192.wrapping_mul(8u32).wrapping_add(1u32)));
						if v114 {
							v204 = 0u32;
							'l27: loop {
								v206 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v206);
								v208 = 4u32.wrapping_mul(v204);
								v211 = v207.wrapping_add(((344u32.wrapping_add(v208) as u64)));
								v212 = (((v186 as u64)) as *const u32).read_unaligned();
								v213 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v212);
								v217 = (((v213.wrapping_add(((v196.wrapping_add(v208) as u64))) as u64)) as *const u32).read_unaligned();
								(((v211 as u64)) as *mut u32).write_unaligned(v217);
								if v114 {
									v232 = v204.wrapping_add(1u32);
									if v114 {
										if ((v232 < 32u32)) {
											v204 = v232;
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
					v220 = v80.wrapping_add(24u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v221);
					v223 = (((v66 as u64)) as *const u64).read_unaligned();
					v224 = (((v220 as u64)) as *const u32).read_unaligned();
					v225 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v223, v224);
					v227 = (((v225.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v222, v227);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v199 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v240 = v80.wrapping_add(52u64);
						v241 = (((v240 as u64)) as *const u32).read_unaligned();
						v242 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v241);
						v244 = (((v242.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v246 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v250 = v244.wrapping_add(128u32.wrapping_mul(v246.wrapping_mul(8u32).wrapping_add(2u32)));
						if v114 {
							v258 = 0u32;
							'l40: loop {
								v260 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v261 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v260);
								v262 = 4u32.wrapping_mul(v258);
								v265 = v261.wrapping_add(((344u32.wrapping_add(v262) as u64)));
								v266 = (((v240 as u64)) as *const u32).read_unaligned();
								v267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v266);
								v271 = (((v267.wrapping_add(((v250.wrapping_add(v262) as u64))) as u64)) as *const u32).read_unaligned();
								(((v265 as u64)) as *mut u32).write_unaligned(v271);
								if v114 {
									v286 = v258.wrapping_add(1u32);
									if v114 {
										if ((v286 < 32u32)) {
											v258 = v286;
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
					v274 = v80.wrapping_add(28u64);
					v275 = (((v274 as u64)) as *const u32).read_unaligned();
					v276 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v275);
					v277 = (((v66 as u64)) as *const u64).read_unaligned();
					v278 = (((v274 as u64)) as *const u32).read_unaligned();
					v279 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v277, v278);
					v281 = (((v279.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v276, v281);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v253 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v253.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v294 = v80.wrapping_add(52u64);
						v295 = (((v294 as u64)) as *const u32).read_unaligned();
						v296 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v295);
						v298 = (((v296.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v300 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v304 = v298.wrapping_add(128u32.wrapping_mul(v300.wrapping_mul(8u32).wrapping_add(3u32)));
						if v114 {
							v312 = 0u32;
							'l53: loop {
								v314 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v315 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v314);
								v316 = 4u32.wrapping_mul(v312);
								v319 = v315.wrapping_add(((344u32.wrapping_add(v316) as u64)));
								v320 = (((v294 as u64)) as *const u32).read_unaligned();
								v321 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v320);
								v325 = (((v321.wrapping_add(((v304.wrapping_add(v316) as u64))) as u64)) as *const u32).read_unaligned();
								(((v319 as u64)) as *mut u32).write_unaligned(v325);
								if v114 {
									v340 = v312.wrapping_add(1u32);
									if v114 {
										if ((v340 < 32u32)) {
											v312 = v340;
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
					v328 = v80.wrapping_add(32u64);
					v329 = (((v328 as u64)) as *const u32).read_unaligned();
					v330 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v329);
					v331 = (((v66 as u64)) as *const u64).read_unaligned();
					v332 = (((v328 as u64)) as *const u32).read_unaligned();
					v333 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v331, v332);
					v335 = (((v333.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v330, v335);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v307 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v307.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v348 = v80.wrapping_add(52u64);
						v349 = (((v348 as u64)) as *const u32).read_unaligned();
						v350 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v349);
						v352 = (((v350.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v354 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v358 = v352.wrapping_add(128u32.wrapping_mul(v354.wrapping_mul(8u32).wrapping_add(4u32)));
						if v114 {
							v366 = 0u32;
							'l66: loop {
								v368 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v369 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v368);
								v370 = 4u32.wrapping_mul(v366);
								v373 = v369.wrapping_add(((344u32.wrapping_add(v370) as u64)));
								v374 = (((v348 as u64)) as *const u32).read_unaligned();
								v375 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v374);
								v379 = (((v375.wrapping_add(((v358.wrapping_add(v370) as u64))) as u64)) as *const u32).read_unaligned();
								(((v373 as u64)) as *mut u32).write_unaligned(v379);
								if v114 {
									v394 = v366.wrapping_add(1u32);
									if v114 {
										if ((v394 < 32u32)) {
											v366 = v394;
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
					v382 = v80.wrapping_add(36u64);
					v383 = (((v382 as u64)) as *const u32).read_unaligned();
					v384 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v383);
					v385 = (((v66 as u64)) as *const u64).read_unaligned();
					v386 = (((v382 as u64)) as *const u32).read_unaligned();
					v387 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v385, v386);
					v389 = (((v387.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v384, v389);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v361 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v361.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v402 = v80.wrapping_add(52u64);
						v403 = (((v402 as u64)) as *const u32).read_unaligned();
						v404 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v403);
						v406 = (((v404.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v408 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v412 = v406.wrapping_add(128u32.wrapping_mul(v408.wrapping_mul(8u32).wrapping_add(5u32)));
						if v114 {
							v420 = 0u32;
							'l79: loop {
								v422 = (((v80.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v423 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v422);
								v424 = 4u32.wrapping_mul(v420);
								v427 = v423.wrapping_add(((344u32.wrapping_add(v424) as u64)));
								v428 = (((v402 as u64)) as *const u32).read_unaligned();
								v429 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v428);
								v433 = (((v429.wrapping_add(((v412.wrapping_add(v424) as u64))) as u64)) as *const u32).read_unaligned();
								(((v427 as u64)) as *mut u32).write_unaligned(v433);
								if v114 {
									v448 = v420.wrapping_add(1u32);
									if v114 {
										if ((v448 < 32u32)) {
											v420 = v448;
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
					v436 = v80.wrapping_add(40u64);
					v437 = (((v436 as u64)) as *const u32).read_unaligned();
					v438 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v437);
					v439 = (((v66 as u64)) as *const u64).read_unaligned();
					v440 = (((v436 as u64)) as *const u32).read_unaligned();
					v441 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v439, v440);
					v443 = (((v441.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v438, v443);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v415 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v415.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v456 = v80.wrapping_add(52u64);
						v457 = (((v456 as u64)) as *const u32).read_unaligned();
						v458 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v457);
						v460 = (((v458.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v462 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v466 = v460.wrapping_add(128u32.wrapping_mul(v462.wrapping_mul(8u32).wrapping_add(6u32)));
						if v114 {
							v474 = 0u32;
							'l92: loop {
								v476 = (((v80.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v477 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v476);
								v478 = 4u32.wrapping_mul(v474);
								v481 = v477.wrapping_add(((344u32.wrapping_add(v478) as u64)));
								v482 = (((v456 as u64)) as *const u32).read_unaligned();
								v483 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v482);
								v487 = (((v483.wrapping_add(((v466.wrapping_add(v478) as u64))) as u64)) as *const u32).read_unaligned();
								(((v481 as u64)) as *mut u32).write_unaligned(v487);
								if v114 {
									v502 = v474.wrapping_add(1u32);
									if v114 {
										if ((v502 < 32u32)) {
											v474 = v502;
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
					v490 = v80.wrapping_add(44u64);
					v491 = (((v490 as u64)) as *const u32).read_unaligned();
					v492 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v491);
					v493 = (((v66 as u64)) as *const u64).read_unaligned();
					v494 = (((v490 as u64)) as *const u32).read_unaligned();
					v495 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v493, v494);
					v497 = (((v495.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v492, v497);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v469 = (((v125 as u64)) as *const u32).read_unaligned();
			if ((((v469.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v510 = v80.wrapping_add(52u64);
					v511 = (((v510 as u64)) as *const u32).read_unaligned();
					v512 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v511);
					v514 = (((v512.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v516 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v520 = v514.wrapping_add(128u32.wrapping_mul(v516.wrapping_mul(8u32).wrapping_add(7u32)));
					if v114 {
						v523 = 0u32;
						'l104: loop {
							v525 = (((v80.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v526 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v525);
							v527 = 4u32.wrapping_mul(v523);
							v530 = v526.wrapping_add(((344u32.wrapping_add(v527) as u64)));
							v531 = (((v510 as u64)) as *const u32).read_unaligned();
							v532 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v531);
							v536 = (((v532.wrapping_add(((v520.wrapping_add(v527) as u64))) as u64)) as *const u32).read_unaligned();
							(((v530 as u64)) as *mut u32).write_unaligned(v536);
							if v114 {
								v551 = v523.wrapping_add(1u32);
								if v114 {
									if ((v551 < 32u32)) {
										v523 = v551;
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
				v539 = v80.wrapping_add(48u64);
				v540 = (((v539 as u64)) as *const u32).read_unaligned();
				v541 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v540);
				v542 = (((v66 as u64)) as *const u64).read_unaligned();
				v543 = (((v539 as u64)) as *const u32).read_unaligned();
				v544 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v542, v543);
				v546 = (((v544.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v541, v546);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `packed_get`, called.
pub(super) unsafe fn i9bcfd36f5d3d6291(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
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
			v20 = i764572866529c852(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, v12, a1);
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
			v29 = i747b321af022542f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, v28, a1);
			v31 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v25, add64(v12, splat64(8u64 as u64)), a1);
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, add64(v12, splat64(72u64 as u64)), a1);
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

/// `sk_group_remove`, called.
pub(super) unsafe fn i9c2d1a23975008c3(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<2>, a7: u32, a8: u64) {
	let mut v8: R<2>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: u32;
	let mut v41: u32;
	let mut v48: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u64;
	let mut v65: u32;
	let mut v68: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: u64;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v99: R<4>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v110: R<4>;
	let mut v111: u64;
	let mut v113: R<4>;
	let mut v116: R<2>;
	let mut v119: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v181: bool;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v165: R<2>;
	let mut v189: u64;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v205: R<2>;
	v8 = k;
	v31 = (l64(a1)[first(&v8) & 7] as u64);
	v33 = eq64(a1, splat64(v31 as u64));
	v34 = bic_r(v8, v33);
	v35 = any(&v34);
	if v35 {
		v37 = a4.wrapping_add(40u32);
		v41 = (((a3.wrapping_add(((v37.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v41 == 0u32)) {
			return ;
		} else {
			v48 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v48 != 3u64)) {
				'b11: {
					v52 = ceq_r(a6, splat(0u32 as u32));
					v53 = and_r(v8, v52);
					v54 = any(&v53);
					if v54 {
						i377a2de1aa43aa2f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v53, a0, a1, a2, a3, a4, a5, 0u32, v41);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				return ;
			} else {
				'b12: {
					v56 = (((a0 as u64)) as *const u64).read_unaligned();
					if ((v56 < ((v41 as u64)))) {
						v65 = (v56 as u32);
						v68 = v65;
						break 'b12;
					} else {
						v68 = v41;
						break 'b12;
					}
				}
				(v70, v71) = (v8, a6);
				'l13: loop {
					'b18: {
						v72 = any(&v70);
						if v72 {
							v81 = clt_r(v71, splat(v68 as u32));
							v82 = and_r(v70, v81);
							v83 = any(&v82);
							if v83 {
								'b23: {
									v86 = i4c6977d6e4436d05(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v82, a3, v37, v71, 1u32);
									v88 = lo::<2, 4>(v86);
									v89 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, a1, splat(a2 as u32), v88);
									v90 = fla((cx.fp as u64).wrapping_add(16128), 80);
									v91 = (l64(a1)[first(&v82) & 7] as u64);
									v93 = eq64(a1, splat64(v91 as u64));
									v94 = bic_r(v82, v93);
									v95 = any(&v94);
									if v95 {
										i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, a1, v89);
										v99 = fla((cx.fp as u64).wrapping_add(28160), 80);
										cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v82, 80);
										break 'b23;
									} else {
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, v91, v89);
										v103 = fla((cx.fp as u64).wrapping_add(28160), 80);
										cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v82, 80);
										break 'b23;
									}
								}
								v106 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, v90, v88, splat(a5 as u32));
								v110 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v82, 0u64, 0u32, v106);
								v111 = a0.wrapping_add(336u64);
								v113 = v110;
								v116 = lo::<2, 4>(and_r(shr64(v113, (8u64 as u32) % 64), splat64(255u64 as u64)));
								v119 = add64(splat64(v111 as u64), mul64(cat_w(v116, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								v122 = eq64(and_r(v113, splat64(1u64 as u64)), splat64(0u64 as u64));
								v123 = bic_r(v82, v122);
								{ let a = at(0u64.wrapping_add((v111 as u64)), v116, 4); let xs = words2(sub_r(R([vdupq_n_u32(0); 2]), bsl_r(v123, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)))); let ys = [0; 8]; let b = bits(&v82); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v128 = a0.wrapping_add(51536u64);
								v130 = lo::<2, 4>(shr64(v113, (56u64 as u32) % 64));
								v132 = orr_r(shl64(v113, (8u64 as u32) % 64), splat64(128u64 as u64));
								(v134, v135, v136) = (v82, v132, splat(0u32 as u32));
								'l25: loop {
									'b34: {
										v137 = any(&v134);
										if v137 {
											v154 = eq64(and_r(v135, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
											v155 = and_r(v134, v154);
											v156 = any(&v155);
											if v156 {
												v160 = bsl_w(v155, shl64(v135, (1u64 as u32) % 64), v135);
												v162 = bsl_r(v155, add_r(v136, splat(1u32 as u32)), v136);
												(v134, v135, v136) = (v155, v160, v162);
												continue 'l25;
											} else {
												break 'b34;
											}
										} else {
											break 'b34;
										}
									}
									v139 = add_r(v136, splat(1u32 as u32));
									v140 = mul_r(v130, splat(32u32 as u32));
									v142 = clt_r(v139, splat(32u32 as u32));
									v143 = bic_r(v82, v142);
									idc24685cdcc858ee(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v82, add64(splat64(v128 as u64), mul64(cat_w(sub_r(add_r(v140, bsl_r(v143, splat(32u32 as u32), v139)), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))));
									if v83 {
										v165 = add_r(v71, splat(a7 as u32));
										(v70, v71) = (v82, v165);
										continue 'l13;
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					'b24: {
						v76 = ceq_r(a6, splat(0u32 as u32));
						v77 = and_r(v8, v76);
						v78 = any(&v77);
						if v78 {
							(((a0 as u64)) as *mut u64).write_unaligned(v56.wrapping_sub(((v68 as u64))));
							break 'b24;
						} else {
							break 'b24;
						}
					}
					'b31: {
						if ((v68 != 0u32)) {
							(v179, v180) = (v8, a6);
							'l30: loop {
								v181 = any(&v179);
								if v181 {
									v184 = clt_r(v180, splat(256u32 as u32));
									v185 = and_r(v179, v184);
									v186 = any(&v185);
									if v186 {
										'b43: {
											v189 = a0.wrapping_add(80u64);
											v191 = add64(splat64(v189 as u64), cat_w(v180, R([vdupq_n_u32(0); 2])));
											v192 = ld_u8((0u64.wrapping_add((v189 as u64))) as *const u8, ix_on(v185, v180), 1);
											v195 = cle_r(v192, splat(32u32 as u32));
											v196 = and_r(v185, v195);
											v197 = any(&v196);
											if v197 {
												v200 = i4da410534612b8c7(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v196, a0, v180);
												{ let i = words2(v180); stj_u8(v196, v200, |j| ((0u64.wrapping_add((v189 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b43;
											} else {
												break 'b43;
											}
										}
										if v186 {
											v205 = add_r(v180, splat(a7 as u32));
											(v179, v180) = (v185, v205);
											continue 'l30;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
						} else {
							break 'b31;
						}
					}
					return ;
				}
			}
		}
	} else {
		i3b0ab965c02f01e2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, v31, a2, a3, a4, a5, a6, a7, a8);
		return ;
	}
}

/// `merge_open`'s chunk of every lane.
pub(super) unsafe fn i9c53ca0a471f0105(cx: Cx) {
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
	i512dbb160eb2f01c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `k0_nodes`, called.
pub(super) unsafe fn i9cb1736a1eabcfef(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `scan_gather`, called.
pub(super) unsafe fn i9cc15ecc6b90dfb2(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>, a4: u32, a5: u64, a6: R<2>, a7: u32, a8: u64) -> u64 {
	let mut v2: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: u32;
	let mut v106: u32;
	let mut v103: u32;
	let mut v114: u32;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v131: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v138: bool;
	let mut v141: bool;
	'b3: {
		v2 = k;
		v17 = ceq_r(a6, splat(0u32 as u32));
		v18 = and_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v26 = a8.wrapping_add(0u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		if v19 {
			(((v26 as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v18)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v26 as u64)) as *const u32).read_unaligned();
		v36 = (0u32 < a7);
		if v36 {
			v54 = (v27 < v34);
			v57 = v54;
			break 'b9;
		} else {
			v57 = v36;
			break 'b9;
		}
	}
	'b13: {
		if v57 {
			(v38, v39) = (v27, 0u32);
			'l12: loop {
				'b16: {
					v40 = add_r(splat(v38 as u32), a6);
					v41 = clt_r(v40, a3);
					v42 = v41;
					v43 = and_r(v2, v42);
					v44 = any(&v43);
					if v44 {
						v61 = i0d7c037d2865e04b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v43, a0, a1, a2, v40);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = fla((cx.fp as u64).wrapping_add(3584), 8);
					v67 = v65;
					v68 = bic_r(v2, v67);
					v69 = bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32));
					v70 = fla((cx.fp as u64).wrapping_add(3840), 8);
					ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v69, a6, a7, a8);
					v72 = fla((cx.fp as u64).wrapping_add(8192), 8);
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(8192), &v2, 8);
					cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(3840), &v2, 8);
					v75 = and_r(v2, v67);
					v76 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v80 = and_r(v65, clt_r(add_r(splat(v39 as u32), v76), splat(a7 as u32)));
					v81 = and_r(v2, v80);
					v82 = any(&v81);
					if v82 {
						v84 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v85 = add_r(splat(v39 as u32), v84);
						{ let i = words2(v85); stj_u32(v81, v40, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v92 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v96 = and_r(v65, cge_r(add_r(splat(v39 as u32), v92), splat(a7 as u32)));
					v97 = bic_r(v2, v96);
					v99 = ibeda5b61ecb3a14a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, bsl_r(v97, splat(4294967295u32 as u32), v40), a6, a7, a8);
					if ((v99 != 4294967295u32)) {
						v106 = v99;
						break 'b22;
					} else {
						v103 = v38.wrapping_add(a7);
						if ((v103 < v34)) {
							v106 = v103;
							break 'b22;
						} else {
							v106 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v106);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v114 = (((v26 as u64)) as *const u32).read_unaligned();
					v116 = fla((cx.fp as u64).wrapping_add(3588), 8);
					v117 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v120 = clt_r(add_r(splat(v39 as u32), v117), splat(a7 as u32));
					v121 = and_r(v2, v120);
					v122 = bic_r(v2, v120);
					v123 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v125 = bsl_r(v122, splat(a7 as u32), add_r(splat(v39 as u32), v123));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words2(v125)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v131 = (((v26 as u64)) as *const u32).read_unaligned();
				v133 = any(&v2);
				if v133 {
					'b35: {
						v135 = (v131 < a7);
						if v135 {
							v138 = (v114 < v34);
							v141 = v138;
							break 'b35;
						} else {
							v141 = v135;
							break 'b35;
						}
					}
					if v141 {
						(v38, v39) = (v114, v131);
						continue 'l12;
					} else {
						(v46, v47) = (v114, v131);
						break 'b13;
					}
				} else {
					(v46, v47) = (v114, v131);
					break 'b13;
				}
			}
		} else {
			(v46, v47) = (v27, 0u32);
			break 'b13;
		}
	}
	v50 = ((v46 as u64)).wrapping_shl(32u64 as u32);
	return ((v50 | ((v47 as u64))));
}

/// `k0_relation`, called.
pub(super) unsafe fn i9cc85ab0ea3c2f26(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v13 = i886030ea946aa49f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = and_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			(((a3 as u64)) as *mut u32).write_unaligned((words2(a1)[last(&v16)] as u32));
			(v22, v23) = (v16, 3u32);
			break 'b3;
		} else {
			(v22, v23) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v24 = bic_r(v0, v22);
		v25 = any(&v24);
		if v25 {
			v28 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
			v30 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v13));
			v33 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v24, v30), 1);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(cat_w(v33, R([vdupq_n_u32(0); 2])))[last(&v24)] as i64));
			v36 = bsl_r(v24, splat(4294967295u32 as u32), splat(v23 as u32));
			v39 = v36;
			break 'b6;
		} else {
			v39 = splat(v23 as u32);
			break 'b6;
		}
	}
	return v39;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn i9cd85b8358879aa5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `rr_lang_name`, called.
pub(super) unsafe fn i9cf0d7b4b7a4e42e(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla((cx.fp as u64).wrapping_add(1536), 24);
	zrob((cx.fp as u64).wrapping_add(1536), &v3, 24);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(1544), 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((cx.fp as u64).wrapping_add(1544)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(1548), 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((cx.fp as u64).wrapping_add(1548)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(1552), 24);
	{ let i = words2(iota(0)); stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1552)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `consolidate_enckeys_items_n`, called.
pub(super) unsafe fn i9d34ebb20d423044(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v57: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u32;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		ideedcaf93ef28f91(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(25088);
		v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (cx.fp as u64).wrapping_add(28416);
		i1641cc200686057e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v32, v10, v37);
		v40 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		core::ptr::copy((v38 as u64) as *const u8, (v29 as u64) as *mut u8, 104);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v44 = (((v33 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v50 = (cx.fp as u64).wrapping_add(25164);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = 2u32.wrapping_mul(v51);
			v53 = (cx.fp as u64).wrapping_add(25180);
			v54 = (((v53 as u64)) as *const u32).read_unaligned();
			v55 = v52.wrapping_mul(v54);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `merge_enc`'s chunk of every lane.
pub(super) unsafe fn i9d94926cd9a71fa6(cx: Cx) {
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
	i1772d5665104488a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

