//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i39c99f396e84760f(cx: Cx) {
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
	i41c82bd7bd2f0a70(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i39e415bfa715c526(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<4>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	'b3: {
		v3 = k;
		v18 = lo::<2, 4>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `text_ok`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3a19e397a5cfcdb2(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v8 = 0u32;
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(768), 4);
	v12 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v12, |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((cx.fp as u64).wrapping_add(1024), 4);
				v25 = i499b887ce277fa2f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, v10, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `wv_xfits`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3af071713592adcd(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v28: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	(v20, v21, v22, v23) = (v2, 0u32, splat(if v18 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v31 = add64(a0, splat64(176u64 as u64));
				v32 = lda_u64(v31, v20);
				v36 = lda_u32(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v20);
				v38 = clt_r(splat(v21 as u32), v36);
				v39 = and_r(v20, v38);
				v40 = any(&v39);
				if v40 {
					'b9: {
						v46 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v21))) as u32));
						v47 = lda_u64(v31, v39);
						v50 = lda_u32(add64(v47, cat_w(v46, R([vdupq_n_u32(0); 2]))), v39);
						v52 = ceq_r(v50, splat(3u32 as u32));
						v53 = and_r(v39, v52);
						v54 = bic_r(v39, v52);
						v55 = any(&v53);
						if v55 {
							v58 = add64(a0, splat64(184u64 as u64));
							v59 = lda_u64(v58, v53);
							v60 = ic102318c15972ad7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a0, v59, a2, a3, a4, splat(v21 as u32));
							v61 = lda_u64(v58, v53);
							v62 = lda_u64(v31, v53);
							v66 = lda_u32(add64(v62, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
							v69 = ic102318c15972ad7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v53, a0, v61, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v71 = ne64(v60, v69);
							v72 = and_r(v53, v71);
							v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v22);
							v74 = orr_r(v23, v72);
							(v77, v78) = (v73, v74);
							break 'b9;
						} else {
							(v77, v78) = (v22, v23);
							break 'b9;
						}
					}
					'b14: {
						v79 = any(&v54);
						if v79 {
							'b15: {
								v81 = iccb33b4141887e3d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, a1, v21);
								v82 = v81;
								v83 = and_r(v54, v82);
								v84 = any(&v83);
								if v84 {
									v93 = lda_u64(add64(a0, splat64(184u64 as u64)), v83);
									v94 = ic102318c15972ad7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v83, a0, v93, a2, a3, a4, splat(v21 as u32));
									v95 = i9878444f07e37fa1(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v83, a0, a1, v21);
									v97 = bsl_r(v83, ne64(v94, v95), v81);
									v100 = v97;
									break 'b15;
								} else {
									v100 = v81;
									break 'b15;
								}
							}
							v101 = v100;
							v102 = and_r(v54, v101);
							v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v77);
							v104 = orr_r(v78, v102);
							(v87, v88) = (v104, v103);
							break 'b14;
						} else {
							(v87, v88) = (v78, v77);
							break 'b14;
						}
					}
					v89 = bic_r(v39, v87);
					v90 = any(&v89);
					if v90 {
						v106 = v21.wrapping_add(1u32);
						(v20, v21, v22, v23) = (v89, v106, v88, v87);
						continue 'l1;
					} else {
						(v26, v27) = (v87, v88);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v2, v26);
		return bsl_r(v28, splat(if true { u32::MAX } else { 0 }), v27);
	}
}

/// `state_serves`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3b3d87a6004812f1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v12: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v12 = false;
		if ((a3 == 0u32)) {
			v17 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			(v19, v20, v21, v22, v23) = (v2, splat(a1 as u32), splat(v11 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v24 = any(&v19);
					if v24 {
						v30 = cne_r(v20, splat(4294967295u32 as u32));
						v31 = and_r(v19, v30);
						v32 = any(&v31);
						if v32 {
							v35 = fla((cx.fp as u64).wrapping_add(6656), 80);
							v36 = fla((cx.fp as u64).wrapping_add(9216), 80);
							i4a076a391f9fa6f9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v31, a0, v20);
							v38 = fla((cx.fp as u64).wrapping_add(20992), 80);
							cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v31, 80);
							cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v31, 80);
							v42 = ld_u32(((cx.fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v43 = bsl_r(v31, v42, v21);
							v44 = ie44ad5eb2e8af989(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v31, v35, splat64(a2 as u64), splat(a3 as u32));
							v46 = ceq_r(v44, R([vdupq_n_u32(0); 2]));
							v47 = and_r(v31, v46);
							v48 = bsl_r(v47, splat(if false { u32::MAX } else { 0 }), v22);
							v49 = orr_r(v23, v47);
							v50 = bic_r(v31, v49);
							v51 = bsl_r(v50, v43, v20);
							(v19, v20, v21, v22, v23) = (v50, v51, v43, v48, v49);
							continue 'l4;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v26 = bic_r(v2, v23);
				v27 = bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v22);
				v17 = v27;
				break 'b3;
			}
		}
	}
	return v17;
}

