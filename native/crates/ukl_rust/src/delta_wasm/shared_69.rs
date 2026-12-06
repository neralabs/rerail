//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `clif_bloom_may`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iee453250a9b65aab(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64(add64(a0, cat_w(add_r(v52, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v30);
				v58 = i71949cf3e00c1508(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = i5bdb441b44fdeca4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `killed_above`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iee6a0c0361b84857(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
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
		v15 = i8538913838f658a6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v14, a3);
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
									v58 = ibd3f2616468cbf13(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, v46, v48, a3);
									v60 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v58.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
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
									v66 = iccd97cf73b85278b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v54, v46, a2, a3);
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

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iee8ce3584dfed331(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v54: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		ie6c0bb9264eb0079(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v15 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v29);
		v32 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28928);
		i631850ca9559c62b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			v54 = v46.wrapping_mul(v44);
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `row_before`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieea3e244422c1b7b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v21: R<2>;
	let mut v50: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v11 = false;
	(v13, v14, v15, v16) = (v1, 0u32, splat(if v11 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = lda_u32(add64(a0, splat64(56u64 as u64)), v13);
				v27 = clt_r(splat(v14 as u32), v25);
				v28 = and_r(v13, v27);
				v29 = any(&v28);
				if v29 {
					v33 = lda_u64(add64(a0, splat64(24u64 as u64)), v28);
					v36 = lda_u8(add64(v33, splat64(((v14 as u64)) as u64)), v28);
					v37 = v36;
					v38 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a0, a1, v37);
					v39 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a2, a3, v37);
					v41 = ne64(v38, v39);
					v42 = and_r(v28, v41);
					v44 = bsl_r(v42, lt64s(v38, v39), v15);
					v45 = orr_r(v16, v42);
					v46 = bic_r(v28, v45);
					v47 = any(&v46);
					if v47 {
						v50 = v14.wrapping_add(1u32);
						(v13, v14, v15, v16) = (v46, v50, v44, v45);
						continue 'l1;
					} else {
						(v19, v20) = (v45, v44);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v1, v19);
		return bsl_r(v21, splat(if false { u32::MAX } else { 0 }), v20);
	}
}

/// `seq_val`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ief16f25be8367274(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: i64;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	'b5: {
		v1 = k;
		v9 = 0i64;
		v10 = ib9c182c38cfa1273(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, a0, a1, a2);
		v11 = lda_u32(a1, v1);
		v13 = ceq_r(v11, splat(0u32 as u32));
		v14 = and_r(v1, v13);
		v15 = bic_r(v1, v13);
		v16 = any(&v14);
		if v16 {
			'b6: {
				v18 = add64(a1, splat64(8u64 as u64));
				v19 = lda_u32(v18, v14);
				v20 = lda_u32(v18, v14);
				v21 = cge_r(v20, splat(3u32 as u32));
				v22 = v21;
				v23 = and_r(v14, v22);
				v24 = lda_u32(a1, v23);
				v27 = and_r(v21, ceq_r(v24, splat(0u32 as u32)));
				v28 = and_r(v14, v27);
				v29 = bic_r(v14, v27);
				v30 = any(&v28);
				if v30 {
					v37 = lda_u32(add64(a1, splat64(16u64 as u64)), v28);
					v39 = idc6b3a96e1f973d9(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v28, a0, add_r(v37, a2), splat(0u32 as u32));
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v44 = i7cfad3b4ed3a4bc8(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v14, v19, v10, bsl_w(v29, splat64((0i64 as i64) as u64), v42));
			v33 = v44;
			break 'b5;
		} else {
			v33 = splat64(v9 as u64);
			break 'b5;
		}
	}
	return bsl_w(v15, v10, v33);
}