/// `state_first`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3bb9bfd15b86a7c7(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = fla((cx.fp as u64).wrapping_add(6400), 368);
				v13 = fla((cx.fp as u64).wrapping_add(37120), 368);
				v14 = fla((cx.fp as u64).wrapping_add(48896), 368);
				if v10 {
					i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v0, a0, splat(a1 as u32));
					v21 = fla((cx.fp as u64).wrapping_add(90624), 368);
					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(90624), &v0, 368);
					break 'b6;
				} else {
					i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v0, v6, splat(a1 as u32));
					v25 = fla((cx.fp as u64).wrapping_add(90624), 368);
					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(90624), &v0, 368);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(48896), &v0, 368);
			v29 = fla((cx.fp as u64).wrapping_add(37424), 368);
			{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(37424)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v31 = fla((cx.fp as u64).wrapping_add(37400), 368);
			{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(37400)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v34 = fla((cx.fp as u64).wrapping_add(37384), 368);
			{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(37384)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v36 = fla((cx.fp as u64).wrapping_add(60928), 368);
			cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(37120), &v0, 368);
			v38 = fla((cx.fp as u64).wrapping_add(18176), 368);
			cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(60928), &v0, 368);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
			v41 = ia17054bbfa63e32c(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v12);
			v18 = v41;
			break 'b5;
		} else {
			v16 = i96f24625f61b23c9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `seq_b`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3bbb605e3a3a805a(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	v0 = k;
	v26 = ceq_r(a2, splat(0u32 as u32));
	v27 = bic_r(v0, v26);
	v28 = bsl_r(v27, splat(4u32 as u32), splat(3u32 as u32));
	v29 = lda_u64(a0, v0);
	v31 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v32 = add_r(v31, a1);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v36 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v46 = lda_u32(add64(v29, cat_w(add_r(add_r(v34, mul_r(add_r(mul_r(add_r(mul_r(v32, v36), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	v47 = add_r(v46, a2);
	v49 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v51 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v53 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	v57 = add_r(v49, mul_r(add_r(mul_r(v51, v53), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words2(iota(0)); stj_u32(v0, v28, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, v47, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `wv_claimant`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3bd3e12d533c2694(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32) -> u32 {
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v51: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: bool;
	let mut v59: u32;
	let mut v61: bool;
	let mut v64: bool;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v29 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a8).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v29.wrapping_shr(28u32 as u32) != 6u32)) {
			v51 = 4294967295u32;
			break 'b3;
		} else {
			v34 = i8a0523236757e367(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a1, a4, a6, a8, a9);
			if ((v34 == 4294967295u32)) {
				v51 = 4294967295u32;
				break 'b3;
			} else {
				'b8: {
					v38 = (((v21 as u64)) as *const u32).read_unaligned();
					v45 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v38.wrapping_mul(a8).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v46 = ida31f755c971c697(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a1, v45, a9);
					v47 = i73317229875e3e21(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a1, a4, a6, a8, a9, a10);
					v48 = i1aa1dfb6f8a8ff47(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v46, v47, a9, a10);
					v49 = (v48 != 4294967295u32);
					if v49 {
						v59 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v48).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v61 = (v59 == a8.wrapping_add(1u32));
						v64 = v61;
						break 'b8;
					} else {
						v64 = v49;
						break 'b8;
					}
				}
				if v64 {
					v51 = v48;
					break 'b3;
				} else {
					v51 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v51;
}

/// `k0_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3c9a6568489fc7a0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: R<2>;
	let mut v29: R<4>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	v1 = k;
	v15 = mul_r(splat(8u32 as u32), a3);
	v18 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32))));
	v21 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v18), 1);
	v23 = i7ba9930abef8dc61(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<2, 4>(v21)));
	v26 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32))));
	v29 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v26), 1);
	v32 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32))));
	v35 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v32), 1);
	v37 = i7ba9930abef8dc61(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<2, 4>(v35)));
	v40 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32))));
	v43 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v40), 1);
	v46 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32))));
	v49 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v46), 1);
	v52 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32))));
	v55 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v52), 1);
	v57 = i7ba9930abef8dc61(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<2, 4>(v55)));
	v58 = fla((cx.fp as u64).wrapping_add(19712), 176);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v23, v29), |j| (((cx.fp as u64).wrapping_add(19712)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(19720), 176);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v37, v43), |j| (((cx.fp as u64).wrapping_add(19720)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(19728), 176);
	{ let i = words2(iota(0)); stj_u64(v1, v57, |j| (((cx.fp as u64).wrapping_add(19728)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(19736), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(19736)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(19744), 176);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(19744)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = ld_u64(((cx.fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	ic2440c71df356882(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, v49, add64(v58, splat64(40u64 as u64)));
	v75 = fla((cx.fp as u64).wrapping_add(25600), 176);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((cx.fp as u64).wrapping_add(6400), 176);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

/// `ord_rank`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3cac8badd0259761(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v24: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	v1 = k;
	v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v12 = and_r(a2, splat(((!63u32)) as u32));
	v13 = add_r(v12, splat(64u32 as u32));
	v15 = clt_r(v13, splat(a1 as u32));
	v16 = bic_r(v1, v15);
	v17 = bsl_r(v16, splat(a1 as u32), v13);
	(v19, v20, v21) = (v1, v12, v12);
	'l1: loop {
		'b6: {
			v22 = any(&v19);
			if v22 {
				v27 = clt_r(v20, v17);
				v28 = and_r(v19, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v20, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add_r(splat(v10 as u32), v20);
							v40 = i26a37bf8e5904821(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v38, add_r(splat(v10 as u32), a2));
							v41 = bsl_r(v34, v40, v32);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v32;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = bic_r(v28, v45);
					v49 = bsl_r(v28, add_r(v21, bsl_r(v46, splat(0u32 as u32), splat(1u32 as u32))), v21);
					if v29 {
						v51 = add_r(v20, splat(1u32 as u32));
						(v19, v20, v21) = (v28, v51, v49);
						continue 'l1;
					} else {
						v24 = v49;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3cd897fb1c9e9018(cx: Cx) {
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
	i839f740bb8a06502(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ranged_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3cd8e055e8cd39dd(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v8: R<2>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v53: R<4>;
	let mut v74: R<4>;
	let mut v55: R<2>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<4>;
	let mut v72: R<4>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v64 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3d4c1eeea2cc1cd9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v60: bool;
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
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: u32;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v185: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v203: u32;
	let mut v204: u32;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: R<2>;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v333: u64;
	let mut v336: R<2>;
	let mut v338: R<4>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v344: bool;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v257: u32;
	let mut v259: u32;
	let mut v260: u32;
	let mut v262: R<2>;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v350: u32;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v363: R<2>;
	let mut v273: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v369: u64;
	let mut v372: R<2>;
	let mut v374: R<4>;
	let mut v375: R<4>;
	let mut v378: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v511: u32;
	let mut v515: R<2>;
	let mut v288: u32;
	let mut v289: R<2>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v298: u32;
	let mut v319: u32;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v409: bool;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v423: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v426: R<4>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v424: bool;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v490: R<4>;
	let mut v495: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v508: R<2>;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v509: R<2>;
	let mut v450: R<4>;
	let mut v452: R<4>;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v461: R<2>;
	let mut v462: R<4>;
	let mut v464: R<2>;
	let mut v466: R<4>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v60 = false;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(50688);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v17, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v17, v121);
		v123 = bic_r(v17, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v151);
			v153 = v149.wrapping_add(324u64);
			v154 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v104), splat(3u32 as u32))));
			v161 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v123, v158), 1);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				'b17: {
					v171 = (((v93 as u64)) as *const u32).read_unaligned();
					v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v174 = i0c14940c01a64901(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v146, v149, v104, v171);
					v175 = (((v153 as u64)) as *const u32).read_unaligned();
					v179 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v175 as u32), v104), splat(0u32 as u32))));
					v182 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v167, v179), 1);
					v183 = if22de45d850b7652(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v182, v171);
					v184 = v152.wrapping_add(320u64);
					v185 = (((v184 as u64)) as *const u32).read_unaligned();
					v186 = v185.wrapping_sub(1u32);
					v187 = (cx.fp as u64).wrapping_add(22784);
					v189 = (((v90.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v190 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v189);
					v192 = (((v90.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v193 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v192);
					v195 = (((v90.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v196 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v195);
					v197 = (cx.fp as u64).wrapping_add(24576);
					i25af0ca7ff695dab(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v90, v190, v193, 5u32, v173, 2u32, v196);
					v199 = (cx.fp as u64).wrapping_add(37376);
					core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 56);
					core::ptr::copy((v197 as u64) as *const u8, (v187 as u64) as *mut u8, 56);
					v203 = (((v197.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v204 = (((v153 as u64)) as *const u32).read_unaligned();
					v208 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v204 as u32), v104), splat(2u32 as u32))));
					v211 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v167, v208), 1);
					v212 = v211;
					v213 = id4ecb20dffc7f138(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v146, v149, v104, v171);
					v214 = cne_r(v213, splat(4294967295u32 as u32));
					v215 = ieab9781089b6e6bb(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v146, v149, v104, v171, v173);
					v216 = i5e079f30c64635da(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v137, v140, v143, v146, v187, v149, v104, v183, v215);
					v217 = and_r(v216, splat(v186 as u32));
					if v168 {
						if ((0u32 <= v186)) {
							(v220, v221, v222, v223, v224) = (v167, v217, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
							'l18: loop {
								'b25: {
									v225 = v152.wrapping_add(384u64);
									v226 = mul_r(splat(16u32 as u32), v221);
									v228 = add64(splat64(v225 as u64), cat_w(v226, R([vdupq_n_u32(0); 2])));
									v229 = { let a = at(0u64.wrapping_add((v225 as u64)), v226, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v220); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v231 = ceq_r(v229, splat(0u32 as u32));
									v232 = and_r(v220, v231);
									v233 = any(&v232);
									if v233 {
										v244 = { let a = at(0u64.wrapping_add((v225 as u64)), v226, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v104, splat(1u32 as u32))); let b = bits(&v232); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
										v245 = bsl_r(v232, v244, v229);
										v248 = v245;
										break 'b25;
									} else {
										v248 = v229;
										break 'b25;
									}
								}
								'b32: {
									v250 = ceq_r(v248, splat(0u32 as u32));
									v251 = and_r(v220, v250);
									v252 = any(&v251);
									if v252 {
										v254 = bsl_r(v251, splat(if true { u32::MAX } else { 0 }), v222);
										v255 = (((v184 as u64)) as *const u32).read_unaligned();
										v257 = 384u32.wrapping_add(16u32.wrapping_mul(v255));
										v259 = (((v152.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v260 = 8u32.wrapping_mul(v259);
										v262 = add_r(splat(v257 as u32), mul_r(splat(v260 as u32), v221));
										(v271, v272) = (v251, 0u32);
										'l31: loop {
											'b45: {
												v273 = any(&v271);
												if v273 {
													v278 = add_r(v183, splat(8u32 as u32));
													v281 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v271, v278), 1);
													v283 = clt_r(splat(v272 as u32), v281);
													v284 = and_r(v271, v283);
													v285 = any(&v284);
													if v285 {
														v288 = 8u32.wrapping_mul(v272);
														v289 = add_r(v262, splat(v288 as u32));
														v291 = add64(splat64(v152 as u64), cat_w(v289, R([vdupq_n_u32(0); 2])));
														v292 = ifc2000e2ca948e99(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v284, v76, v137, v140, v143, v146, v187, v149, v104, v183, v272);
														{ let i = words2(v289); stj_u64(v284, v292, |j| ((0u64.wrapping_add((v152 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v294 = bic_r(v284, v166);
														v295 = any(&v294);
														if v295 {
															v298 = v272.wrapping_add(1u32);
															(v271, v272) = (v294, v298);
															continue 'l31;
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
											v275 = bic_r(v251, v166);
											v276 = orr_r(v223, v275);
											(v265, v266) = (v276, v254);
											break 'b32;
										}
									} else {
										(v265, v266) = (v223, v222);
										break 'b32;
									}
								}
								'b46: {
									v267 = bic_r(v220, v265);
									v268 = bic_r(v267, v166);
									v269 = any(&v268);
									if v269 {
										v302 = i0f358ac0066811db(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v268, v76, v137, v140, v143, v146, v187, v149, v104, v183, v215, sub_r(v248, splat(1u32 as u32)), v171, v173);
										v303 = v302;
										v304 = and_r(v268, v303);
										v305 = orr_r(v265, v304);
										v306 = bic_r(v268, v305);
										v307 = bic_r(v306, v166);
										v310 = bsl_r(v307, and_r(add_r(v221, splat(1u32 as u32)), splat(v186 as u32)), v221);
										(v313, v314) = (v305, v310);
										break 'b46;
									} else {
										(v313, v314) = (v265, v221);
										break 'b46;
									}
								}
								v315 = bic_r(v220, v313);
								v316 = bic_r(v315, v166);
								v317 = any(&v316);
								if v317 {
									v319 = v224.wrapping_add(1u32);
									if v317 {
										if ((v319 <= v186)) {
											(v220, v221, v222, v223, v224) = (v316, v314, v266, v313, v319);
											continue 'l18;
										} else {
											(v235, v236) = (v314, v266);
											break 'b17;
										}
									} else {
										(v235, v236) = (v314, v266);
										break 'b17;
									}
								} else {
									(v235, v236) = (v314, v266);
									break 'b17;
								}
							}
						} else {
							(v235, v236) = (v217, splat(if false { u32::MAX } else { 0 }));
							break 'b17;
						}
					} else {
						(v235, v236) = (v217, splat(if false { u32::MAX } else { 0 }));
						break 'b17;
					}
				}
				if v168 {
					'b26: {
						v327 = v214;
						v328 = and_r(v167, v327);
						v329 = bic_r(v167, v327);
						v330 = any(&v328);
						if v330 {
							v333 = v152.wrapping_add(384u64);
							v336 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v235), splat(1u32 as u32)));
							v338 = add64(splat64(v333 as u64), cat_w(v336, R([vdupq_n_u32(0); 2])));
							{ let a = at(0u64.wrapping_add((v333 as u64)), v336, 1); let xs = words2(v212); let ys = [0; 8]; let b = bits(&v328); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v343 = v236;
							break 'b26;
						} else {
							v343 = splat(if v60 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					'b35: {
						v344 = any(&v329);
						if v344 {
							'b40: {
								v346 = and_r(v215, splat(2147483647u32 as u32));
								v348 = add_r(splat(v173.wrapping_mul(8u32) as u32), v346);
								v350 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v353 = add_r(add_r(splat(v350 as u32), mul_r(splat(128u32 as u32), v348)), splat(8u32 as u32));
								v356 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v329, v353), 1);
								v357 = cne_r(v356, splat(0u32 as u32));
								v358 = v357;
								v359 = and_r(v329, v358);
								v360 = any(&v359);
								if v360 {
									v369 = v152.wrapping_add(384u64);
									v372 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v235), splat(2u32 as u32)));
									v374 = add64(splat64(v369 as u64), cat_w(v372, R([vdupq_n_u32(0); 2])));
									v375 = i0d4e0de7124bbb5b(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v359, v76, v137, v146, v187, v149, v104);
									{ let a = at(0u64.wrapping_add((v369 as u64)), v372, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v375)))); let ys = [0; 8]; let b = bits(&v359); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									break 'b40;
								} else {
									break 'b40;
								}
							}
							v382 = ceq_r(v236, R([vdupq_n_u32(0); 2]));
							v383 = and_r(v329, v382);
							v384 = bic_r(v329, v382);
							v385 = bsl_r(v383, splat(if false { u32::MAX } else { 0 }), v343);
							v386 = any(&v384);
							if v386 {
								'b59: {
									v390 = and_r(v357, splat(if ((v203 != 0u32)) { u32::MAX } else { 0 }));
									v391 = and_r(v384, v390);
									v392 = bic_r(v384, v390);
									v393 = any(&v391);
									if v393 {
										v396 = fla((cx.fp as u64).wrapping_add(28416), 128);
										v397 = i8c995dad349c113a(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v391, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), splat64(v187 as u64), splat64(v149 as u64), v104, v183, v396);
										v398 = ibf060d41cb6a190b(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v391, splat64(v76 as u64), splat64(v146 as u64), splat64(v187 as u64), v346, v396, v397);
										v400 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v212.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v401 = and_r(v391, v400);
										v402 = bic_r(v391, v400);
										v403 = ceq_r(v398, splat(0u32 as u32));
										v404 = bsl_r(v401, v403, v385);
										v405 = any(&v402);
										if v405 {
											'b68: {
												v411 = v403;
												v412 = and_r(v402, v411);
												v413 = bic_r(v402, v411);
												v414 = any(&v412);
												if v414 {
													'b71: {
														v417 = ceq_r(v174, splat(4294967295u32 as u32));
														v418 = v417;
														v419 = bic_r(v412, v418);
														v420 = any(&v419);
														if v420 {
															v426 = fla((cx.fp as u64).wrapping_add(33792), 176);
															cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v76 as u64); 8], &v419, 176);
															v431 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v174), splat(2u32 as u32))));
															v434 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v419, v431), 1);
															v435 = iaff4e12d779ccb81(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v419, v426, splat64(v152 as u64), v235, v397, v434);
															v437 = bsl_r(v419, ceq_r(v435, splat(4294967295u32 as u32)), v417);
															v440 = v437;
															break 'b71;
														} else {
															v440 = v417;
															break 'b71;
														}
													}
													v441 = bsl_r(v412, v440, v404);
													v423 = v441;
													break 'b68;
												} else {
													v423 = v404;
													break 'b68;
												}
											}
											v424 = any(&v413);
											if v424 {
												'b77: {
													v444 = ceq_r(and_r(v398, splat(2147483648u32 as u32)), splat(0u32 as u32));
													v445 = v444;
													v446 = and_r(v413, v445);
													v447 = any(&v446);
													if v447 {
														v450 = fla((cx.fp as u64).wrapping_add(33792), 176);
														cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v76 as u64); 8], &v446, 176);
														v452 = fla((cx.fp as u64).wrapping_add(39424), 56);
														cpy(at((cx.fp as u64).wrapping_add(39424), iota(0), 56), [(v187 as u64); 8], &v446, 56);
														v454 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 56);
														v455 = fla((cx.fp as u64).wrapping_add(39456), 56);
														v456 = ld_u32(((cx.fp as u64).wrapping_add(39456)) as *const u8, iota(0), 56);
														v461 = lda_u32(add64(v454, mul64(cat_w(add_r(v456, v346), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v446);
														v462 = ib422d85650ff4e46(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v446, v450, v461);
														v464 = sub_r(and_r(v398, splat(268435455u32 as u32)), splat(1u32 as u32));
														v466 = lda_u64(add64(v462, splat64(600u64 as u64)), v446);
														v472 = lda_u32(add64(v462, add64(v466, cat_w(mul_r(splat(4u32 as u32), v464), R([vdupq_n_u32(0); 2])))), v446);
														v474 = bsl_r(v446, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v472.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v444);
														v477 = v474;
														break 'b77;
													} else {
														v477 = v444;
														break 'b77;
													}
												}
												v478 = bsl_r(v413, v477, v423);
												v408 = v478;
												break 'b59;
											} else {
												v408 = v423;
												break 'b59;
											}
										} else {
											v408 = v404;
											break 'b59;
										}
									} else {
										v408 = v385;
										break 'b59;
									}
								}
								v409 = any(&v392);
								if v409 {
									'b74: {
										v480 = ceq_r(v174, splat(4294967295u32 as u32));
										v481 = v480;
										v482 = bic_r(v392, v481);
										v483 = any(&v482);
										if v483 {
											v486 = add_r(v183, splat(8u32 as u32));
											v489 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v482, v486), 1);
											v490 = fla((cx.fp as u64).wrapping_add(33792), 176);
											cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v76 as u64); 8], &v482, 176);
											v495 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v174), splat(2u32 as u32))));
											v498 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v482, v495), 1);
											v499 = iaff4e12d779ccb81(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v482, v490, splat64(v152 as u64), v235, v489, v498);
											v500 = cne_r(v499, splat(4294967295u32 as u32));
											v501 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v212.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v502 = and_r(v500, splat(1));
											v505 = bsl_r(v482, ceq_r(v502, and_r(v501, splat(1))), v480);
											v508 = v505;
											break 'b74;
										} else {
											v508 = v480;
											break 'b74;
										}
									}
									v509 = bsl_r(v392, v508, v408);
									v363 = v509;
									break 'b35;
								} else {
									v363 = v408;
									break 'b35;
								}
							} else {
								v363 = v385;
								break 'b35;
							}
						} else {
							v363 = v343;
							break 'b35;
						}
					}
					v365 = ceq_r(v363, R([vdupq_n_u32(0); 2]));
					v366 = and_r(v167, v365);
					v367 = any(&v366);
					if v367 {
						v511 = (((v153 as u64)) as *const u32).read_unaligned();
						v515 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v511 as u32), v104), splat(3u32 as u32))));
						{ let i = words2(v515); stj_u32(v366, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `po_close`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3d60309380ce090b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v163: u32;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v157: u64;
	let mut v158: R<4>;
	let mut v161: R<2>;
	v4 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26) = (v4, v10, splat64(v18 as u64), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		(v28, v29, v30, v31, v32, v33, v34) = (v22, 0u32, v23, v24, v25, v26, splat(if false { u32::MAX } else { 0 }));
		'l2: loop {
			'b7: {
				v35 = any(&v28);
				if v35 {
					v52 = lda_u32(add64(a1, splat64(52u64 as u64)), v28);
					v54 = clt_r(splat(v29 as u32), v52);
					v55 = and_r(v28, v54);
					v56 = any(&v55);
					if v56 {
						'b14: {
							v59 = lda_u64(a2, v55);
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = lda_u64(a2, v67);
									v72 = fla((cx.fp as u64).wrapping_add(10240), 4);
									v73 = i1bce8bd7490d226c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v67, a0, a1, splat(v29 as u32), v71, v72);
									v74 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10240)) as *const u32).add(4 * r))));
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = lda_u64(a2, v77);
										v90 = i907be312a6aee4d4(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v77, a0, a1, splat(v29 as u32), v89);
										v92 = bsl_r(v77, ceq_r(v90, R([vdupq_n_u32(0); 2])), v75);
										v95 = v92;
										break 'b15;
									} else {
										v95 = v75;
										break 'b15;
									}
								}
								v96 = v95;
								v97 = and_r(v67, v96);
								v98 = orr_r(v65, v97);
								v99 = bic_r(v67, v98);
								v100 = bic_r(v99, v30);
								v101 = any(&v100);
								if v101 {
									v103 = fla((cx.fp as u64).wrapping_add(10496), 48);
									v104 = lda_u64(a2, v100);
									v105 = fla((cx.fp as u64).wrapping_add(23808), 48);
									i1897ce8b4d85e480(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v100, a0, a1, splat(v29 as u32), v104, v105);
									v107 = fla((cx.fp as u64).wrapping_add(25600), 48);
									cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(23808), &v100, 48);
									v109 = fla((cx.fp as u64).wrapping_add(12032), 48);
									cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(25600), &v100, 48);
									cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(12032), &v100, 48);
									v113 = ld_u64(((cx.fp as u64).wrapping_add(12032).wrapping_add(8u64)) as *const u8, iota(0), 48);
									v115 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(44u64)) as *const u8, iota(0), 48);
									v116 = bsl_w(v100, v113, v31);
									v117 = bsl_r(v100, v115, v32);
									v119 = ceq_r(v117, splat(0u32 as u32));
									v120 = and_r(v100, v119);
									v121 = bsl_r(v120, splat(if false { u32::MAX } else { 0 }), v33);
									v122 = orr_r(v30, v120);
									v123 = bic_r(v100, v98);
									v124 = bic_r(v123, v122);
									v125 = any(&v124);
									if v125 {
										'b24: {
											v128 = lda_u64(a3, v124);
											v129 = lda_u64(a4, v124);
											v130 = ib8acb4dddd003053(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v124, v103, v128, v129);
											sta_u64(a3, v124, v130);
											v132 = lda_u64(a4, v124);
											v133 = ge64(splat64(4294967295u64 as u64), v132);
											v136 = and_r(v133, ge64(splat64(4294967295u64 as u64), v116));
											v137 = and_r(v124, v136);
											v139 = shr64(mul64(v132, v116), (16u64 as u32) % 64);
											v140 = bic_r(v124, v98);
											v141 = bic_r(v140, v137);
											v142 = any(&v141);
											if v142 {
												v146 = ge64(v132, v116);
												v147 = bic_r(v141, v146);
												v148 = bsl_w(v147, v116, v132);
												v149 = bsl_w(v147, v132, v116);
												v151 = ifadd7b84a7a7633c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v141, shr64(v148, (16u64 as u32) % 64), v149);
												v152 = bsl_w(v141, v151, v139);
												v155 = v152;
												break 'b24;
											} else {
												v155 = v139;
												break 'b24;
											}
										}
										sta_u64(a4, v124, v155);
										v157 = 1u64.wrapping_shl(v60 as u32);
										v158 = lda_u64(a2, v124);
										sta_u64(a2, v124, orr_r(v158, splat64(v157 as u64)));
										v161 = bsl_r(v124, splat(if true { u32::MAX } else { 0 }), v34);
										(v81, v82, v83, v84, v85) = (v122, v116, v117, v121, v161);
										break 'b14;
									} else {
										(v81, v82, v83, v84, v85) = (v122, v116, v117, v121, v34);
										break 'b14;
									}
								} else {
									(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
									break 'b14;
								}
							} else {
								(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
								break 'b14;
							}
						}
						v86 = bic_r(v55, v81);
						v87 = any(&v86);
						if v87 {
							v163 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31, v32, v33, v34) = (v86, v163, v81, v82, v83, v84, v85);
							continue 'l2;
						} else {
							(v37, v38, v39, v40, v41) = (v81, v85, v84, v82, v83);
							break 'b7;
						}
					} else {
						(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
						break 'b7;
					}
				} else {
					(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
					break 'b7;
				}
			}
			v42 = bic_r(v22, v37);
			v44 = ceq_r(v38, R([vdupq_n_u32(0); 2]));
			v45 = and_r(v42, v44);
			v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v39);
			v47 = orr_r(v37, v45);
			v48 = bic_r(v22, v47);
			v49 = any(&v48);
			if v49 {
				(v22, v23, v24, v25, v26) = (v48, v47, v40, v41, v46);
				continue 'l1;
			} else {
				return v46;
			}
		}
	}
}

/// `wave_retract_write_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3daa4b08a4fc091f(cx: Cx) {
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ifc1ca08e08f06272(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3ded06c0e16b9445(cx: Cx) {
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	icae5e6475416f169(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3df3335a28dd8138(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v30: u32;
	let mut v31: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			v19 = i0fa77283a09b995e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, a3);
			v21 = (v19.wrapping_shr(32u64 as u32) as u32);
			v23 = i0b9201c704cdb154(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, v21, ((v19 as u32)), 0u32, 1u32, a3);
			v25 = clt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v1, v25);
			v28 = i18b5a91e506f9609(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, bsl_r(v26, v23, splat(1u32 as u32)));
			v33 = v28;
			break 'b3;
		} else {
			v30 = i2e02b9bbbc8d9ff5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
			v31 = i121fdb7be61f6581(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3, v30);
			v33 = splat(v31 as u32);
			break 'b3;
		}
	}
	return v33;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3df7409971d9bcc4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v64: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v66: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v85: R<2>;
	let mut v90: R<2>;
	let mut v68: R<2>;
	let mut v93: u32;
	'b4: {
		v1 = k;
		v19 = (l64(a0)[first(&v1) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = (l64(a1)[first(&v1) & 7] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a2)[first(&v1) & 7] as u64);
		v30 = eq64(a2, splat64(v28 as u64));
		v31 = bic_r(v1, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a3)[first(&v1) & 7] as u64);
		v35 = eq64(a3, splat64(v33 as u64));
		v36 = bic_r(v1, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a4)[first(&v1) & 7] as u64);
		v40 = eq64(a4, splat64(v38 as u64));
		v41 = bic_r(v1, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a5)[first(&v1) & 7] as u64);
		v45 = eq64(a5, splat64(v43 as u64));
		v46 = bic_r(v1, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a6)[first(&v1) & 7] as u64);
		v50 = eq64(a6, splat64(v48 as u64));
		v51 = bic_r(v1, v50);
		v52 = orr_r(v47, v51);
		v53 = any(&v52);
		if v53 {
			v55 = eor_r(splat(2654435769u32 as u32), a9);
			(v61, v62, v63) = (v1, 0u32, v55);
			'l3: loop {
				'b9: {
					v64 = any(&v61);
					if v64 {
						v73 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v61);
						v75 = clt_r(splat(v62 as u32), v73);
						v76 = and_r(v61, v75);
						v77 = any(&v76);
						if v77 {
							v80 = ibf7ecb8cd44df052(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v76, a0, a1, a2, a3, a4, a5, a6, a7, a8, v62);
							v81 = v80;
							v85 = bsl_r(v76, mul_r(eor_r(v63, (lo::<2, 4>(v81))), splat(2246822519u32 as u32)), v63);
							v90 = bsl_r(v76, mul_r(eor_r(v85, (lo::<2, 4>(shr64(v81, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v63);
							if v77 {
								v93 = v62.wrapping_add(1u32);
								(v61, v62, v63) = (v76, v93, v90);
								continue 'l3;
							} else {
								v66 = v90;
								break 'b9;
							}
						} else {
							v66 = v63;
							break 'b9;
						}
					} else {
						v66 = v63;
						break 'b9;
					}
				}
				v68 = eor_r(v66, R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v59 = v68;
				break 'b4;
			}
		} else {
			v57 = i5e079f30c64635da(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v19, v23, v28, v33, v38, v43, v48, a7, a8, a9);
			v59 = v57;
			break 'b4;
		}
	}
	return v59;
}

/// `merge_encplan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3e2d263991bfb394(cx: Cx) {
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
	i1b562a71dc222a22(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ord_place_pass`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3e34de92ba74bf25(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = ica8d878fd21c202f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 2])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words2(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3e4e459e95137c2d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v26: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v30: u32;
	'b4: {
		v1 = k;
		v10 = i0fa77283a09b995e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
		v12 = (v10.wrapping_shr(32u64 as u32) as u32);
		v13 = (v10 as u32);
		v14 = i185960f8fc1070ab(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
		v15 = (v14 as u32);
		if ((1u32 <= v13)) {
			(v18, v19) = (1u32, v15);
			'l3: loop {
				v22 = i34dfa6362e029765(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, v12, v18, 1u32, 2u32, a3.wrapping_sub(v13).wrapping_add(v18));
				v23 = v19.wrapping_add(v22);
				v24 = any(&v1);
				if v24 {
					v30 = v18.wrapping_add(1u32);
					if v24 {
						if ((v30 <= v13)) {
							(v18, v19) = (v30, v23);
							continue 'l3;
						} else {
							v26 = v23;
							break 'b4;
						}
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = v15;
			break 'b4;
		}
	}
	return v26;
}

/// `plan_lines_list_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3e5337dd2c87c5db(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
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
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v131: u32;
	let mut v121: u32;
	let mut v122: u32;
	let mut v128: u32;
	let mut v149: u32;
	let mut v152: u32;
	let mut v154: u32;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(38912);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v10, v85);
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
		v96 = and_r(v10, v95);
		v97 = bic_r(v10, v96);
		v98 = any(&v97);
		if v98 {
			'b15: {
				v110 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v111 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v110);
				v113 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v114 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v113);
				v116 = (((v111.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
				v118 = 336u32.wrapping_add(1960u32.wrapping_mul(v116));
				if v98 {
					if ((0u32 < v116)) {
						(v121, v122) = (0u32, 0u32);
						'l16: loop {
							'b19: {
								v128 = (((v114.wrapping_add(((336u32.wrapping_add(1960u32.wrapping_mul(v121)).wrapping_add(416u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v128 != 0u32)) {
									(((v114.wrapping_add(((v118.wrapping_add(4u32.wrapping_mul(v122)) as u64))) as u64)) as *mut u32).write_unaligned(v121);
									v149 = v122.wrapping_add(1u32);
									v152 = v149;
									break 'b19;
								} else {
									v152 = v122;
									break 'b19;
								}
							}
							if v98 {
								v154 = v121.wrapping_add(1u32);
								if v98 {
									if ((v154 < v116)) {
										(v121, v122) = (v154, v152);
										continue 'l16;
									} else {
										v131 = v152;
										break 'b15;
									}
								} else {
									v131 = v152;
									break 'b15;
								}
							} else {
								v131 = v152;
								break 'b15;
							}
						}
					} else {
						v131 = 0u32;
						break 'b15;
					}
				} else {
					v131 = 0u32;
					break 'b15;
				}
			}
			(((v114.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v131);
			(((v114.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v114.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v116);
			return ;
		} else {
			return ;
		}
	}
}

/// `ord_a1`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3e64643060ba5488(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