/// `k0_args`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ief1e62e65e763327(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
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
	let mut v51: R<4>;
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
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v17 = add64(a0, splat64(8u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = add64(a0, splat64(40u64 as u64));
	v20 = lda_u64(v17, v0);
	v21 = i223ef6b9e52ecba8(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = ib399e811d1d253cc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = lda_u64(add64(a0, splat64(176u64 as u64)), v46);
							v52 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							i4e077ceb7e0feece(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, v51, v52, v53, splat64(v54 as u64), v57, cat_w(v24, R([vdupq_n_u32(0); 2])));
							v60 = i46ea1c5e7bb2b436(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a0, a1, v24, a5);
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
						v74 = lda_u64(v17, v71);
						v75 = lda_u64(v17, v71);
						v76 = ib16e9d740915dd9e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v74, v19, v75, v24);
						v77 = lda_u64(v17, v71);
						v78 = lda_u64(v17, v71);
						v79 = ib16e9d740915dd9e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v71, v77, v19, v78, a4);
						v81 = clt_r(v76, v79);
						v82 = bic_r(v71, v81);
						v83 = bsl_r(v82, splat(4294967295u32 as u32), v76);
						(v23, v24, v25, v26, v27) = (v71, v83, v68, v69, v70);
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

/// `ch_lower`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ief3c60db3ab7c701(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: R<2>, a7: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v38: i64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: u32;
	let mut v85: i64;
	let mut v87: u32;
	let mut v88: i64;
	let mut v90: u32;
	let mut v91: i64;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v107: bool;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: i64;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<4>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v231: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v259: R<2>;
	let mut v272: R<2>;
	let mut v273: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v277: bool;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v415: R<2>;
	let mut v416: u32;
	let mut v417: R<4>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v424: bool;
	let mut v302: R<4>;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v306: u32;
	let mut v307: u32;
	let mut v308: R<2>;
	let mut v310: R<4>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v401: R<2>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v325: R<4>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v438: bool;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v360: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v398: u32;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v1265: R<2>;
	let mut v1266: bool;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v373: u32;
	let mut v374: R<2>;
	let mut v379: u32;
	let mut v380: R<2>;
	let mut v382: R<4>;
	let mut v383: R<4>;
	let mut v387: u32;
	let mut v388: R<2>;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v1270: R<2>;
	let mut v1276: R<2>;
	let mut v1282: R<2>;
	let mut v1288: R<2>;
	let mut v1294: R<2>;
	let mut v1300: R<2>;
	let mut v1306: R<2>;
	let mut v1312: R<2>;
	let mut v1316: R<2>;
	let mut v1318: R<2>;
	let mut v1319: R<2>;
	let mut v1322: R<2>;
	let mut v1323: R<2>;
	let mut v452: bool;
	let mut v455: R<2>;
	let mut v1324: R<2>;
	let mut v1325: bool;
	let mut v492: R<2>;
	let mut v490: R<2>;
	let mut v459: R<4>;
	let mut v460: R<2>;
	let mut v461: R<4>;
	let mut v462: R<2>;
	let mut v463: R<4>;
	let mut v465: R<4>;
	let mut v467: R<4>;
	let mut v469: R<2>;
	let mut v472: R<4>;
	let mut v473: R<2>;
	let mut v476: R<4>;
	let mut v477: R<2>;
	let mut v480: R<4>;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v1328: R<2>;
	let mut v1334: R<2>;
	let mut v1340: R<2>;
	let mut v1346: R<2>;
	let mut v1352: R<2>;
	let mut v1358: R<2>;
	let mut v1364: R<2>;
	let mut v1370: R<2>;
	let mut v1371: u32;
	let mut v1372: R<2>;
	let mut v1373: R<2>;
	let mut v1374: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: u32;
	let mut v497: R<2>;
	let mut v649: R<4>;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v1375: bool;
	let mut v498: bool;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v1384: R<2>;
	let mut v1385: R<2>;
	let mut v1386: bool;
	let mut v1377: R<2>;
	let mut v1378: R<2>;
	let mut v1379: R<2>;
	let mut v504: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v500: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v1390: R<2>;
	let mut v1392: R<2>;
	let mut v1393: R<2>;
	let mut v1394: R<2>;
	let mut v1395: R<2>;
	let mut v1396: R<2>;
	let mut v1397: bool;
	let mut v1380: R<2>;
	let mut v1381: bool;
	let mut v513: u64;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: bool;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v537: R<2>;
	let mut v538: u32;
	let mut v539: R<2>;
	let mut v682: R<2>;
	let mut v685: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v1400: R<4>;
	let mut v1401: R<4>;
	let mut v1402: R<2>;
	let mut v1403: R<2>;
	let mut v1405: R<2>;
	let mut v1407: R<2>;
	let mut v1408: R<2>;
	let mut v1409: R<2>;
	let mut v1410: bool;
	let mut v1413: R<2>;
	let mut v1414: R<2>;
	let mut v1415: R<2>;
	let mut v1494: R<2>;
	let mut v1498: R<2>;
	let mut v1500: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v540: bool;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v698: R<2>;
	let mut v700: R<2>;
	let mut v701: u32;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v1262: u32;
	let mut v1419: R<4>;
	let mut v1420: R<2>;
	let mut v1422: R<2>;
	let mut v1423: R<2>;
	let mut v1424: R<2>;
	let mut v1425: R<2>;
	let mut v1426: R<2>;
	let mut v1427: R<2>;
	let mut v1430: R<2>;
	let mut v1433: R<2>;
	let mut v1434: R<2>;
	let mut v1437: R<2>;
	let mut v1438: R<2>;
	let mut v1439: R<2>;
	let mut v1440: R<2>;
	let mut v1416: R<2>;
	let mut v1417: bool;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v542: R<2>;
	let mut v707: bool;
	let mut v1442: R<2>;
	let mut v1443: R<2>;
	let mut v1444: R<2>;
	let mut v1445: R<2>;
	let mut v1446: R<2>;
	let mut v1448: R<2>;
	let mut v1449: R<2>;
	let mut v1450: R<2>;
	let mut v1451: R<2>;
	let mut v1452: R<2>;
	let mut v1453: bool;
	let mut v1489: u32;
	let mut v534: u32;
	let mut v559: u64;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v544: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: bool;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v1457: R<2>;
	let mut v1459: R<2>;
	let mut v1465: R<2>;
	let mut v1471: R<2>;
	let mut v1473: R<4>;
	let mut v1474: R<4>;
	let mut v1479: R<2>;
	let mut v1481: R<4>;
	let mut v1482: R<4>;
	let mut v570: u32;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v577: R<4>;
	let mut v578: R<2>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v723: R<4>;
	let mut v725: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: bool;
	let mut v714: R<2>;
	let mut v715: bool;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v592: u32;
	let mut v593: R<2>;
	let mut v735: R<4>;
	let mut v736: R<4>;
	let mut v737: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: bool;
	let mut v594: bool;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v751: R<2>;
	let mut v752: bool;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v787: R<2>;
	let mut v596: bool;
	let mut v760: R<4>;
	let mut v761: R<2>;
	let mut v763: R<2>;
	let mut v766: R<2>;
	let mut v775: u32;
	let mut v788: R<2>;
	let mut v789: bool;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v798: R<2>;
	let mut v799: u32;
	let mut v800: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v801: bool;
	let mut v608: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v822: bool;
	let mut v803: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v874: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: bool;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v624: R<4>;
	let mut v627: R<4>;
	let mut v826: R<2>;
	let mut v829: R<2>;
	let mut v804: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v893: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: bool;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: bool;
	let mut v628: R<4>;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: bool;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: bool;
	let mut v907: R<2>;
	let mut v937: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: bool;
	let mut v646: u32;
	let mut v838: u64;
	let mut v839: u32;
	let mut v841: bool;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v924: bool;
	let mut v927: R<2>;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v919: R<2>;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v948: bool;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v844: u32;
	let mut v847: R<2>;
	let mut v850: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v934: R<2>;
	let mut v928: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1015: R<2>;
	let mut v1018: R<2>;
	let mut v954: R<2>;
	let mut v960: R<2>;
	let mut v962: R<4>;
	let mut v967: R<2>;
	let mut v973: R<2>;
	let mut v975: R<4>;
	let mut v977: R<2>;
	let mut v983: R<2>;
	let mut v985: R<4>;
	let mut v986: R<4>;
	let mut v991: R<2>;
	let mut v993: R<4>;
	let mut v998: R<2>;
	let mut v1117: R<2>;
	let mut v1118: u32;
	let mut v1119: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: bool;
	let mut v935: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: bool;
	let mut v1120: bool;
	let mut v857: u32;
	let mut v1024: R<4>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: bool;
	let mut v1033: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1141: bool;
	let mut v1122: R<2>;
	let mut v1040: R<4>;
	let mut v1041: R<4>;
	let mut v1042: R<2>;
	let mut v1044: R<2>;
	let mut v1047: R<2>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: bool;
	let mut v1144: R<4>;
	let mut v1146: R<2>;
	let mut v1147: R<4>;
	let mut v1148: R<4>;
	let mut v1149: R<2>;
	let mut v1150: R<2>;
	let mut v1152: R<2>;
	let mut v1154: R<2>;
	let mut v1156: R<4>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1161: bool;
	let mut v1125: R<2>;
	let mut v1132: R<2>;
	let mut v1134: R<2>;
	let mut v1135: R<2>;
	let mut v1136: R<2>;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1050: bool;
	let mut v1099: R<2>;
	let mut v1102: R<2>;
	let mut v1164: R<4>;
	let mut v1165: R<2>;
	let mut v1166: R<2>;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1175: R<2>;
	let mut v1177: R<4>;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1180: bool;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1052: R<4>;
	let mut v1053: R<4>;
	let mut v1054: R<2>;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: bool;
	let mut v1107: R<2>;
	let mut v1108: R<2>;
	let mut v1109: R<2>;
	let mut v1110: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1223: R<2>;
	let mut v1224: R<2>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1227: R<2>;
	let mut v1228: R<2>;
	let mut v1229: bool;
	let mut v1185: R<2>;
	let mut v1187: R<2>;
	let mut v1190: R<2>;
	let mut v1191: R<2>;
	let mut v1194: R<2>;
	let mut v1198: R<2>;
	let mut v1204: R<2>;
	let mut v1206: R<4>;
	let mut v1207: R<4>;
	let mut v1212: R<2>;
	let mut v1214: R<4>;
	let mut v1215: R<4>;
	let mut v1220: R<2>;
	let mut v1221: bool;
	let mut v1063: R<2>;
	let mut v1066: R<2>;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1070: R<2>;
	let mut v1071: R<2>;
	let mut v1072: bool;
	let mut v1233: R<2>;
	let mut v1236: R<2>;
	let mut v1237: R<2>;
	let mut v1238: R<2>;
	let mut v1239: bool;
	let mut v1259: u32;
	let mut v1076: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1084: R<2>;
	let mut v1085: R<2>;
	let mut v1090: R<2>;
	let mut v1093: R<2>;
	let mut v1242: R<2>;
	let mut v1245: R<2>;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1246: bool;
	let mut v1249: R<2>;
	let mut v1250: R<2>;
	let mut v1253: R<2>;
	let mut v1256: R<2>;
	'b4: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v38 = 0i64;
		v58 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v61 = i78b1a3478651a9d7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v24, v63);
		v65 = bic_r(v24, v64);
		v66 = any(&v65);
		if v66 {
			v68 = ie0578ab87ba883e2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v58, a2);
			v69 = fla((cx.fp as u64).wrapping_add(26880), 80);
			i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v68);
			v71 = fla((cx.fp as u64).wrapping_add(38912), 80);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v65, 80);
			v73 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, v69, a2, splat(0u32 as u32));
			v74 = ie0578ab87ba883e2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v58, a2);
			i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v74);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v65, 80);
			v77 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, v69, a2, splat(1u32 as u32));
			v78 = ie0578ab87ba883e2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v58, a2);
			i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, a0, v78);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v65, 80);
			v81 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v65, v69, a2, splat(2u32 as u32));
			v82 = i3725a142d41b0a24(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a0, a1, v73, v77);
			v84 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 as i64);
			v87 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v88 = (v87 as i64);
			v90 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 as i64);
			v92 = fla((cx.fp as u64).wrapping_add(12288), 4);
			v93 = i1b4cc99bd563b73b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a0, v73, v77, true, (0i64 as i64), (0i64 as i64));
			{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<2> = v93; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v65.0[r], v.0[r], o)); } }
			(v99, v100, v101, v102, v103, v104, v105, v106) = (v65, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v107 = any(&v99);
					if v107 {
						v184 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
						v186 = cne_r(v184, splat(4294967295u32 as u32));
						v187 = and_r(v99, v186);
						v188 = any(&v187);
						if v188 {
							v191 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
							v192 = ie0578ab87ba883e2(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, a0, v60, v191);
							v193 = fla((cx.fp as u64).wrapping_add(34560), 80);
							i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, a0, v192);
							v195 = fla((cx.fp as u64).wrapping_add(46592), 80);
							cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v187, 80);
							v197 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, v193, v191, splat(2u32 as u32));
							v198 = bsl_w(v187, v197, v100);
							v199 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
							v200 = ie0578ab87ba883e2(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, a0, v60, v199);
							i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, a0, v200);
							cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v187, 80);
							v203 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v187, v193, v199, splat(3u32 as u32));
							v204 = bsl_w(v187, v203, v101);
							v205 = bsl_r(v187, splat(if false { u32::MAX } else { 0 }), v102);
							v206 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
							v207 = ie0578ab87ba883e2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v187, a0, v60, v206);
							i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v187, a0, v207);
							cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v187, 80);
							v210 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v187, v69, v206, splat(4u32 as u32));
							v211 = i2771717c9633c105(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v187, a1, v210);
							v213 = ceq_r(v211, R([vdupq_n_u32(0); 2]));
							v214 = and_r(v187, v213);
							v216 = bsl_r(v214, add_r(v103, splat(1u32 as u32)), v103);
							v217 = cgt_r(a3, splat(0u32 as u32));
							v220 = and_r(v217, ceq_r(v216, a3));
							v221 = and_r(v214, v220);
							v222 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
							v223 = bsl_r(v221, v222, v104);
							v224 = bsl_r(v221, v105, v106);
							v226 = bsl_r(v187, add_r(v105, splat(1u32 as u32)), v105);
							v227 = bic_r(v187, v64);
							v228 = any(&v227);
							if v228 {
								v231 = i5c4ce33143e60031(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v227, a0, v73, v77, v205, v198, v204);
								{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<2> = v231; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v227.0[r], v.0[r], o)); } }
								(v99, v100, v101, v102, v103, v104, v105, v106) = (v227, v198, v204, v205, v216, v223, v226, v224);
								continue 'l3;
							} else {
								(v109, v110, v111, v112) = (v216, v224, v226, v223);
								break 'b9;
							}
						} else {
							(v109, v110, v111, v112) = (v103, v106, v105, v104);
							break 'b9;
						}
					} else {
						(v109, v110, v111, v112) = (v103, v106, v105, v104);
						break 'b9;
					}
				}
				'b15: {
					v113 = ceq_r(v82, R([vdupq_n_u32(0); 2]));
					v116 = and_r(v113, ceq_r(a3, add_r(v109, splat(1u32 as u32))));
					v117 = ((-1i64 as i32) as i64);
					v118 = iab048acb756b6ec9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a0, v73, v77, v117, v117);
					v119 = add_r(a4, splat(0u32 as u32));
					v121 = add64(splat64(a1 as u64), cat_w(v119, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v119); stj_u32(v65, (lo::<2, 4>(v73)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v124 = add_r(a4, splat(4u32 as u32));
					v126 = add64(splat64(a1 as u64), cat_w(v124, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v124); stj_u32(v65, (lo::<2, 4>(v77)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v129 = add_r(a4, splat(8u32 as u32));
					v131 = add64(splat64(a1 as u64), cat_w(v129, R([vdupq_n_u32(0); 2])));
					v132 = lo::<2, 4>(v81);
					{ let i = words2(v129); stj_u32(v65, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v134 = add_r(a4, splat(12u32 as u32));
					v136 = add64(splat64(a1 as u64), cat_w(v134, R([vdupq_n_u32(0); 2])));
					v137 = ie71c6398ca7f7271(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a0, v73);
					{ let i = words2(v134); stj_u32(v65, v137, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v139 = add_r(a4, splat(16u32 as u32));
					{ let i = words2(v139); stj_u32(v65, v110, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v143 = add_r(a4, splat(20u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 2])));
					v146 = v82;
					v147 = bic_r(v65, v146);
					v148 = v116;
					v149 = bic_r(v147, v148);
					{ let i = words2(v143); stj_u32(v65, bsl_r(v147, bsl_r(v149, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v153 = add_r(a4, splat(24u32 as u32));
					v155 = add64(splat64(a1 as u64), cat_w(v153, R([vdupq_n_u32(0); 2])));
					v156 = bic_r(v65, v148);
					{ let i = words2(v153); stj_u32(v65, add_r(v111, bsl_r(v156, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v160 = add_r(a4, splat(28u32 as u32));
					v162 = add64(splat64(a1 as u64), cat_w(v160, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v160); stj_u32(v65, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v164 = add_r(a4, splat(32u32 as u32));
					{ let i = words2(v164); stj_u32(v65, v118, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v168 = add_r(a4, splat(36u32 as u32));
					{ let i = words2(v168); stj_u32(v65, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v172 = add_r(a4, splat(40u32 as u32));
					{ let i = words2(v172); stj_u32(v65, a3, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v176 = add_r(a4, splat(44u32 as u32));
					{ let i = words2(v176); stj_u32(v65, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v65.0[r], v.0[r], o)); } }
					v181 = and_r(v65, v148);
					v182 = any(&v181);
					if v182 {
						v235 = add_r(a4, splat(48u32 as u32));
						{ let i = words2(v235); stj_u32(v181, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v239 = add_r(a4, splat(52u32 as u32));
						{ let i = words2(v239); stj_u32(v181, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v243 = add_r(a4, splat(56u32 as u32));
						{ let i = words2(v243); stj_u32(v181, v118, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v247 = add_r(a4, splat(60u32 as u32));
						{ let i = words2(v247); stj_u32(v181, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v251 = add_r(a4, splat(64u32 as u32));
						{ let i = words2(v251); stj_u32(v181, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v255 = add_r(a4, splat(68u32 as u32));
						{ let i = words2(v255); stj_u32(v181, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v259 = add_r(a4, splat(72u32 as u32));
						{ let i = words2(v259); stj_u32(v181, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v272, v273, v274, v275, v276) = (v181, 0u32, splat(0u32 as u32), v64, splat(0u32 as u32));
						'l14: loop {
							'b22: {
								v277 = any(&v272);
								if v277 {
									v286 = clt_r(splat(v273 as u32), v118);
									v287 = and_r(v272, v286);
									v288 = any(&v287);
									if v288 {
										'b32: {
											v292 = i9f2a0f2fd4e28a16(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v287, a0, v73, v77, v117, v117, ((v273 as i64)));
											v294 = ceq_r(v292, splat(4294967295u32 as u32));
											v295 = and_r(v287, v294);
											v296 = bsl_r(v295, splat(8u32 as u32), v274);
											v297 = orr_r(v275, v295);
											v298 = bic_r(v287, v297);
											v299 = any(&v298);
											if v299 {
												'b38: {
													v302 = cat_w(v292, R([vdupq_n_u32(0); 2]));
													v303 = fla((cx.fp as u64).wrapping_add(13824), 8);
													v304 = i5c1dab52247bc681(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v298, splat64(a0 as u64), v73, v302, v303);
													v306 = 20u32.wrapping_add(4u32.wrapping_mul(v273));
													v307 = 4u32.wrapping_mul(v306);
													v308 = add_r(a4, splat(v307 as u32));
													v310 = add64(splat64(a1 as u64), cat_w(v308, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v308); stj_u32(v298, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v313 = ceq_r(v304, splat(1u32 as u32));
													v314 = and_r(v298, v313);
													v315 = bic_r(v298, v313);
													v316 = any(&v314);
													if v316 {
														v325 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														v326 = i8588b37053030a5a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v314, a1, a4, v306, v325);
														v328 = cne_r(v326, splat(4294967295u32 as u32));
														v329 = and_r(v314, v328);
														v330 = bic_r(v314, v328);
														v331 = bsl_r(v329, splat(3u32 as u32), v304);
														v334 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v326, splat(1u32 as u32))));
														v337 = ld_u32(base_on(&v329, 0u64.wrapping_add((a1 as u64))), ix_on(v329, v334), 1);
														v338 = bsl_r(v329, v337, splat(0u32 as u32));
														v339 = any(&v330);
														if v339 {
															v360 = bsl_r(v330, splat(((65024u32 | v273.wrapping_shl(16u32 as u32))) as u32), v338);
															(v342, v343) = (v331, v360);
															break 'b38;
														} else {
															(v342, v343) = (v331, v338);
															break 'b38;
														}
													} else {
														(v342, v343) = (v304, splat(0u32 as u32));
														break 'b38;
													}
												}
												v345 = ceq_r(v342, splat(6u32 as u32));
												v346 = and_r(v315, v345);
												v347 = bic_r(v315, v345);
												v348 = bsl_r(v346, splat(6u32 as u32), v296);
												v349 = orr_r(v297, v346);
												v351 = ceq_r(v342, splat(0u32 as u32));
												v352 = and_r(v347, v351);
												v353 = bsl_r(v352, splat(8u32 as u32), v348);
												v354 = orr_r(v349, v352);
												v355 = bic_r(v298, v354);
												v356 = any(&v355);
												if v356 {
													v363 = ceq_r(v342, splat(4u32 as u32));
													v366 = orr_r(v363, ceq_r(v342, splat(5u32 as u32)));
													v367 = and_r(v355, v366);
													v370 = bsl_r(v367, orr_r(v276, splat(1u32.wrapping_shl(v273 as u32) as u32)), v276);
													{ let i = words2(v308); stj_u32(v355, v342, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v373 = 4u32.wrapping_mul(v306.wrapping_add(1u32));
													v374 = add_r(a4, splat(v373 as u32));
													{ let i = words2(v374); stj_u32(v355, v343, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v379 = 4u32.wrapping_mul(v306.wrapping_add(2u32));
													v380 = add_r(a4, splat(v379 as u32));
													v382 = add64(splat64(a1 as u64), cat_w(v380, R([vdupq_n_u32(0); 2])));
													v383 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words2(v380); stj_u32(v355, (lo::<2, 4>(v383)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v387 = 4u32.wrapping_mul(v306.wrapping_add(3u32));
													v388 = add_r(a4, splat(v387 as u32));
													v390 = add64(splat64(a1 as u64), cat_w(v388, R([vdupq_n_u32(0); 2])));
													v391 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
													{ let i = words2(v388); stj_u32(v355, (lo::<2, 4>(shr64(v391, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v319, v320, v321) = (v354, v353, v370);
													break 'b32;
												} else {
													(v319, v320, v321) = (v354, v353, v276);
													break 'b32;
												}
											} else {
												(v319, v320, v321) = (v297, v296, v276);
												break 'b32;
											}
										}
										v322 = bic_r(v287, v319);
										v323 = any(&v322);
										if v323 {
											v398 = v273.wrapping_add(1u32);
											(v272, v273, v274, v275, v276) = (v322, v398, v320, v319, v321);
											continue 'l14;
										} else {
											(v279, v280, v281) = (v319, v321, v320);
											break 'b22;
										}
									} else {
										(v279, v280, v281) = (v275, v276, v274);
										break 'b22;
									}
								} else {
									(v279, v280, v281) = (v275, v276, v274);
									break 'b22;
								}
							}
							v282 = bic_r(v181, v279);
							v283 = any(&v282);
							if v283 {
								v401 = add_r(a4, splat(76u32 as u32));
								{ let i = words2(v401); stj_u32(v282, v280, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v408 = bsl_r(v282, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v118))), splat(12u32 as u32));
								{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<2> = splat(1u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v282.0[r], v.0[r], o)); } }
								v410 = bsl_r(v282, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v265, v266, v267, v268) = (v279, v408, v281, v410);
								break 'b15;
							} else {
								(v265, v266, v267, v268) = (v279, splat(12u32 as u32), v281, splat(if true { u32::MAX } else { 0 }));
								break 'b15;
							}
						}
					} else {
						(v265, v266, v267, v268) = (v64, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b15;
					}
				}
				v269 = bic_r(v65, v265);
				v270 = any(&v269);
				if v270 {
					(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v269, 0u32, splat64(0u64 as u64), v266, v265, v267, splat(v36 as u32), splat(v36 as u32), v268);
					'l23: loop {
						'b35: {
							v424 = any(&v415);
							if v424 {
								v433 = clt_r(splat(v416 as u32), v111);
								v434 = and_r(v415, v433);
								v435 = any(&v434);
								if v435 {
									'b47: {
										v438 = (v416 == 0u32);
										if v438 {
											v442 = bsl_r(v434, cne_r(v112, splat(4294967295u32 as u32)), splat(if v438 { u32::MAX } else { 0 }));
											v445 = v442;
											break 'b47;
										} else {
											v445 = splat(if v438 { u32::MAX } else { 0 });
											break 'b47;
										}
									}
									'b55: {
										v446 = v445;
										v447 = and_r(v434, v446);
										v448 = bic_r(v434, v446);
										v449 = bsl_r(v447, v110, splat(4294967295u32 as u32));
										v450 = any(&v448);
										if v450 {
											'b58: {
												v452 = (v416 > 0u32);
												if v452 {
													v492 = splat(if v452 { u32::MAX } else { 0 });
													break 'b58;
												} else {
													v490 = bsl_r(v448, cne_r(v112, splat(4294967295u32 as u32)), splat(if v452 { u32::MAX } else { 0 }));
													v492 = v490;
													break 'b58;
												}
											}
											v493 = orr_r(v492, v116);
											(v495, v496, v497) = (v448, 0u32, v449);
											'l62: loop {
												'b75: {
													v498 = any(&v495);
													if v498 {
														v504 = clt_r(splat(v496 as u32), v111);
														v508 = and_r(and_r(v504, ceq_r(v497, splat(4294967295u32 as u32))), v493);
														v509 = and_r(v495, v508);
														v510 = any(&v509);
														if v510 {
															'b92: {
																v513 = (v496 as u64);
																v516 = eq64(and_r(shr64(v417, (v513 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v517 = v516;
																v518 = and_r(v509, v517);
																v519 = any(&v518);
																if v519 {
																	v522 = i415ac91dd9a0b30e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v518, a0, v73, v77, v496);
																	v523 = i99ab877dc919c2c1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v518, splat64(a0 as u64), splat64(a1 as u64), a4, v418, v73, v77, v522, v82, v116, v81);
																	v524 = bsl_r(v518, v523, v516);
																	v527 = v524;
																	break 'b92;
																} else {
																	v527 = v516;
																	break 'b92;
																}
															}
															v528 = v527;
															v529 = and_r(v509, v528);
															v530 = bsl_r(v529, splat(v496 as u32), v497);
															v531 = bic_r(v509, v419);
															v532 = any(&v531);
															if v532 {
																v534 = v496.wrapping_add(1u32);
																(v495, v496, v497) = (v531, v534, v530);
																continue 'l62;
															} else {
																v500 = v530;
																break 'b75;
															}
														} else {
															v500 = v497;
															break 'b75;
														}
													} else {
														v500 = v497;
														break 'b75;
													}
												}
												v501 = bic_r(v448, v419);
												v502 = cne_r(v500, splat(4294967295u32 as u32));
												(v537, v538, v539) = (v501, 0u32, v500);
												'l85: loop {
													'b103: {
														v540 = any(&v537);
														if v540 {
															v551 = clt_r(splat(v538 as u32), v111);
															v554 = and_r(v551, ceq_r(v539, splat(4294967295u32 as u32)));
															v555 = and_r(v537, v554);
															v556 = any(&v555);
															if v556 {
																v559 = (v538 as u64);
																v563 = eq64(and_r(shr64(v417, (v559 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v564 = and_r(v555, v563);
																v565 = bsl_r(v564, splat(v538 as u32), v539);
																v566 = bic_r(v555, v419);
																v567 = any(&v566);
																if v567 {
																	v570 = v538.wrapping_add(1u32);
																	(v537, v538, v539) = (v566, v570, v565);
																	continue 'l85;
																} else {
																	v542 = v565;
																	break 'b103;
																}
															} else {
																v542 = v539;
																break 'b103;
															}
														} else {
															v542 = v539;
															break 'b103;
														}
													}
													v544 = and_r(cne_r(v542, splat(4294967295u32 as u32)), splat(if a7 { u32::MAX } else { 0 }));
													v547 = and_r(v544, ceq_r(v502, R([vdupq_n_u32(0); 2])));
													v548 = and_r(v501, v547);
													v549 = any(&v548);
													if v549 {
														v573 = i3715bb1093397bb8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v548, a0, v73, v77, v542);
														v574 = ie0578ab87ba883e2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v548, a0, v60, v573);
														i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v548, a0, v574);
														cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v548, 80);
														v577 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v548, v69, v573, splat(4u32 as u32));
														v578 = ne64(v577, splat64(v85 as u64));
														v580 = and_r(v578, ne64(v577, splat64(v88 as u64)));
														v583 = and_r(v580, ne64(v577, splat64(v91 as u64)));
														v584 = and_r(v548, v583);
														v585 = any(&v584);
														if v585 {
															v588 = bsl_r(v584, splat(4294967295u32 as u32), v542);
															(v591, v592, v593) = (v584, 0u32, v588);
															'l121: loop {
																v594 = any(&v591);
																if v594 {
																	'b139: {
																		v596 = (v592 < 64u32);
																		if v596 {
																			v600 = bsl_r(v591, ceq_r(v593, splat(4294967295u32 as u32)), splat(if v596 { u32::MAX } else { 0 }));
																			v603 = v600;
																			break 'b139;
																		} else {
																			v603 = splat(if v596 { u32::MAX } else { 0 });
																			break 'b139;
																		}
																	}
																	v604 = v603;
																	v605 = and_r(v591, v604);
																	v606 = any(&v605);
																	if v606 {
																		'b156: {
																			v608 = add_r(a6, splat(v592 as u32));
																			v611 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v605, v608), 1);
																			v612 = v611;
																			v613 = clt_r(v612, v111);
																			v614 = v613;
																			v615 = and_r(v605, v614);
																			v616 = bic_r(v605, v614);
																			v617 = any(&v615);
																			if v617 {
																				v620 = i3715bb1093397bb8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v615, a0, v73, v77, v612);
																				v621 = ie0578ab87ba883e2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v615, a0, v60, v620);
																				i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v615, a0, v621);
																				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v615, 80);
																				v624 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v615, v69, v620, splat(4u32 as u32));
																				v627 = v624;
																				break 'b156;
																			} else {
																				v627 = splat64(v38 as u64);
																				break 'b156;
																			}
																		}
																		v628 = bsl_w(v616, splat64(v85 as u64), v627);
																		v633 = and_r(v613, eq64(and_r(shrv64(v417, and_r(lo::<2, 4>(cat_w(v611, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v635 = and_r(v633, ne64(v628, splat64(v85 as u64)));
																		v637 = and_r(v635, ne64(v628, splat64(v88 as u64)));
																		v640 = and_r(v637, ne64(v628, splat64(v91 as u64)));
																		v641 = and_r(v605, v640);
																		v642 = bsl_r(v641, v612, v593);
																		v643 = bic_r(v605, v419);
																		v644 = any(&v643);
																		if v644 {
																			v646 = v592.wrapping_add(1u32);
																			(v591, v592, v593) = (v643, v646, v642);
																			continue 'l121;
																		} else {
																			v455 = v642;
																			break 'b55;
																		}
																	} else {
																		v455 = v593;
																		break 'b55;
																	}
																} else {
																	v455 = v593;
																	break 'b55;
																}
															}
														} else {
															v455 = v542;
															break 'b55;
														}
													} else {
														v455 = v542;
														break 'b55;
													}
												}
											}
										} else {
											v455 = v449;
											break 'b55;
										}
									}
									'b63: {
										v459 = bsl_w(v434, orr_r(v417, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v455, R([vdupq_n_u32(0); 2]))), splat(63)))), v417);
										v460 = i3715bb1093397bb8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v434, a0, v73, v77, v455);
										v461 = fla((cx.fp as u64).wrapping_add(13824), 8);
										v462 = ie0578ab87ba883e2(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v434, a0, v60, v460);
										v463 = fla((cx.fp as u64).wrapping_add(34560), 80);
										i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v434, a0, v462);
										v465 = fla((cx.fp as u64).wrapping_add(46592), 80);
										cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v434, 80);
										v467 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v434, v463, v460, splat(2u32 as u32));
										{ let o = ld64n((cx.fp as u64).wrapping_add(13824) as u64); st64n((cx.fp as u64).wrapping_add(13824) as u64, bsl_w(v434, v467, o)); }
										v469 = ie0578ab87ba883e2(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v434, a0, v60, v460);
										i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v434, a0, v469);
										cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v434, 80);
										v472 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v434, v463, v460, splat(3u32 as u32));
										v473 = ie0578ab87ba883e2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v434, a0, v60, v460);
										i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v434, a0, v473);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v434, 80);
										v476 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v434, v69, v460, splat(4u32 as u32));
										v477 = ie0578ab87ba883e2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v434, a0, v60, v460);
										i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v434, a0, v477);
										cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v434, 80);
										v480 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v434, v69, v460, splat(5u32 as u32));
										v481 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
										v482 = i799add3d1d398391(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v434, a0, v73, v77, v481, v472);
										v484 = eq64(v476, splat64(v91 as u64));
										v485 = and_r(v434, v484);
										v486 = any(&v485);
										if v486 {
											v649 = fla((cx.fp as u64).wrapping_add(15104), 4);
											{ let p = ((cx.fp as u64).wrapping_add(15104)) as *mut u32; let v: R<2> = v418; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v485.0[r], v.0[r], o)); } }
											v651 = i85b8a6addea158cd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v485, splat64(a0 as u64), splat64(a1 as u64), a4, v418, v73, v77, v460, v92, v649);
											v653 = cne_r(v651, splat(0u32 as u32));
											v654 = and_r(v485, v653);
											v655 = bsl_r(v654, v651, v420);
											v656 = orr_r(v419, v654);
											v657 = bic_r(v485, v656);
											v658 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15104)) as *const u32).add(4 * r))));
											v659 = bsl_r(v657, v658, v418);
											(v662, v663, v664, v665) = (v657, v656, v659, v655);
											break 'b63;
										} else {
											(v662, v663, v664, v665) = (v34, v419, v418, v420);
											break 'b63;
										}
									}
									'b78: {
										v666 = bic_r(v434, v662);
										v667 = bic_r(v666, v663);
										v668 = any(&v667);
										if v668 {
											'b86: {
												if v438 {
													v682 = bsl_r(v667, cne_r(v112, splat(4294967295u32 as u32)), splat(if v438 { u32::MAX } else { 0 }));
													v685 = v682;
													break 'b86;
												} else {
													v685 = splat(if v438 { u32::MAX } else { 0 });
													break 'b86;
												}
											}
											v686 = ceq_r(v112, splat(4294967295u32 as u32));
											v687 = eq64(v476, splat64(v85 as u64));
											v689 = orr_r(v686, v687);
											v690 = bic_r(v667, v689);
											v691 = v685;
											v692 = bic_r(v690, v691);
											v694 = clt_r(v455, v110);
											v695 = bic_r(v692, v694);
											v698 = bsl_r(v690, bsl_r(v692, bsl_r(v695, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v700, v701, v702, v703, v704, v705, v706) = (v667, 0u32, v665, v663, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v421);
											'l95: loop {
												'b114: {
													v707 = any(&v700);
													if v707 {
														v718 = clt_r(splat(v701 as u32), v482);
														v719 = and_r(v700, v718);
														v720 = any(&v719);
														if v720 {
															'b124: {
																v723 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v725 = i1a6dfc7f84e1006e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v719, a0, v73, v77, v723, v472, ((v701 as i64)));
																v727 = ceq_r(v725, splat(4294967295u32 as u32));
																v728 = and_r(v719, v727);
																v729 = bsl_r(v728, splat(8u32 as u32), v702);
																v730 = orr_r(v703, v728);
																v731 = bic_r(v719, v730);
																v732 = any(&v731);
																if v732 {
																	v735 = cat_w(v725, R([vdupq_n_u32(0); 2]));
																	v736 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v737 = i5c1dab52247bc681(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v731, splat64(a0 as u64), v73, v735, v736);
																	v739 = ceq_r(v737, splat(0u32 as u32));
																	v740 = and_r(v731, v739);
																	v741 = bsl_r(v740, splat(8u32 as u32), v729);
																	v742 = orr_r(v730, v740);
																	v743 = bic_r(v731, v742);
																	v744 = any(&v743);
																	if v744 {
																		'b136: {
																			v754 = ceq_r(v737, splat(1u32 as u32));
																			v755 = v754;
																			v756 = and_r(v743, v755);
																			v757 = any(&v756);
																			if v757 {
																				v760 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v761 = ica753dedf41e0542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v756, splat64(a1 as u64), a4, v664, v760);
																				v763 = bsl_r(v756, ceq_r(v761, splat(4294967295u32 as u32)), v754);
																				v766 = v763;
																				break 'b136;
																			} else {
																				v766 = v754;
																				break 'b136;
																			}
																		}
																		v767 = v766;
																		v768 = and_r(v743, v767);
																		v769 = bsl_r(v768, splat(if true { u32::MAX } else { 0 }), v704);
																		v771 = ceq_r(v737, splat(6u32 as u32));
																		v772 = and_r(v743, v771);
																		v773 = bsl_r(v772, splat(if true { u32::MAX } else { 0 }), v705);
																		(v747, v748, v749, v750) = (v742, v741, v769, v773);
																		break 'b124;
																	} else {
																		(v747, v748, v749, v750) = (v742, v741, v704, v705);
																		break 'b124;
																	}
																} else {
																	(v747, v748, v749, v750) = (v730, v729, v704, v705);
																	break 'b124;
																}
															}
															v751 = bic_r(v719, v747);
															v752 = any(&v751);
															if v752 {
																v775 = v701.wrapping_add(1u32);
																(v700, v701, v702, v703, v704, v705, v706) = (v751, v775, v748, v747, v749, v750, v725);
																continue 'l95;
															} else {
																(v709, v710, v711, v712, v713) = (v747, v748, v749, v750, v725);
																break 'b114;
															}
														} else {
															(v709, v710, v711, v712, v713) = (v703, v702, v704, v705, v706);
															break 'b114;
														}
													} else {
														(v709, v710, v711, v712, v713) = (v703, v702, v704, v705, v706);
														break 'b114;
													}
												}
												v714 = bic_r(v667, v709);
												v715 = any(&v714);
												if v715 {
													'b133: {
														v778 = v687;
														v779 = bic_r(v714, v778);
														v780 = any(&v779);
														if v780 {
															v783 = i5e4e180ccef886ff(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v779, a1, v480, v482);
															v784 = bsl_r(v779, v783, splat(4294967295u32 as u32));
															v787 = v784;
															break 'b133;
														} else {
															v787 = splat(4294967295u32 as u32);
															break 'b133;
														}
													}
													'b141: {
														v788 = and_r(v714, v778);
														v789 = any(&v788);
														if v789 {
															(v798, v799, v800) = (v788, 0u32, splat(4294967295u32 as u32));
															'l140: loop {
																'b152: {
																	v801 = any(&v798);
																	if v801 {
																		'b157: {
																			v822 = (v799 < 6u32);
																			if v822 {
																				v826 = bsl_r(v798, ceq_r(v800, splat(4294967295u32 as u32)), splat(if v822 { u32::MAX } else { 0 }));
																				v829 = v826;
																				break 'b157;
																			} else {
																				v829 = splat(if v822 { u32::MAX } else { 0 });
																				break 'b157;
																			}
																		}
																		v830 = v829;
																		v831 = and_r(v798, v830);
																		v832 = any(&v831);
																		if v832 {
																			'b179: {
																				v838 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v799))) as u64)));
																				v839 = (((v838 as u64)) as *const u32).read_unaligned();
																				v841 = (((v839 as i64)) != (0i64 as i64));
																				if v841 {
																					v844 = (((v838 as u64)) as *const u32).read_unaligned();
																					v847 = bsl_r(v831, eq64(splat64(((v844 as i64)) as u64), v480), splat(if v841 { u32::MAX } else { 0 }));
																					v850 = v847;
																					break 'b179;
																				} else {
																					v850 = splat(if v841 { u32::MAX } else { 0 });
																					break 'b179;
																				}
																			}
																			v851 = v850;
																			v852 = and_r(v831, v851);
																			v853 = bsl_r(v852, splat(v799 as u32), v800);
																			v854 = bic_r(v831, v709);
																			v855 = any(&v854);
																			if v855 {
																				v857 = v799.wrapping_add(1u32);
																				(v798, v799, v800) = (v854, v857, v853);
																				continue 'l140;
																			} else {
																				v803 = v853;
																				break 'b152;
																			}
																		} else {
																			v803 = v800;
																			break 'b152;
																		}
																	} else {
																		v803 = v800;
																		break 'b152;
																	}
																}
																v804 = bic_r(v788, v709);
																v806 = ceq_r(v803, splat(4294967295u32 as u32));
																v807 = and_r(v804, v806);
																v808 = bsl_r(v807, splat(7u32 as u32), v710);
																v809 = orr_r(v709, v807);
																v810 = bic_r(v804, v662);
																v811 = bic_r(v810, v809);
																v813 = orr_r(v711, v712);
																v814 = and_r(v811, v813);
																v815 = bsl_r(v814, splat(5u32 as u32), v808);
																v816 = orr_r(v809, v814);
																v817 = bic_r(v811, v662);
																v818 = bic_r(v817, v816);
																v819 = bsl_r(v818, splat(5u32 as u32), v713);
																v820 = bsl_r(v818, v803, v422);
																(v793, v794, v795, v796) = (v815, v816, v819, v820);
																break 'b141;
															}
														} else {
															(v793, v794, v795, v796) = (v710, v709, v713, v422);
															break 'b141;
														}
													}
													'b155: {
														if v780 {
															v861 = eq64(v476, splat64(v88 as u64));
															v862 = and_r(v779, v861);
															v863 = bic_r(v779, v861);
															v866 = and_r(ceq_r(v685, R([vdupq_n_u32(0); 2])), v711);
															v867 = and_r(v862, v866);
															v868 = bsl_r(v867, splat(4u32 as u32), v793);
															v869 = orr_r(v794, v867);
															v870 = bic_r(v862, v662);
															v871 = bic_r(v870, v869);
															v872 = bic_r(v871, v691);
															v874 = bsl_r(v871, bsl_r(v872, splat(4u32 as u32), splat(1u32 as u32)), v795);
															v876 = ceq_r(v787, splat(4294967295u32 as u32));
															v877 = bic_r(v871, v876);
															v879 = bsl_r(v871, bsl_r(v877, v787, splat(255u32 as u32)), v796);
															v880 = bsl_r(v871, splat(1u32 as u32), splat(0u32 as u32));
															v881 = any(&v863);
															if v881 {
																'b168: {
																	v893 = and_r(v712, v113);
																	v896 = orr_r(v711, and_r(v893, ceq_r(v116, R([vdupq_n_u32(0); 2]))));
																	v897 = v896;
																	v898 = bic_r(v863, v897);
																	v899 = any(&v898);
																	if v899 {
																		'b175: {
																			v902 = v113;
																			v903 = and_r(v898, v902);
																			v904 = any(&v903);
																			if v904 {
																				'b180: {
																					v921 = eq64(v480, v81);
																					v922 = v921;
																					v923 = bic_r(v903, v922);
																					v924 = any(&v923);
																					if v924 {
																						v930 = i966fdab68e2f0fa0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v923, splat64(a0 as u64), v480);
																						v931 = bsl_r(v923, v930, v921);
																						v934 = v931;
																						break 'b180;
																					} else {
																						v934 = v921;
																						break 'b180;
																					}
																				}
																				v935 = bsl_r(v903, v934, v113);
																				v927 = v935;
																				break 'b175;
																			} else {
																				v927 = v113;
																				break 'b175;
																			}
																		}
																		v928 = bsl_r(v898, v927, v896);
																		v907 = v928;
																		break 'b168;
																	} else {
																		v907 = v896;
																		break 'b168;
																	}
																}
																v910 = orr_r(v685, and_r(v907, v423));
																v911 = bic_r(v863, v910);
																v912 = v907;
																v913 = bic_r(v911, v912);
																v916 = bsl_r(v863, bsl_r(v911, bsl_r(v913, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v874);
																v917 = bic_r(v863, v876);
																v919 = bsl_r(v863, bsl_r(v917, v787, splat(255u32 as u32)), v879);
																(v884, v885, v886, v887, v888) = (v869, v916, v919, v880, v868);
																break 'b155;
															} else {
																(v884, v885, v886, v887, v888) = (v869, v874, v879, v880, v868);
																break 'b155;
															}
														} else {
															(v884, v885, v886, v887, v888) = (v794, v795, v796, splat(0u32 as u32), v793);
															break 'b155;
														}
													}
													v889 = bic_r(v714, v662);
													v890 = bic_r(v889, v884);
													v891 = any(&v890);
													if v891 {
														'b178: {
															v937 = ceq_r(v885, splat(1u32 as u32));
															v940 = orr_r(v937, ceq_r(v885, splat(2u32 as u32)));
															v941 = and_r(v890, v940);
															v942 = any(&v941);
															if v942 {
																'b181: {
																	v946 = ceq_r(v787, splat(4294967295u32 as u32));
																	v947 = bic_r(v941, v946);
																	v948 = any(&v947);
																	if v948 {
																		v1004 = ceq_r(v787, splat(2u32 as u32));
																		v1005 = bic_r(v947, v1004);
																		v1007 = ceq_r(v787, splat(3u32 as u32));
																		v1008 = bic_r(v1005, v1007);
																		v1010 = ceq_r(v787, splat(6u32 as u32));
																		v1011 = bic_r(v1008, v1010);
																		v1015 = bsl_r(v947, bsl_r(v1005, bsl_r(v1008, bsl_r(v1011, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1018 = v1015;
																		break 'b181;
																	} else {
																		v1018 = splat(4294967295u32 as u32);
																		break 'b181;
																	}
																}
																'b191: {
																	v1020 = cne_r(v1018, splat(4294967295u32 as u32));
																	v1021 = and_r(v941, v1020);
																	v1022 = any(&v1021);
																	if v1022 {
																		'b195: {
																			v1024 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1026 = i302f67ca48553927(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1021, a0, v73, v77, v1024, v472, cat_w(v1018, R([vdupq_n_u32(0); 2])));
																			v1027 = cne_r(v1026, splat(4294967295u32 as u32));
																			v1028 = v1027;
																			v1029 = and_r(v1021, v1028);
																			v1030 = any(&v1029);
																			if v1030 {
																				v1040 = cat_w(v1026, R([vdupq_n_u32(0); 2]));
																				v1041 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1042 = i5c1dab52247bc681(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1029, splat64(a0 as u64), v73, v1040, v1041);
																				v1044 = bsl_r(v1029, ceq_r(v1042, splat(1u32 as u32)), v1027);
																				v1047 = v1044;
																				break 'b195;
																			} else {
																				v1047 = v1027;
																				break 'b195;
																			}
																		}
																		v1048 = v1047;
																		v1049 = and_r(v1021, v1048);
																		v1050 = any(&v1049);
																		if v1050 {
																			v1052 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1053 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			v1054 = ica753dedf41e0542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1049, splat64(a1 as u64), a4, v664, v1053);
																			v1056 = cne_r(v1054, splat(4294967295u32 as u32));
																			v1057 = and_r(v1049, v1056);
																			v1058 = any(&v1057);
																			if v1058 {
																				'b216: {
																					v1063 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1054, splat(1u32 as u32))));
																					v1066 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1057, v1063), 1);
																					v1068 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v1066.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1069 = clt_r(v1068, splat(6u32 as u32));
																					v1070 = v1069;
																					v1071 = and_r(v1057, v1070);
																					v1072 = any(&v1071);
																					if v1072 {
																						v1076 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v1066.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1078 = ceq_r(v1068, splat(2u32 as u32));
																						v1079 = bic_r(v1071, v1078);
																						v1081 = ceq_r(v1068, splat(3u32 as u32));
																						v1082 = bic_r(v1079, v1081);
																						v1084 = ceq_r(v1068, splat(6u32 as u32));
																						v1085 = bic_r(v1082, v1084);
																						v1090 = bsl_r(v1071, ceq_r(v1076, bsl_r(v1079, bsl_r(v1082, bsl_r(v1085, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1069);
																						v1093 = v1090;
																						break 'b216;
																					} else {
																						v1093 = v1069;
																						break 'b216;
																					}
																				}
																				v1094 = v1093;
																				v1095 = and_r(v1057, v1094);
																				v1096 = bsl_r(v1095, v1066, splat(4294967295u32 as u32));
																				v1033 = v1096;
																				break 'b191;
																			} else {
																				v1033 = splat(4294967295u32 as u32);
																				break 'b191;
																			}
																		} else {
																			v1033 = splat(4294967295u32 as u32);
																			break 'b191;
																		}
																	} else {
																		v1033 = splat(4294967295u32 as u32);
																		break 'b191;
																	}
																}
																'b202: {
																	v1035 = cne_r(v1033, splat(4294967295u32 as u32));
																	v1036 = and_r(v941, v1035);
																	v1037 = bic_r(v941, v1035);
																	v1038 = any(&v1036);
																	if v1038 {
																		v1099 = bsl_r(v1036, and_r(v1033, splat(255u32 as u32)), splat(255u32 as u32));
																		v1102 = v1099;
																		break 'b202;
																	} else {
																		v1102 = splat(255u32 as u32);
																		break 'b202;
																	}
																}
																v1107 = orr_r(ceq_r(and_r(v82, ceq_r(v787, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v685);
																v1108 = and_r(v1037, v1107);
																v1109 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
																v1110 = bsl_r(v1108, v1109, splat(4294967295u32 as u32));
																v1111 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
																v1112 = bsl_r(v1108, v1111, v1102);
																v1113 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
																{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<2> = add_r(v1113, splat(1u32 as u32)); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v1108.0[r], v.0[r], o)); } }
																(v951, v952) = (v1110, v1112);
																break 'b178;
															} else {
																(v951, v952) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b178;
															}
														}
														v954 = add_r(a4, mul_r(splat(4u32 as u32), v664));
														{ let i = words2(v954); stj_u32(v890, v885, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v960 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(1u32 as u32))));
														v962 = add64(splat64(a1 as u64), cat_w(v960, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v960); stj_u32(v890, (lo::<2, 4>(v480)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v967 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(2u32 as u32))));
														{ let i = words2(v967); stj_u32(v890, v482, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v973 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(3u32 as u32))));
														v975 = add64(splat64(a1 as u64), cat_w(v973, R([vdupq_n_u32(0); 2])));
														v977 = orr_r(v886, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v698.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words2(v973); stj_u32(v890, orr_r(v977, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v887.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v983 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(4u32 as u32))));
														v985 = add64(splat64(a1 as u64), cat_w(v983, R([vdupq_n_u32(0); 2])));
														v986 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
														{ let i = words2(v983); stj_u32(v890, (lo::<2, 4>(v986)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v991 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(5u32 as u32))));
														v993 = add64(splat64(a1 as u64), cat_w(v991, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v991); stj_u32(v890, (lo::<2, 4>(v472)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v998 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(6u32 as u32))));
														{ let i = words2(v998); stj_u32(v890, v951, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1117, v1118, v1119) = (v890, 0u32, splat(0u32 as u32));
														'l182: loop {
															'b194: {
																v1120 = any(&v1117);
																if v1120 {
																	v1139 = clt_r(splat(v1118 as u32), v482);
																	v1140 = and_r(v1117, v1139);
																	v1141 = any(&v1140);
																	if v1141 {
																		'b205: {
																			v1144 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																			v1146 = i1a6dfc7f84e1006e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1140, a0, v73, v77, v1144, v472, ((v1118 as i64)));
																			v1147 = cat_w(v1146, R([vdupq_n_u32(0); 2]));
																			v1148 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1149 = i5c1dab52247bc681(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1140, splat64(a0 as u64), v73, v1147, v1148);
																			v1150 = add_r(v664, splat(8u32 as u32));
																			v1152 = add_r(v1150, splat(4u32.wrapping_mul(v1118) as u32));
																			v1154 = add_r(a4, mul_r(splat(4u32 as u32), v1152));
																			v1156 = add64(splat64(a1 as u64), cat_w(v1154, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1154); stj_u32(v1140, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1159 = ceq_r(v1149, splat(1u32 as u32));
																			v1160 = and_r(v1140, v1159);
																			v1161 = any(&v1160);
																			if v1161 {
																				v1164 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1165 = ica753dedf41e0542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1160, splat64(a1 as u64), a4, v1152, v1164);
																				v1166 = cne_r(v1165, splat(4294967295u32 as u32));
																				v1169 = and_r(v1166, cge_r(v1165, v664));
																				v1170 = and_r(v1160, v1169);
																				v1171 = bic_r(v1160, v1169);
																				v1172 = bsl_r(v1170, splat(3u32 as u32), v1149);
																				v1175 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1165, splat(1u32 as u32))));
																				v1177 = add64(splat64(a1 as u64), cat_w(v1175, R([vdupq_n_u32(0); 2])));
																				v1178 = ld_u32(base_on(&v1170, 0u64.wrapping_add((a1 as u64))), ix_on(v1170, v1175), 1);
																				v1179 = bsl_r(v1170, v1178, splat(0u32 as u32));
																				v1180 = any(&v1171);
																				if v1180 {
																					v1223 = v1166;
																					v1224 = and_r(v1171, v1223);
																					v1225 = bic_r(v1171, v1223);
																					v1226 = bsl_r(v1224, splat(2u32 as u32), v1172);
																					v1227 = ld_u32(base_on(&v1224, 0u64.wrapping_add((a1 as u64))), ix_on(v1224, v1175), 1);
																					v1228 = bsl_r(v1224, v1227, v1179);
																					v1229 = any(&v1225);
																					if v1229 {
																						'b217: {
																							v1233 = and_r(v82, cne_r(v787, splat(4294967295u32 as u32)));
																							v1236 = and_r(v1233, splat(if ((v1118 == 0u32)) { u32::MAX } else { 0 }));
																							v1237 = and_r(v1225, v1236);
																							v1238 = bic_r(v1225, v1236);
																							v1239 = any(&v1237);
																							if v1239 {
																								v1242 = bsl_r(v1237, splat(65535u32 as u32), v1228);
																								v1245 = v1242;
																								break 'b217;
																							} else {
																								v1245 = v1228;
																								break 'b217;
																							}
																						}
																						v1246 = any(&v1238);
																						if v1246 {
																							v1249 = ceq_r(v787, splat(4294967295u32 as u32));
																							v1250 = bic_r(v1238, v1249);
																							v1253 = orr_r(v952, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(bsl_r(v1250, v787, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1256 = bsl_r(v1238, orr_r(v1253, splat(v1118.wrapping_shl(16u32 as u32) as u32)), v1245);
																							(v1183, v1184) = (v1226, v1256);
																							break 'b205;
																						} else {
																							(v1183, v1184) = (v1226, v1245);
																							break 'b205;
																						}
																					} else {
																						(v1183, v1184) = (v1226, v1228);
																						break 'b205;
																					}
																				} else {
																					(v1183, v1184) = (v1172, v1179);
																					break 'b205;
																				}
																			} else {
																				(v1183, v1184) = (v1149, splat(0u32 as u32));
																				break 'b205;
																			}
																		}
																		v1185 = ceq_r(v1183, splat(2u32 as u32));
																		v1187 = orr_r(v1185, ceq_r(v1183, splat(4u32 as u32)));
																		v1190 = orr_r(v1187, ceq_r(v1183, splat(5u32 as u32)));
																		v1191 = and_r(v1140, v1190);
																		v1194 = bsl_r(v1191, orr_r(v1119, splat(1u32.wrapping_shl(v1118 as u32) as u32)), v1119);
																		{ let i = words2(v1154); stj_u32(v1140, v1183, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1198 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1152, splat(1u32 as u32))));
																		{ let i = words2(v1198); stj_u32(v1140, v1184, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1204 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1152, splat(2u32 as u32))));
																		v1206 = add64(splat64(a1 as u64), cat_w(v1204, R([vdupq_n_u32(0); 2])));
																		v1207 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1204); stj_u32(v1140, (lo::<2, 4>(v1207)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1212 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1152, splat(3u32 as u32))));
																		v1214 = add64(splat64(a1 as u64), cat_w(v1212, R([vdupq_n_u32(0); 2])));
																		v1215 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																		{ let i = words2(v1212); stj_u32(v1140, (lo::<2, 4>(shr64(v1215, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1220 = bic_r(v1140, v884);
																		v1221 = any(&v1220);
																		if v1221 {
																			v1259 = v1118.wrapping_add(1u32);
																			(v1117, v1118, v1119) = (v1220, v1259, v1194);
																			continue 'l182;
																		} else {
																			v1122 = v1194;
																			break 'b194;
																		}
																	} else {
																		v1122 = v1119;
																		break 'b194;
																	}
																} else {
																	v1122 = v1119;
																	break 'b194;
																}
															}
															v1125 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v664, splat(7u32 as u32))));
															{ let i = words2(v1125); stj_u32(v890, v1122, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1132 = bsl_r(v890, add_r(v664, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v482))), v664);
															v1134 = ne64(v476, splat64(v85 as u64));
															v1135 = and_r(v890, v1134);
															v1136 = bsl_r(v1135, splat(if false { u32::MAX } else { 0 }), v423);
															(v672, v673, v674, v675, v676, v677) = (v884, v1132, v888, v885, v886, v1136);
															break 'b78;
														}
													} else {
														(v672, v673, v674, v675, v676, v677) = (v884, v664, v888, v885, v886, v423);
														break 'b78;
													}
												} else {
													(v672, v673, v674, v675, v676, v677) = (v709, v664, v710, v713, v422, v423);
													break 'b78;
												}
											}
										} else {
											(v672, v673, v674, v675, v676, v677) = (v663, v664, v665, v421, v422, v423);
											break 'b78;
										}
									}
									v678 = bic_r(v434, v672);
									v679 = any(&v678);
									if v679 {
										v1262 = v416.wrapping_add(1u32);
										(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v678, v1262, v459, v673, v672, v674, v675, v676, v677);
										continue 'l23;
									} else {
										(v426, v427, v428) = (v672, v673, v674);
										break 'b35;
									}
								} else {
									(v426, v427, v428) = (v419, v418, v420);
									break 'b35;
								}
							} else {
								(v426, v427, v428) = (v419, v418, v420);
								break 'b35;
							}
						}
						v429 = bic_r(v269, v426);
						v430 = any(&v429);
						if v430 {
							'b52: {
								v1265 = and_r(v429, v148);
								v1266 = any(&v1265);
								if v1266 {
									v1270 = add_r(a4, mul_r(splat(4u32 as u32), v427));
									{ let i = words2(v1270); stj_u32(v1265, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1276 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(1u32 as u32))));
									{ let i = words2(v1276); stj_u32(v1265, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1282 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(2u32 as u32))));
									{ let i = words2(v1282); stj_u32(v1265, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1288 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(3u32 as u32))));
									{ let i = words2(v1288); stj_u32(v1265, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1294 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(4u32 as u32))));
									{ let i = words2(v1294); stj_u32(v1265, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1300 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(5u32 as u32))));
									{ let i = words2(v1300); stj_u32(v1265, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1306 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(6u32 as u32))));
									{ let i = words2(v1306); stj_u32(v1265, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1312 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(7u32 as u32))));
									{ let i = words2(v1312); stj_u32(v1265, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1316 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
									{ let i = words2(v160); stj_u32(v1265, v1316, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1318 = bsl_r(v1265, splat(0u32 as u32), v428);
									v1319 = orr_r(v426, v1265);
									(v1322, v1323) = (v1319, v1318);
									break 'b52;
								} else {
									(v1322, v1323) = (v426, v428);
									break 'b52;
								}
							}
							v1324 = bic_r(v429, v1322);
							v1325 = any(&v1324);
							if v1325 {
								v1328 = add_r(a4, mul_r(splat(4u32 as u32), v427));
								{ let i = words2(v1328); stj_u32(v1324, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1334 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(1u32 as u32))));
								{ let i = words2(v1334); stj_u32(v1324, v132, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1340 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(2u32 as u32))));
								{ let i = words2(v1340); stj_u32(v1324, v118, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1346 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(3u32 as u32))));
								{ let i = words2(v1346); stj_u32(v1324, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1352 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(4u32 as u32))));
								{ let i = words2(v1352); stj_u32(v1324, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1358 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(5u32 as u32))));
								{ let i = words2(v1358); stj_u32(v1324, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1364 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(6u32 as u32))));
								{ let i = words2(v1364); stj_u32(v1324, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1370, v1371, v1372, v1373, v1374) = (v1324, 0u32, v1323, v1322, splat(0u32 as u32));
								'l61: loop {
									'b72: {
										v1375 = any(&v1370);
										if v1375 {
											v1384 = clt_r(splat(v1371 as u32), v118);
											v1385 = and_r(v1370, v1384);
											v1386 = any(&v1385);
											if v1386 {
												'b91: {
													v1390 = i9f2a0f2fd4e28a16(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1385, a0, v73, v77, v117, v117, ((v1371 as i64)));
													v1392 = ceq_r(v1390, splat(4294967295u32 as u32));
													v1393 = and_r(v1385, v1392);
													v1394 = bsl_r(v1393, splat(8u32 as u32), v1372);
													v1395 = orr_r(v1373, v1393);
													v1396 = bic_r(v1385, v1395);
													v1397 = any(&v1396);
													if v1397 {
														'b96: {
															v1400 = cat_w(v1390, R([vdupq_n_u32(0); 2]));
															v1401 = fla((cx.fp as u64).wrapping_add(13824), 8);
															v1402 = i5c1dab52247bc681(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1396, splat64(a0 as u64), v73, v1400, v1401);
															v1403 = add_r(v427, splat(8u32 as u32));
															v1405 = add_r(v1403, splat(4u32.wrapping_mul(v1371) as u32));
															v1407 = ceq_r(v1402, splat(1u32 as u32));
															v1408 = and_r(v1396, v1407);
															v1409 = bic_r(v1396, v1407);
															v1410 = any(&v1408);
															if v1410 {
																v1419 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
																v1420 = ica753dedf41e0542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1408, splat64(a1 as u64), a4, v427, v1419);
																v1422 = ceq_r(v1420, splat(4294967295u32 as u32));
																v1423 = and_r(v1408, v1422);
																v1424 = bsl_r(v1423, splat(6u32 as u32), v1394);
																v1425 = orr_r(v1395, v1423);
																v1426 = bic_r(v1408, v1425);
																v1427 = bsl_r(v1426, splat(2u32 as u32), v1402);
																v1430 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1420, splat(1u32 as u32))));
																v1433 = ld_u32(base_on(&v1426, 0u64.wrapping_add((a1 as u64))), ix_on(v1426, v1430), 1);
																v1434 = bsl_r(v1426, v1433, splat(0u32 as u32));
																(v1437, v1438, v1439, v1440) = (v1427, v1424, v1425, v1434);
																break 'b96;
															} else {
																(v1437, v1438, v1439, v1440) = (v1402, v1394, v1395, splat(0u32 as u32));
																break 'b96;
															}
														}
														v1442 = ceq_r(v1437, splat(6u32 as u32));
														v1443 = and_r(v1409, v1442);
														v1444 = bic_r(v1409, v1442);
														v1445 = bsl_r(v1443, splat(6u32 as u32), v1438);
														v1446 = orr_r(v1439, v1443);
														v1448 = ceq_r(v1437, splat(0u32 as u32));
														v1449 = and_r(v1444, v1448);
														v1450 = bsl_r(v1449, splat(8u32 as u32), v1445);
														v1451 = orr_r(v1446, v1449);
														v1452 = bic_r(v1396, v1451);
														v1453 = any(&v1452);
														if v1453 {
															v1457 = bsl_r(v1452, orr_r(v1374, splat(1u32.wrapping_shl(v1371 as u32) as u32)), v1374);
															v1459 = add_r(a4, mul_r(splat(4u32 as u32), v1405));
															{ let i = words2(v1459); stj_u32(v1452, v1437, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1465 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(1u32 as u32))));
															{ let i = words2(v1465); stj_u32(v1452, v1440, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1471 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(2u32 as u32))));
															v1473 = add64(splat64(a1 as u64), cat_w(v1471, R([vdupq_n_u32(0); 2])));
															v1474 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1471); stj_u32(v1452, (lo::<2, 4>(v1474)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1479 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(3u32 as u32))));
															v1481 = add64(splat64(a1 as u64), cat_w(v1479, R([vdupq_n_u32(0); 2])));
															v1482 = ld64n((cx.fp as u64).wrapping_add(13824) as u64);
															{ let i = words2(v1479); stj_u32(v1452, (lo::<2, 4>(shr64(v1482, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1413, v1414, v1415) = (v1451, v1450, v1457);
															break 'b91;
														} else {
															(v1413, v1414, v1415) = (v1451, v1450, v1374);
															break 'b91;
														}
													} else {
														(v1413, v1414, v1415) = (v1395, v1394, v1374);
														break 'b91;
													}
												}
												v1416 = bic_r(v1385, v1413);
												v1417 = any(&v1416);
												if v1417 {
													v1489 = v1371.wrapping_add(1u32);
													(v1370, v1371, v1372, v1373, v1374) = (v1416, v1489, v1414, v1413, v1415);
													continue 'l61;
												} else {
													(v1377, v1378, v1379) = (v1413, v1415, v1414);
													break 'b72;
												}
											} else {
												(v1377, v1378, v1379) = (v1373, v1374, v1372);
												break 'b72;
											}
										} else {
											(v1377, v1378, v1379) = (v1373, v1374, v1372);
											break 'b72;
										}
									}
									v1380 = bic_r(v1324, v1377);
									v1381 = any(&v1380);
									if v1381 {
										v1494 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v427, splat(7u32 as u32))));
										{ let i = words2(v1494); stj_u32(v1380, v1378, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1498 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
										{ let i = words2(v160); stj_u32(v1380, v1498, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1500 = bsl_r(v1380, splat(0u32 as u32), v1379);
										v97 = v1500;
										break 'b4;
									} else {
										v97 = v1379;
										break 'b4;
									}
								}
							} else {
								v97 = v1323;
								break 'b4;
							}
						} else {
							v97 = v428;
							break 'b4;
						}
					}
				} else {
					v97 = v267;
					break 'b4;
				}
			}
		} else {
			v97 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v97;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ief480455368119d0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v19: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v23 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(add_r(splat(4u32 as u32), mul_r(splat(a5 as u32), v19)), a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (l64(a0)[first(&v43) & 7] as u64);
					v45 = (l64(a1)[first(&v43) & 7] as u64);
					v46 = (l64(a2)[first(&v43) & 7] as u64);
					v47 = (words2(a7)[first(&v43) & 7] as u32);
					v48 = i2a778c0558adeb52(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, v44, v45, v46, a6, v47);
					v49 = bsl_r(v43, splat(v48 as u32), v36);
					v50 = bic_r(v34, v43);
					(v34, v35, v36) = (v50, v43, v49);
					continue 'l3;
				} else {
					v52 = bsl_r(v27, v36, v24);
					v32 = v52;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `enc_rel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ief5120064f7c54f5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v26: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v64: u32;
	'b4: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23) = (v14, 0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v24 = any(&v21);
					if v24 {
						v41 = clt_r(a1, splat(8u32 as u32));
						v42 = bic_r(v21, v41);
						v45 = clt_r(splat(v22 as u32), bsl_r(v42, splat(8u32 as u32), a1));
						v46 = and_r(v21, v45);
						v47 = any(&v46);
						if v47 {
							v50 = v23;
							v51 = bic_r(v46, v50);
							v55 = lda_u8(add64(a0, splat64(((48u32.wrapping_add(v22) as u64)) as u64)), v51);
							v59 = bsl_r(v46, orr_r(v23, ceq_r(v55, a2)), v23);
							v60 = bic_r(v46, v13);
							v61 = any(&v60);
							if v61 {
								v64 = v22.wrapping_add(1u32);
								(v21, v22, v23) = (v60, v64, v59);
								continue 'l3;
							} else {
								v26 = v59;
								break 'b9;
							}
						} else {
							v26 = v23;
							break 'b9;
						}
					} else {
						v26 = v23;
						break 'b9;
					}
				}
				v28 = ceq_r(v26, R([vdupq_n_u32(0); 2]));
				v29 = bic_r(v14, v28);
				v31 = lda_u8(add64(a0, splat64(48u64 as u64)), v29);
				v34 = ceq_r(v31, splat(0u32 as u32));
				v35 = bic_r(v29, v34);
				v38 = bsl_r(v14, bsl_r(v29, bsl_r(v35, splat(0u32 as u32), splat(1u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
				v19 = v38;
				break 'b4;
			}
		} else {
			v19 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `house_hash_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iefd0aeb789bfe2b1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v142 = i480f1dc0de5fde6a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `change_rows_change_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if00551e2cd639f0b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, v58);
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
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v125);
			i3f47e609aef18203(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v69, false, v123, v126, 0u64, a30, a31, a27, a28);
			return ;
		}
	}
}

