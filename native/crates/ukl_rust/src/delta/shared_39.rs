//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_counts`, called.
pub(super) unsafe fn i7aeeb889d8ac299d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v15 = id6f56b96ce42863a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, a4);
			v34 = (((a0.wrapping_add(((v30.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v38 = bsl_r(v18, splat(if ((!((((v34 & 16777216u32)) != 0u32)))) { u32::MAX } else { 0 }), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `wv_px_chain`, called.
pub(super) unsafe fn i7af7547b0a3ef9cb(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v17: u32;
	let mut v28: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v26: u32;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		if ((a1 < v8)) {
			v12 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
			v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v17;
			break 'b3;
		} else {
			v19 = a1.wrapping_sub(v8);
			v21 = (((a0.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
			v26 = (((a0.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v19)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `ic_run_start`, called.
pub(super) unsafe fn i7b4c6bdecf523e3b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v78: R<2>;
	'b5: {
		v7 = k;
		v11 = 0u32;
		v15 = (l64(a0)[first(&v7) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v7, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u32(add64(a0, splat64(12u64 as u64)), v7);
				v24 = lda_u32(add64(a0, splat64(16u64 as u64)), v7);
				v26 = cge_r(a1, v24);
				v27 = and_r(v7, v26);
				v28 = bic_r(v7, v26);
				v29 = any(&v27);
				if v29 {
					v36 = lda_u32(add64(a0, splat64(8u64 as u64)), v27);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat(v11 as u32);
					break 'b6;
				}
			}
			v40 = any(&v28);
			if v40 {
				v42 = i7949e59203c9f5d6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v28, a0);
				v43 = cat_w(a1, R([vdupq_n_u32(0); 2]));
				v44 = cat_w(v22, R([vdupq_n_u32(0); 2]));
				v45 = mul64(v43, v44);
				v47 = ceq_r(v22, splat(0u32 as u32));
				v48 = bic_r(v28, v47);
				v50 = cge_r(v22, splat(64u32 as u32));
				v51 = bic_r(v48, v50);
				v52 = (!0u64);
				v56 = bsl_w(v48, bsl_w(v51, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v44), splat(63))), splat64(1u64 as u64)), splat64(v52 as u64)), splat64(0u64 as u64));
				v58 = lo::<2, 4>(shr64(v45, (6u64 as u32) % 64));
				v60 = lo::<2, 4>(and_r(v45, splat64(63u64 as u64)));
				v61 = mul_r(splat(8u32 as u32), v58);
				v64 = lda_u64(add64(v42, cat_w(v61, R([vdupq_n_u32(0); 2]))), v28);
				v68 = lda_u64(add64(v42, cat_w(add_r(v61, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v28);
				v70 = shrv64(v64, and_r(lo::<2, 4>(cat_w(v60, R([vdupq_n_u32(0); 2]))), splat(63)));
				v71 = shl64(v68, (1u64 as u32) % 64);
				v78 = bsl_r(v28, (lo::<2, 4>(and_r(orr_r(v70, shlv64(v71, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v60), R([vdupq_n_u32(0); 2]))), splat(63)))), v56))), v39);
				v33 = v78;
				break 'b5;
			} else {
				v33 = v39;
				break 'b5;
			}
		} else {
			v31 = ib25f13895849d26e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v15, a1);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `px_hash_row`, called.
pub(super) unsafe fn i7b613d3607ff501f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: u32;
	v1 = k;
	v16 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
	(v18, v19) = (0u32, v16);
	'l1: loop {
		'b4: {
			v23 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v18 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v30 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v24, a0, a1, v18);
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<2, 4>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<2, 4>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
				v43 = v40;
				break 'b4;
			} else {
				v43 = v19;
				break 'b4;
			}
		}
		'b9: {
			v44 = any(&v1);
			if v44 {
				v46 = v18.wrapping_add(1u32);
				if v44 {
					if ((v46 < 16u32)) {
						(v18, v19) = (v46, v43);
						continue 'l1;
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
		return eor_r(v43, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `rr_child`, called.
pub(super) unsafe fn i7b6e6df0c13bd588(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v25: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ifc725ecf8792c46c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v30, a0, v18);
					v39 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = ia17ea73a029a856b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v43, a0, a1, v18);
						v48 = bsl_r(v43, v47, v18);
						(v17, v18, v19, v20) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `consolidate_count`'s chunk of every lane.
pub(super) unsafe fn i7b9fa22ccd49361b(cx: Cx) {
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
	i149e03d0a9b9aede(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `semi_change_semi_items_inner`, called.
pub(super) unsafe fn i7c0804c078eecff2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `wave_filter_scan_inner`, called.
pub(super) unsafe fn i7c456a271fe3e228(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v159: u32;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v197: u32;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v208: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v193: R<2>;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v214: u32;
	let mut v219: u64;
	let mut v220: bool;
	let mut v229: u64;
	let mut v230: bool;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v265: u64;
	let mut v266: u32;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v295: u32;
	let mut v299: R<2>;
	let mut v301: R<4>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v310: bool;
	let mut v327: R<2>;
	let mut v312: u32;
	let mut v316: R<2>;
	let mut v318: R<4>;
	let mut v323: R<2>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146) = (v125, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v147 = any(&v143);
						if v147 {
							v153 = clt_r(v144, splat(v136 as u32));
							v154 = and_r(v143, v153);
							v155 = any(&v154);
							if v155 {
								'b23: {
									v159 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v163 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v159 as u32), v144), splat(3u32 as u32))));
									v166 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v154, v163), 1);
									v169 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v166.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
									v170 = and_r(v154, v169);
									v171 = bic_r(v154, v170);
									v172 = bic_r(v171, v124);
									v173 = any(&v172);
									if v173 {
										v176 = i44c8b7749dbb4dc5(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v172, v131, v134, v144, v140);
										v177 = v176;
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v177);
										v180 = and_r(v166, splat(268435455u32 as u32));
										v182 = bsl_r(v178, add_r(v145, v180), v145);
										v184 = bsl_r(v179, add_r(v146, v180), v146);
										(v187, v188) = (v182, v184);
										break 'b23;
									} else {
										(v187, v188) = (v145, v146);
										break 'b23;
									}
								}
								v189 = bic_r(v154, v124);
								v190 = any(&v189);
								if v190 {
									v193 = bsl_r(v189, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144, v145, v146) = (v189, v193, v187, v188);
									continue 'l13;
								} else {
									(v149, v150) = (v188, v187);
									break 'b18;
								}
							} else {
								(v149, v150) = (v146, v145);
								break 'b18;
							}
						} else {
							(v149, v150) = (v146, v145);
							break 'b18;
						}
					}
					if v126 {
						'b28: {
							v197 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v197 != 0u32)) {
								v208 = 0u32;
								break 'b28;
							} else {
								v203 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v204 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v203);
								v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v208 = v206;
								break 'b28;
							}
						}
						v209 = v76.wrapping_add(28u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v210);
						v213 = (((v211.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v214 = 4u32.wrapping_mul(v139);
						v219 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v214 as u32), add_r(splat(v208 as u32), v149))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
						v220 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v219);
						if ((!v220)) {
							return ;
						} else {
							if v126 {
								v229 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v214 as u32), add_r(splat(v213 as u32), v150))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
								v230 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v229);
								if ((!v230)) {
									return ;
								} else {
									if v126 {
										v237 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v238 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v237);
										i1ff0dbb9c8bae86a(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v238, v136, v140, 5u32);
										v241 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v242 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v241);
										v243 = (((v209 as u64)) as *const u32).read_unaligned();
										v244 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v243);
										v246 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v247 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v246);
										(v250, v251, v252, v253) = (v125, splat(0u32 as u32), splat(v213 as u32), splat(v208 as u32));
										'l37: loop {
											'b42: {
												v254 = any(&v250);
												if v254 {
													v260 = clt_r(v251, splat(v136 as u32));
													v261 = and_r(v250, v260);
													v262 = any(&v261);
													if v262 {
														'b49: {
															v265 = v134.wrapping_add(324u64);
															v266 = (((v265 as u64)) as *const u32).read_unaligned();
															v270 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v266 as u32), v251), splat(3u32 as u32))));
															v273 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v261, v270), 1);
															v276 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v273.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
															v277 = and_r(v261, v276);
															v278 = bic_r(v261, v277);
															v279 = bic_r(v278, v124);
															v280 = any(&v279);
															if v280 {
																'b50: {
																	v283 = i44c8b7749dbb4dc5(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v279, v131, v134, v251, v140);
																	v284 = v283;
																	v285 = and_r(v279, v284);
																	v286 = bic_r(v279, v284);
																	v287 = any(&v285);
																	if v287 {
																		v295 = (((v265 as u64)) as *const u32).read_unaligned();
																		v299 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v295 as u32), v251), splat(3u32 as u32))));
																		v301 = add64(splat64(v134 as u64), cat_w(v299, R([vdupq_n_u32(0); 2])));
																		{ let i = words2(v299); stj_u32(v285, orr_r(splat(1342177280u32 as u32), v252), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v306 = bsl_r(v285, add_r(v252, and_r(v273, splat(268435455u32 as u32))), v252);
																		v309 = v306;
																		break 'b50;
																	} else {
																		v309 = v252;
																		break 'b50;
																	}
																}
																v310 = any(&v286);
																if v310 {
																	v312 = (((v265 as u64)) as *const u32).read_unaligned();
																	v316 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v312 as u32), v251), splat(3u32 as u32))));
																	v318 = add64(splat64(v134 as u64), cat_w(v316, R([vdupq_n_u32(0); 2])));
																	{ let i = words2(v316); stj_u32(v286, orr_r(splat(1342177280u32 as u32), v253), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v323 = bsl_r(v286, add_r(v253, and_r(v273, splat(268435455u32 as u32))), v253);
																	(v290, v291) = (v309, v323);
																	break 'b49;
																} else {
																	(v290, v291) = (v309, v253);
																	break 'b49;
																}
															} else {
																(v290, v291) = (v252, v253);
																break 'b49;
															}
														}
														v292 = bic_r(v261, v124);
														v293 = any(&v292);
														if v293 {
															v327 = bsl_r(v292, add_r(v251, splat(1u32 as u32)), v251);
															(v250, v251, v252, v253) = (v292, v327, v290, v291);
															continue 'l37;
														} else {
															(v256, v257) = (v291, v290);
															break 'b42;
														}
													} else {
														(v256, v257) = (v253, v252);
														break 'b42;
													}
												} else {
													(v256, v257) = (v253, v252);
													break 'b42;
												}
											}
											if v126 {
												(((v242.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v256)[last(&v125)] as u32));
												(((v242.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v257)[last(&v125)] as u32));
												(((v244.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												return ;
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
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
	}
}

/// `wv_xknown`, called.
pub(super) unsafe fn i7c719e0bde3411e5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: bool;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v25 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2))) as u32));
				v26 = add64(a0, splat64(176u64 as u64));
				v27 = lda_u64(v26, v1);
				v28 = cat_w(v25, R([vdupq_n_u32(0); 2]));
				v30 = lda_u32(add64(v27, v28), v1);
				v32 = ceq_r(v30, splat(1u32 as u32));
				v33 = and_r(v1, v32);
				v34 = any(&v33);
				if v34 {
					v40 = i3c8546cf75789a02(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a0, a2);
					v41 = cne_r(v40, splat(4294967295u32 as u32));
					(v44, v45) = (v33, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(if v11 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				v49 = ceq_r(v30, splat(2u32 as u32));
				v50 = v49;
				v51 = and_r(v46, v50);
				v52 = lda_u64(v26, v51);
				v56 = lda_u32(add64(v52, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v51);
				v57 = and_r(v56, splat(255u32 as u32));
				v59 = lda_u32(add64(a0, splat64(264u64 as u64)), v51);
				v62 = and_r(v49, ceq_r(v57, v59));
				v63 = and_r(v46, v62);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v45);
				v65 = orr_r(v44, v63);
				v66 = bic_r(v46, v65);
				v67 = any(&v66);
				if v67 {
					v70 = lda_u64(v26, v66);
					v72 = lda_u32(add64(v70, v28), v66);
					v73 = ceq_r(v72, splat(2u32 as u32));
					v75 = orr_r(v73, ceq_r(v72, splat(4u32 as u32)));
					v78 = bsl_r(v66, orr_r(v75, ceq_r(v72, splat(5u32 as u32))), v64);
					v38 = v78;
					break 'b5;
				} else {
					v38 = v64;
					break 'b5;
				}
			} else {
				v38 = v45;
				break 'b5;
			}
		} else {
			v36 = ide57045d07f6fe7f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `cache_hash`, called.
pub(super) unsafe fn i7c7fe6ff472504e4(cx: Cx, k: R<2>, a0: u32, a1: u32, a2: u64) -> u32 {
	let mut v4: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = (a0 as u64);
	v34 = ((v30 ^ (((a1 as u64)).wrapping_shl(40u64 as u32)))).wrapping_mul(11400714819323198485u64);
	v36 = (v34 ^ v29.wrapping_mul(14029467366897019727u64));
	return (((((v36 ^ v36.wrapping_shr(29u64 as u32))).wrapping_shr(32u64 as u32)) as u32));
}

/// `clif_f16_get`, called.
#[inline(never)]
pub(super) unsafe fn i7ca07c053788e3d6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = ibf19862febecc379(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = ib8dfcadc18c108ab(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = ie1b724098354ba17(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}

/// `blooms_n`, called.
pub(super) unsafe fn i7ca2e0a95151121e(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `tr_spec`, called.
pub(super) unsafe fn i7cd0d5145186c426(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v6: R<2>;
	let mut v12: R<2>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: bool;
	let mut v36: u32;
	let mut v49: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v65: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v108: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v95: u32;
	let mut v71: u32;
	let mut v76: u64;
	let mut v80: u32;
	let mut v83: u32;
	let mut v118: u32;
	let mut v119: u32;
	let mut v120: bool;
	let mut v122: u32;
	let mut v123: bool;
	let mut v87: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v133: bool;
	let mut v149: u32;
	let mut v510: u32;
	let mut v520: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v146: u32;
	let mut v212: R<2>;
	let mut v213: u32;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: bool;
	let mut v531: u32;
	let mut v156: u32;
	let mut v220: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v541: u32;
	let mut v549: u32;
	let mut v201: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v175: u32;
	let mut v233: u32;
	let mut v173: u32;
	let mut v227: u32;
	let mut v228: u32;
	let mut v234: bool;
	let mut v180: u32;
	let mut v231: u32;
	let mut v261: bool;
	let mut v258: bool;
	let mut v242: u32;
	let mut v264: bool;
	let mut v267: bool;
	let mut v251: u32;
	let mut v252: u32;
	let mut v253: bool;
	let mut v312: bool;
	let mut v306: u8;
	let mut v307: u32;
	let mut v309: bool;
	let mut v271: bool;
	let mut v272: u32;
	let mut v278: u8;
	let mut v280: bool;
	let mut v281: u32;
	let mut v326: bool;
	let mut v324: bool;
	let mut v330: bool;
	let mut v333: bool;
	let mut v283: u32;
	let mut v287: bool;
	let mut v314: u32;
	let mut v315: bool;
	let mut v290: bool;
	let mut v293: bool;
	let mut v317: u32;
	let mut v320: u32;
	let mut v322: bool;
	let mut v340: u32;
	let mut v342: bool;
	let mut v345: bool;
	let mut v433: bool;
	let mut v357: bool;
	let mut v354: bool;
	let mut v441: u32;
	let mut v449: u32;
	let mut v360: bool;
	let mut v363: bool;
	let mut v396: bool;
	let mut v459: u32;
	let mut v460: u32;
	let mut v347: u32;
	let mut v348: u32;
	let mut v349: bool;
	let mut v406: u8;
	let mut v407: u32;
	let mut v409: bool;
	let mut v412: u32;
	let mut v472: u32;
	let mut v499: u64;
	let mut v367: bool;
	let mut v368: u32;
	let mut v375: u8;
	let mut v377: bool;
	let mut v378: u32;
	let mut v415: bool;
	let mut v478: u64;
	let mut v481: u32;
	let mut v506: u32;
	let mut v419: bool;
	let mut v422: bool;
	let mut v484: u32;
	let mut v380: u32;
	let mut v384: bool;
	let mut v387: bool;
	let mut v390: bool;
	v6 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v23 = false;
	v26 = 0u32;
	'l1: loop {
		'b6: {
			v27 = (v26 as u64);
			v28 = a3.wrapping_add(v27);
			v30 = (((a0.wrapping_add(v27) as u64)) as *const u32).read_unaligned();
			(((v28 as u64)) as *mut u32).write_unaligned(v30);
			v32 = any(&v6);
			if v32 {
				v36 = v26.wrapping_add(4u32);
				if v32 {
					if ((v36 < 128u32)) {
						v26 = v36;
						continue 'l1;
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
		'b11: {
			if ((a2 == 0u32)) {
				v49 = true;
				break 'b11;
			} else {
				'b15: {
					v46 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v46)) {
						(v51, v52) = (0u32, 0u32);
						'l14: loop {
							'b20: {
								v54 = 64u32.wrapping_add(v51.wrapping_mul(16u32));
								v57 = (((a0.wrapping_add(((v54 as u64))) as u64)) as *const u32).read_unaligned();
								if ((((v57 & 1u32)) != 0u32)) {
									v65 = v52;
									break 'b20;
								} else {
									if v32 {
										'b33: {
											if v32 {
												v71 = 0u32;
												'l32: loop {
													v76 = a3.wrapping_add(((64u32.wrapping_add(v52.wrapping_mul(16u32)).wrapping_add(v71) as u64)));
													v80 = (((a0.wrapping_add(((v54.wrapping_add(v71) as u64))) as u64)) as *const u32).read_unaligned();
													(((v76 as u64)) as *mut u32).write_unaligned(v80);
													if v32 {
														v87 = v71.wrapping_add(4u32);
														if v32 {
															if ((v87 < 16u32)) {
																v71 = v87;
																continue 'l32;
															} else {
																break 'b33;
															}
														} else {
															break 'b33;
														}
													} else {
														break 'b33;
													}
												}
											} else {
												break 'b33;
											}
										}
										v83 = v52.wrapping_add(1u32);
										v65 = v83;
										break 'b20;
									} else {
										v65 = v52;
										break 'b20;
									}
								}
							}
							if v32 {
								v95 = v51.wrapping_add(1u32);
								if v32 {
									if ((v95 < v46)) {
										(v51, v52) = (v95, v65);
										continue 'l14;
									} else {
										v61 = v65;
										break 'b15;
									}
								} else {
									v61 = v65;
									break 'b15;
								}
							} else {
								v61 = v65;
								break 'b15;
							}
						}
					} else {
						v61 = 0u32;
						break 'b15;
					}
				}
				if v32 {
					'b29: {
						v104 = (((a1.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
						v106 = (((a1.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
						v108 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v110 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v110 != 0u32)) {
							v116 = 1u32;
							break 'b29;
						} else {
							v116 = 0u32;
							break 'b29;
						}
					}
					'b41: {
						if v32 {
							(v118, v119, v120) = (16u32, v61, true);
							'l40: loop {
								'b51: {
									if v32 {
										(v127, v128, v129, v130, v131, v132) = (v6, v12, 0u32, 0u32, v119, v120);
										'l50: loop {
											'b63: {
												v133 = any(&v127);
												if v133 {
													if ((0u32 < v106)) {
														(v140, v141) = (0u32, 4294967295u32);
														'l67: loop {
															'b81: {
																v143 = v104.wrapping_add(8u32.wrapping_mul(v140));
																v146 = (((a1.wrapping_add(((v143 as u64))) as u64)) as *const u32).read_unaligned();
																if ((v146 != a2)) {
																	v156 = v141;
																	break 'b81;
																} else {
																	if v133 {
																		'b105: {
																			v163 = (((a1.wrapping_add(((v143.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v164 = v163.wrapping_shr(16u32 as u32);
																			if v133 {
																				(v169, v170) = (0u32, 0u32);
																				'l104: loop {
																					v173 = v170.wrapping_add(((v164.wrapping_shr(v169 as u32) & 1u32)));
																					if v133 {
																						v180 = v169.wrapping_add(1u32);
																						if v133 {
																							if ((v180 < 32u32)) {
																								(v169, v170) = (v180, v173);
																								continue 'l104;
																							} else {
																								v175 = v173;
																								break 'b105;
																							}
																						} else {
																							v175 = v173;
																							break 'b105;
																						}
																					} else {
																						v175 = v173;
																						break 'b105;
																					}
																				}
																			} else {
																				v175 = 0u32;
																				break 'b105;
																			}
																		}
																		if ((v175 == v118)) {
																			'b133: {
																				if ((v129 == 0u32)) {
																					break 'b133;
																				} else {
																					if ((v164 > v130)) {
																						break 'b133;
																					} else {
																						v156 = v141;
																						break 'b81;
																					}
																				}
																			}
																			if ((v141 == 4294967295u32)) {
																				v156 = v164;
																				break 'b81;
																			} else {
																				if ((v164 < v141)) {
																					v156 = v164;
																					break 'b81;
																				} else {
																					v156 = v141;
																					break 'b81;
																				}
																			}
																		} else {
																			v156 = v141;
																			break 'b81;
																		}
																	} else {
																		v156 = v141;
																		break 'b81;
																	}
																}
															}
															if v133 {
																v201 = v140.wrapping_add(1u32);
																if v133 {
																	if ((v201 < v106)) {
																		(v140, v141) = (v201, v156);
																		continue 'l67;
																	} else {
																		v149 = v156;
																		break 'b63;
																	}
																} else {
																	v149 = v156;
																	break 'b63;
																}
															} else {
																v149 = v156;
																break 'b63;
															}
														}
													} else {
														v149 = 4294967295u32;
														break 'b63;
													}
												} else {
													v149 = 4294967295u32;
													break 'b63;
												}
											}
											'b78: {
												if v133 {
													if ((v149 == 4294967295u32)) {
														v220 = orr_r(v128, v127);
														(v212, v213, v214, v215, v216) = (v220, v129, v130, v131, v132);
														break 'b78;
													} else {
														if v133 {
															'b108: {
																v223 = if any(&v127) { 1u32 } else { v129 };
																v224 = if any(&v127) { v149 } else { v130 };
																if v133 {
																	if ((0u32.wrapping_add(v116) < v108)) {
																		(v227, v228) = (0u32, v116);
																		'l119: loop {
																			v231 = v228.wrapping_add(((v149.wrapping_shr(v227 as u32) & 1u32)));
																			if v133 {
																				v242 = v227.wrapping_add(1u32);
																				if v133 {
																					if ((v242.wrapping_add(v116) < v108)) {
																						(v227, v228) = (v242, v231);
																						continue 'l119;
																					} else {
																						v233 = v231;
																						break 'b108;
																					}
																				} else {
																					v233 = v231;
																					break 'b108;
																				}
																			} else {
																				v233 = v231;
																				break 'b108;
																			}
																		}
																	} else {
																		v233 = v116;
																		break 'b108;
																	}
																} else {
																	v233 = v116;
																	break 'b108;
																}
															}
															'b130: {
																v234 = (v233 <= v108);
																if v133 {
																	'b138: {
																		v261 = (0u32.wrapping_add(v116) < v108);
																		if v261 {
																			v264 = if any(&v127) { v234 } else { v261 };
																			v267 = v264;
																			break 'b138;
																		} else {
																			v267 = v261;
																			break 'b138;
																		}
																	}
																	if v267 {
																		(v251, v252, v253) = (0u32, 0u32, v234);
																		'l151: loop {
																			'b159: {
																				if ((((v149.wrapping_shr(v251 as u32) & 1u32)) == 0u32)) {
																					(v271, v272) = (v253, v252);
																					break 'b159;
																				} else {
																					v278 = (((a3.wrapping_add(((48u32.wrapping_add(v252) as u64))) as u64)) as *const u8).read_unaligned();
																					v280 = (((v278 as u32)) == v251);
																					v281 = v252.wrapping_add(1u32);
																					(v271, v272) = (v280, v281);
																					break 'b159;
																				}
																			}
																			if v133 {
																				v283 = v251.wrapping_add(1u32);
																				if v133 {
																					'b179: {
																						v287 = (v283.wrapping_add(v116) < v108);
																						if v287 {
																							v290 = if any(&v127) { v271 } else { v287 };
																							v293 = v290;
																							break 'b179;
																						} else {
																							v293 = v287;
																							break 'b179;
																						}
																					}
																					if v293 {
																						(v251, v252, v253) = (v283, v272, v271);
																						continue 'l151;
																					} else {
																						v258 = v271;
																						break 'b130;
																					}
																				} else {
																					v258 = v271;
																					break 'b130;
																				}
																			} else {
																				v258 = v271;
																				break 'b130;
																			}
																		}
																	} else {
																		v258 = v234;
																		break 'b130;
																	}
																} else {
																	v258 = v234;
																	break 'b130;
																}
															}
															if v133 {
																'b154: {
																	if v258 {
																		if ((v116 != 0u32)) {
																			v306 = (((a3.wrapping_add(((48u32.wrapping_add(v233).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																			v307 = (v306 as u32);
																			v309 = (v307 == v108.wrapping_sub(1u32));
																			v312 = v309;
																			break 'b154;
																		} else {
																			v312 = v258;
																			break 'b154;
																		}
																	} else {
																		v312 = v258;
																		break 'b154;
																	}
																}
																'b162: {
																	if v133 {
																		'b165: {
																			v326 = (0u32 < v131);
																			if v326 {
																				v330 = if any(&v127) { ((!v312)) } else { v326 };
																				v333 = v330;
																				break 'b165;
																			} else {
																				v333 = v326;
																				break 'b165;
																			}
																		}
																		if v333 {
																			(v314, v315) = (0u32, v312);
																			'l176: loop {
																				'b186: {
																					v317 = 64u32.wrapping_add(v314.wrapping_mul(16u32));
																					v320 = (((a3.wrapping_add(((v317 as u64))) as u64)) as *const u32).read_unaligned();
																					v322 = (((v320 & 1u32)) != 0u32);
																					if v322 {
																						v340 = (((a3.wrapping_add(((v317.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v342 = if any(&v127) { ((v340 >= v233)) } else { v322 };
																						v345 = v342;
																						break 'b186;
																					} else {
																						v345 = v322;
																						break 'b186;
																					}
																				}
																				'b196: {
																					if v133 {
																						'b199: {
																							v357 = (0u32.wrapping_add(v116) < v108);
																							if v357 {
																								v360 = if any(&v127) { v345 } else { v357 };
																								v363 = v360;
																								break 'b199;
																							} else {
																								v363 = v357;
																								break 'b199;
																							}
																						}
																						if v363 {
																							(v347, v348, v349) = (0u32, 0u32, v345);
																							'l213: loop {
																								'b230: {
																									if ((((v149.wrapping_shr(v347 as u32) & 1u32)) == 0u32)) {
																										(v367, v368) = (v349, v348);
																										break 'b230;
																									} else {
																										v375 = (((a3.wrapping_add(((v317.wrapping_add(8u32).wrapping_add(v348) as u64))) as u64)) as *const u8).read_unaligned();
																										v377 = (((v375 as u32)) == v347);
																										v378 = v348.wrapping_add(1u32);
																										(v367, v368) = (v377, v378);
																										break 'b230;
																									}
																								}
																								if v133 {
																									v380 = v347.wrapping_add(1u32);
																									if v133 {
																										'b248: {
																											v384 = (v380.wrapping_add(v116) < v108);
																											if v384 {
																												v387 = if any(&v127) { v367 } else { v384 };
																												v390 = v387;
																												break 'b248;
																											} else {
																												v390 = v384;
																												break 'b248;
																											}
																										}
																										if v390 {
																											(v347, v348, v349) = (v380, v368, v367);
																											continue 'l213;
																										} else {
																											v354 = v367;
																											break 'b196;
																										}
																									} else {
																										v354 = v367;
																										break 'b196;
																									}
																								} else {
																									v354 = v367;
																									break 'b196;
																								}
																							}
																						} else {
																							v354 = v345;
																							break 'b196;
																						}
																					} else {
																						v354 = v345;
																						break 'b196;
																					}
																				}
																				'b209: {
																					if v133 {
																						if v354 {
																							if ((v116 != 0u32)) {
																								v406 = (((a3.wrapping_add(((v317.wrapping_add(8u32).wrapping_add(v233).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																								v407 = (v406 as u32);
																								v409 = (v407 == v108.wrapping_sub(1u32));
																								v396 = v409;
																								break 'b209;
																							} else {
																								v396 = v354;
																								break 'b209;
																							}
																						} else {
																							v396 = v354;
																							break 'b209;
																						}
																					} else {
																						v396 = v315;
																						break 'b209;
																					}
																				}
																				if v133 {
																					v412 = v314.wrapping_add(1u32);
																					if v133 {
																						'b237: {
																							v415 = (v412 < v131);
																							if v415 {
																								v419 = if any(&v127) { ((!v396)) } else { v415 };
																								v422 = v419;
																								break 'b237;
																							} else {
																								v422 = v415;
																								break 'b237;
																							}
																						}
																						if v422 {
																							(v314, v315) = (v412, v396);
																							continue 'l176;
																						} else {
																							v324 = v396;
																							break 'b162;
																						}
																					} else {
																						v324 = v396;
																						break 'b162;
																					}
																				} else {
																					v324 = v396;
																					break 'b162;
																				}
																			}
																		} else {
																			v324 = v312;
																			break 'b162;
																		}
																	} else {
																		v324 = v312;
																		break 'b162;
																	}
																}
																if v133 {
																	if v324 {
																		(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																		break 'b78;
																	} else {
																		if v133 {
																			'b187: {
																				if ((v131 == 4u32)) {
																					break 'b187;
																				} else {
																					if ((v233 > 8u32)) {
																						break 'b187;
																					} else {
																						if v133 {
																							'b204: {
																								v441 = 64u32.wrapping_add(v131.wrapping_mul(16u32));
																								(((a3.wrapping_add(((v441 as u64))) as u64)) as *mut u32).write_unaligned(1u32);
																								(((a3.wrapping_add(((v441.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v233);
																								v449 = v441.wrapping_add(8u32);
																								(((a3.wrapping_add(((v449 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								(((a3.wrapping_add(((v441.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								if v133 {
																									if ((0u32.wrapping_add(v116) < v108)) {
																										(v459, v460) = (0u32, 0u32);
																										'l210: loop {
																											'b226: {
																												if ((((v149.wrapping_shr(v459 as u32) & 1u32)) == 0u32)) {
																													v472 = v460;
																													break 'b226;
																												} else {
																													if v133 {
																														v478 = a3.wrapping_add(((v449.wrapping_add(v460) as u64)));
																														(((v478 as u64)) as *mut u8).write_unaligned(((v459 as u8)));
																														v481 = v460.wrapping_add(1u32);
																														v472 = v481;
																														break 'b226;
																													} else {
																														v472 = v460;
																														break 'b226;
																													}
																												}
																											}
																											if v133 {
																												v484 = v459.wrapping_add(1u32);
																												if v133 {
																													if ((v484.wrapping_add(v116) < v108)) {
																														(v459, v460) = (v484, v472);
																														continue 'l210;
																													} else {
																														break 'b204;
																													}
																												} else {
																													break 'b204;
																												}
																											} else {
																												break 'b204;
																											}
																										}
																									} else {
																										break 'b204;
																									}
																								} else {
																									break 'b204;
																								}
																							}
																							if v133 {
																								'b229: {
																									if ((v116 != 0u32)) {
																										v499 = a3.wrapping_add(((v449.wrapping_add(v233).wrapping_sub(1u32) as u64)));
																										(((v499 as u64)) as *mut u8).write_unaligned(((v108.wrapping_sub(1u32) as u8)));
																										break 'b229;
																									} else {
																										break 'b229;
																									}
																								}
																								v506 = if any(&v127) { v131.wrapping_add(1u32) } else { v131 };
																								(v212, v213, v214, v215, v216) = (v128, v223, v224, v506, v132);
																								break 'b78;
																							} else {
																								(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																								break 'b78;
																							}
																						} else {
																							(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																							break 'b78;
																						}
																					}
																				}
																			}
																			v433 = if any(&v127) { false } else { v132 };
																			(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v433);
																			break 'b78;
																		} else {
																			(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																			break 'b78;
																		}
																	}
																} else {
																	(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																	break 'b78;
																}
															} else {
																(v212, v213, v214, v215, v216) = (v128, v223, v224, v131, v132);
																break 'b78;
															}
														} else {
															(v212, v213, v214, v215, v216) = (v128, v129, v130, v131, v132);
															break 'b78;
														}
													}
												} else {
													(v212, v213, v214, v215, v216) = (v128, v129, v130, v131, v132);
													break 'b78;
												}
											}
											v217 = bic_r(v127, v212);
											v218 = any(&v217);
											if v218 {
												(v127, v128, v129, v130, v131, v132) = (v217, v212, v213, v214, v215, v216);
												continue 'l50;
											} else {
												(v135, v136) = (v215, v216);
												break 'b51;
											}
										}
									} else {
										(v135, v136) = (v119, v120);
										break 'b51;
									}
								}
								if v32 {
									v510 = v118.wrapping_sub(1u32);
									if v32 {
										if ((v510 >= 1u32)) {
											(v118, v119, v120) = (v510, v135, v136);
											continue 'l40;
										} else {
											(v122, v123) = (v135, v136);
											break 'b41;
										}
									} else {
										(v122, v123) = (v135, v136);
										break 'b41;
									}
								} else {
									(v122, v123) = (v135, v136);
									break 'b41;
								}
							}
						} else {
							(v122, v123) = (v61, true);
							break 'b41;
						}
					}
					if v32 {
						'b60: {
							if v32 {
								if ((v122 < 4u32)) {
									v520 = v122;
									'l66: loop {
										'b80: {
											if v32 {
												v531 = 0u32;
												'l79: loop {
													(((a3.wrapping_add(((64u32.wrapping_add(v520.wrapping_mul(16u32)).wrapping_add(v531) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													if v32 {
														v541 = v531.wrapping_add(4u32);
														if v32 {
															if ((v541 < 16u32)) {
																v531 = v541;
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
										if v32 {
											v549 = v520.wrapping_add(1u32);
											if v32 {
												if ((v549 < 4u32)) {
													v520 = v549;
													continue 'l66;
												} else {
													break 'b60;
												}
											} else {
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
								} else {
									break 'b60;
								}
							} else {
								break 'b60;
							}
						}
						(((a3.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v122);
						v49 = v123;
						break 'b11;
					} else {
						v49 = v23;
						break 'b11;
					}
				} else {
					v49 = v23;
					break 'b11;
				}
			}
		}
		return v49;
	}
}

/// `drop_parts_header_items`'s chunk of every lane.
pub(super) unsafe fn i7cd2c2b9f82d8491(cx: Cx) {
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
	i84141328a978a57c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_kills`, called.
pub(super) unsafe fn i7d9db24d6777b818(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v41: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v60: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v64: R<2>;
	let mut v79: R<4>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v87: R<2>;
	'b4: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = idf9ae4509ea82507(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		v24 = ceq_r(v22, splat(4294967295u32 as u32));
		v25 = and_r(v3, v24);
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = i3d4217c1ccc96c88(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v26, v19, 0u32, v22, 5u32, 0u64);
			v34 = add_r(splat(v30 as u32), (lo::<2, 4>(v31)));
			v35 = i3d4217c1ccc96c88(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v26, v19, 0u32, v22, 3u32, 0u64);
			v38 = add_r(v34, (lo::<2, 4>(v35)));
			(v43, v44, v45) = (v26, v34, v38);
			'l3: loop {
				'b9: {
					v46 = any(&v43);
					if v46 {
						v54 = clt_r(v44, v45);
						v55 = and_r(v43, v54);
						v56 = any(&v55);
						if v56 {
							'b14: {
								v60 = R(core::array::from_fn(|r| vshlq_u32(add_r(v44, v45).0[r], vdupq_n_s32(-1))));
								if ((v21 != 0u64)) {
									{ let b = bits(&v55); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v67 = i3d4217c1ccc96c88(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v55, v17, 0u32, v60, 1u32, 0u64);
							v71 = clt_r((lo::<2, 4>(v67)), a2);
							v72 = and_r(v55, v71);
							v73 = bic_r(v55, v71);
							v75 = bsl_r(v72, add_r(v60, splat(1u32 as u32)), v44);
							v76 = bsl_r(v73, v60, v45);
							v77 = bic_r(v55, v25);
							(v43, v44, v45) = (v77, v75, v76);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v48 = clt_r(v44, v38);
					v49 = v48;
					v50 = and_r(v26, v49);
					v51 = any(&v50);
					if v51 {
						v79 = i3d4217c1ccc96c88(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v50, v17, 0u32, v44, 1u32, 0u64);
						v83 = bsl_r(v50, ceq_r((lo::<2, 4>(v79)), a2), v48);
						v86 = v83;
						break 'b15;
					} else {
						v86 = v48;
						break 'b15;
					}
				}
				v87 = bsl_r(v26, v86, splat(if false { u32::MAX } else { 0 }));
				v41 = v87;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `keys_of`, called.
pub(super) unsafe fn i7dc046e9cabfa69d(cx: Cx, k: R<2>, a0: R<4>) {
	let mut v4: R<2>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v34: R<2>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v72: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v77: bool;
	let mut v132: bool;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v79: R<2>;
	let mut v121: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v172: bool;
	let mut v104: R<2>;
	let mut v107: R<4>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v159: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v117: R<2>;
	let mut v167: R<2>;
	let mut v183: R<4>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v174: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v203: R<4>;
	let mut v204: R<2>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v213: R<4>;
	let mut v214: u32;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v229: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v224: R<2>;
	let mut v251: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v231: R<4>;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v242: R<4>;
	let mut v260: R<4>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v279: R<2>;
	v4 = k;
	v19 = fla((cx.fp as u64).wrapping_add(6912), 216);
	{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v21 = add64(a0, splat64(184u64 as u64));
	v22 = lda_u64(v21, v4);
	v24 = lda_u32(add64(v22, splat64(0u64 as u64)), v4);
	v25 = lda_u64(v21, v4);
	v27 = lda_u32(add64(v25, splat64(24u64 as u64)), v4);
	(v29, v30, v31) = (v4, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v43 = clt_r(v30, v27);
				v44 = and_r(v29, v43);
				v45 = any(&v44);
				if v45 {
					'b12: {
						v48 = lda_u64(v21, v44);
						v53 = lda_u32(add64(v48, cat_w(add_r(splat(64u32 as u32), mul_r(v30, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v44);
						v55 = cne_r(v53, splat(8u32 as u32));
						v56 = and_r(v44, v55);
						v57 = bic_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							v61 = lda_u64(v21, v57);
							v62 = add64(v19, splat64(56u64 as u64));
							v63 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
							v66 = add64(v62, mul64(cat_w(v63, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
							v67 = (words2(v30)[first(&v57) & 7] as u32);
							v68 = ibef3bcf4adabb2c5(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v57, v61, v67, v66);
							v69 = ceq_r(v68, v24);
							(v74, v75, v76) = (v57, splat(0u32 as u32), v69);
							'l11: loop {
								'b24: {
									v77 = any(&v74);
									if v77 {
										v99 = and_r(clt_r(v75, v68), v76);
										v100 = and_r(v74, v99);
										v101 = any(&v100);
										if v101 {
											v104 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
											v107 = add64(v62, mul64(cat_w(v104, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
											v111 = lda_u32(add64(v107, mul64(cat_w(v75, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v100);
											v113 = bsl_r(v100, ceq_r(v111, v75), v76);
											if v101 {
												v117 = bsl_r(v100, add_r(v75, splat(1u32 as u32)), v75);
												(v74, v75, v76) = (v100, v117, v113);
												continue 'l11;
											} else {
												v79 = v113;
												break 'b24;
											}
										} else {
											v79 = v76;
											break 'b24;
										}
									} else {
										v79 = v76;
										break 'b24;
									}
								}
								v81 = bsl_r(v57, orr_r(v31, v79), v31);
								v82 = add64(v19, splat64(36u64 as u64));
								v83 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v82, mul64(cat_w(v83, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v57, splat(8u32 as u32));
								v88 = add64(v19, splat64(16u64 as u64));
								v89 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								{ let i = words2(iota(0)); stj_u32(v57, add_r(v89, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v88, mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v57, v68);
								v72 = v81;
								break 'b12;
							}
						} else {
							v72 = v31;
							break 'b12;
						}
					}
					if v45 {
						v121 = bsl_r(v44, add_r(v30, splat(1u32 as u32)), v30);
						(v29, v30, v31) = (v44, v121, v72);
						continue 'l1;
					} else {
						v34 = v72;
						break 'b6;
					}
				} else {
					v34 = v31;
					break 'b6;
				}
			} else {
				v34 = v31;
				break 'b6;
			}
		}
		'b14: {
			v35 = cle_r(v24, splat(8u32 as u32));
			v38 = and_r(v35, ceq_r(v34, R([vdupq_n_u32(0); 2])));
			v39 = and_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v130, v131) = (v39, splat(0u32 as u32));
				'l13: loop {
					'b27: {
						v132 = any(&v130);
						if v132 {
							v150 = clt_r(v131, v24);
							v151 = and_r(v130, v150);
							v152 = any(&v151);
							if v152 {
								v155 = add64(v19, splat64(56u64 as u64));
								v156 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v159 = add64(v155, mul64(cat_w(v156, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
								sta_u32(add64(v159, mul64(cat_w(v131, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v151, v131);
								if v152 {
									v167 = bsl_r(v151, add_r(v131, splat(1u32 as u32)), v131);
									(v130, v131) = (v151, v167);
									continue 'l13;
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
					v134 = add64(v19, splat64(36u64 as u64));
					v135 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
					sta_u32(add64(v134, mul64(cat_w(v135, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v39, splat(8u32 as u32));
					v140 = add64(v19, splat64(16u64 as u64));
					v141 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
					{ let i = words2(iota(0)); stj_u32(v39, add_r(v141, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v140, mul64(cat_w(v141, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v39, v24);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v126 = fla((cx.fp as u64).wrapping_add(6916), 216);
		v127 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
		{ let i = words2(iota(0)); stj_u32(v4, v127, |j| (((cx.fp as u64).wrapping_add(6916)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		(v170, v171) = (v4, splat(0u32 as u32));
		'l21: loop {
			'b36: {
				v172 = any(&v170);
				if v172 {
					v178 = clt_r(v171, v27);
					v179 = and_r(v170, v178);
					v180 = any(&v179);
					if v180 {
						'b40: {
							v183 = lda_u64(v21, v179);
							v188 = lda_u32(add64(v183, cat_w(add_r(splat(64u32 as u32), mul_r(v171, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v179);
							v191 = ceq_r(and_r(v188, splat(1u32 as u32)), splat(0u32 as u32));
							v192 = and_r(v179, v191);
							v193 = bic_r(v179, v192);
							v194 = any(&v193);
							if v194 {
								v197 = add64(v19, splat64(36u64 as u64));
								v198 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v197, mul64(cat_w(v198, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v193, v188);
								v203 = add64(v19, splat64(16u64 as u64));
								v204 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v207 = add64(v203, mul64(cat_w(v204, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								v208 = lda_u64(v21, v193);
								v209 = add64(v19, splat64(56u64 as u64));
								v210 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v213 = add64(v209, mul64(cat_w(v210, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
								v214 = (words2(v171)[first(&v193) & 7] as u32);
								v215 = ibef3bcf4adabb2c5(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v193, v208, v214, v213);
								sta_u32(v207, v193, v215);
								v217 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								{ let i = words2(iota(0)); stj_u32(v193, add_r(v217, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v180 {
							v224 = bsl_r(v179, add_r(v171, splat(1u32 as u32)), v171);
							(v170, v171) = (v179, v224);
							continue 'l21;
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v174 = fla((cx.fp as u64).wrapping_add(6924), 216);
			{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			(v227, v228) = (v4, splat(0u32 as u32));
			'l39: loop {
				'b47: {
					v229 = any(&v227);
					if v229 {
						v246 = clt_r(v228, v27);
						v247 = and_r(v227, v246);
						v248 = any(&v247);
						if v248 {
							'b50: {
								v251 = lda_u64(v21, v247);
								v253 = lda_u32(add64(v251, splat64(12u64 as u64)), v247);
								v254 = cne_r(v253, splat(0u32 as u32));
								v255 = v254;
								v256 = and_r(v247, v255);
								v257 = any(&v256);
								if v257 {
									v260 = lda_u64(v21, v256);
									v265 = lda_u32(add64(v260, cat_w(add_r(splat(64u32 as u32), mul_r(v228, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v256);
									v267 = bsl_r(v256, ceq_r(v265, splat(32u32 as u32)), v254);
									v270 = v267;
									break 'b50;
								} else {
									v270 = v254;
									break 'b50;
								}
							}
							v271 = v270;
							v272 = bic_r(v247, v271);
							v273 = bsl_r(v272, splat(0u32 as u32), splat(1u32 as u32));
							v274 = ld_u32(((cx.fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
							{ let i = words2(iota(0)); stj_u32(v247, add_r(v274, v273), |j| (((cx.fp as u64).wrapping_add(6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v248 {
								v279 = bsl_r(v247, add_r(v228, splat(1u32 as u32)), v228);
								(v227, v228) = (v247, v279);
								continue 'l39;
							} else {
								break 'b47;
							}
						} else {
							break 'b47;
						}
					} else {
						break 'b47;
					}
				}
				v231 = fla((cx.fp as u64).wrapping_add(6920), 216);
				v232 = ld_u32(((cx.fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
				v233 = lda_u64(v21, v4);
				v235 = lda_u32(add64(v233, splat64(12u64 as u64)), v4);
				v237 = ceq_r(v235, splat(3u32 as u32));
				v238 = bic_r(v4, v237);
				{ let i = words2(iota(0)); stj_u32(v4, add_r(v232, bsl_r(v238, splat(0u32 as u32), v24)), |j| (((cx.fp as u64).wrapping_add(6920)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				v242 = fla((cx.fp as u64).wrapping_add(15872), 216);
				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(6912), &v4, 216);
				return ;
			}
		}
	}
}

/// `merge_xpasses_again`'s chunk of every lane.
pub(super) unsafe fn i7dd3378730f0f94d(cx: Cx) {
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
	i2e6485fba5d13f6f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_tape_number`, called.
pub(super) unsafe fn i7e044f5b4ab15ea7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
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
					v41 = i814d65b080dc7590(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = ia7b828af938f8412(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i1b0f243b8017be69(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `clif_f17_length`, called.
pub(super) unsafe fn i7e3ba5694d191d2b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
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
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v30: R<2>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i56e7040f14f4d86d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
			v26 = lo::<2, 4>(shr64(v24, (32u64 as u32) % 64));
			v28 = i74c410f0fa8ff9eb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v26, (lo::<2, 4>(v24)), 2u32, 3u32, a3);
			v32 = v28;
			break 'b3;
		} else {
			v30 = i57ab55579344ceab(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, v17, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `rl_head`, called.
pub(super) unsafe fn i7e4d62c3db61ef72(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v79: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					if ((a3 > (0i64 as i32))) {
						v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v69 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v66), 1);
						v79 = v69;
						break 'b14;
					} else {
						v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v77 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v57, v74), 1);
						v79 = v77;
						break 'b14;
					}
				}
				v80 = bsl_r(v57, v79, v56);
				v42 = v80;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `clif_col_get`, called.
#[inline(never)]
pub(super) unsafe fn i7e52299cf35ec557(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v60: u64;
	let mut v69: u64;
	let mut v79: u64;
	let mut v73: u32;
	let mut v74: u32;
	let mut v83: u32;
	let mut v84: u64;
	let mut v88: u32;
	let mut v95: u64;
	let mut v104: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v133: i32;
	let mut v134: u32;
	let mut v135: bool;
	let mut v120: u32;
	let mut v140: u32;
	let mut v121: bool;
	let mut v154: u32;
	let mut v157: u64;
	let mut v144: u32;
	let mut v145: bool;
	'b3: {
		v4 = k;
		v21 = (a3 as u64);
		v23 = (((a2 & 63u32)) as u64);
		v26 = (v21.wrapping_shr(v23 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v28 = 63u32.wrapping_sub(((v26 as u32)));
		v34 = v21.wrapping_sub(1u64.wrapping_shl(((((v28 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v23 as u32));
		v35 = a2.wrapping_add(v28);
		v36 = (18446744073709551614u64 as u32);
		v37 = v35.wrapping_add(v36);
		v38 = (v37 & 63u32);
		v41 = (v34.wrapping_shr(((v38 as u64)) as u32) as u32);
		v43 = v28.wrapping_shl(2u32 as u32).wrapping_add(v41);
		if ((v38 < 32u32)) {
			v47 = 1u32.wrapping_shl(((v37 & 31u32)) as u32);
			v50 = v47;
			break 'b3;
		} else {
			v50 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v52 = v50.wrapping_add(((18446744073709551615u64 as u32)));
		v54 = (((v34 as u32)) & v52);
		v60 = (((a0.wrapping_add(((a1.wrapping_add(v43.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v60 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v69 = icdd0482b8d7ecba3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1.wrapping_add(((((v60 as u32)) & v36))), v54);
			v79 = v69;
			break 'b6;
		} else {
			v73 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v74 = ic289ab779ac8d4e9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1, a2, a3);
			if ((((((v73 == 4u32)) as i32)) != (0i64 as i32))) {
				v83 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u32).read_unaligned();
				v84 = (v83 as u64);
				v88 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((((((v88 == 0u32)) as i32)) != (0i64 as i32))) {
					v79 = v84;
					break 'b6;
				} else {
					if ((((((v88 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
						v104 = (((v83 as i32)) as u64);
						v79 = v104;
						break 'b6;
					} else {
						v109 = a1.wrapping_add((((((v88 as i32)) as u32)).wrapping_shl(3u32 as u32)));
						v112 = (((a0.wrapping_add(((v109 as u64))) as u64)) as *const u32).read_unaligned();
						(v114, v115) = (0u32, v112);
						'l13: loop {
							'b18: {
								if ((((((v114 < v115)) as i32)) != (0i64 as i32))) {
									'b19: {
										v125 = v114.wrapping_add(v115.wrapping_sub(v114).wrapping_shr(1u32 as u32));
										v131 = (((a0.wrapping_add(((v109.wrapping_add(v125.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v133 = (((v131 <= a3)) as i32);
										v134 = v125.wrapping_add(1u32);
										v135 = (v133 != (0i64 as i32));
										if v135 {
											v140 = v134;
											break 'b19;
										} else {
											v140 = v114;
											break 'b19;
										}
									}
									'b24: {
										if v135 {
											v144 = v115;
											break 'b24;
										} else {
											v144 = v125;
											break 'b24;
										}
									}
									v145 = any(&v4);
									if v145 {
										(v114, v115) = (v140, v144);
										continue 'l13;
									} else {
										v120 = 0u32;
										break 'b18;
									}
								} else {
									v120 = v114;
									break 'b18;
								}
							}
							v121 = any(&v4);
							if v121 {
								v154 = (((a0.wrapping_add(((v109.wrapping_add(v120.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v157 = ((((v154 as u64)).wrapping_shl(32u64 as u32)) | v84);
								v79 = v157;
								break 'b6;
							} else {
								v79 = 0u64;
								break 'b6;
							}
						}
					}
				}
			} else {
				v95 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u64).read_unaligned();
				v79 = v95;
				break 'b6;
			}
		}
	}
	return v79;
}

/// `cache_open_open_inner`, called.
pub(super) unsafe fn i7e8572641607d4e6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v15: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: bool;
	let mut v135: u64;
	let mut v136: bool;
	let mut v139: bool;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: u32;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v15, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v15, v103);
		v105 = bic_r(v15, v104);
		v106 = any(&v105);
		if v106 {
			v118 = cne_r(v86, splat(0u32 as u32));
			v119 = and_r(v105, v118);
			v120 = orr_r(v104, v119);
			v121 = bic_r(v105, v120);
			v122 = any(&v121);
			if v122 {
				'b15: {
					v126 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v121, v58, v126);
					v128 = (((v75 as u64)) as *const u64).read_unaligned();
					v129 = v127.wrapping_add(336u64);
					v130 = (((v129 as u64)) as *const u64).read_unaligned();
					v131 = (v130 == 0u64);
					if v131 {
						v135 = (((v127.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
						v136 = (v135 == v128);
						v139 = v136;
						break 'b15;
					} else {
						v139 = v131;
						break 'b15;
					}
				}
				'b18: {
					(((v127.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
					v142 = v127.wrapping_add(344u64);
					v143 = splat(if v139 { u32::MAX } else { 0 });
					v144 = bic_r(v121, v143);
					v146 = (words2(bsl_r(v144, splat(0u32 as u32), splat(1u32 as u32)))[first(&v121) & 7] as u32);
					(((v142 as u64)) as *mut u64).write_unaligned(((v146 as u64)));
					v150 = splat(if ((!v139)) { u32::MAX } else { 0 });
					v151 = and_r(v121, v150);
					v152 = any(&v151);
					if v152 {
						(((v127.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				(((v129 as u64)) as *mut u64).write_unaligned(1u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `po_holds`, called.
pub(super) unsafe fn i7e8a54ebc5495777(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v11: bool;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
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
	let mut v46: R<4>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v65: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a1)[first(&v3) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = idf54cab85b659963(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, a0, a1, splat(a2 as u32));
			(v29, v30, v31, v32) = (v3, splat(0u32 as u32), splat(if v11 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, v23);
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v46 = fla((cx.fp as u64).wrapping_add(9984), 8);
							{ let i = words2(iota(0)); stj_u64(v42, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v48 = (words2(v30)[first(&v42) & 7] as u32);
							v49 = i6dabf33446f6ed2f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v42, a0, a1, splat(a2 as u32), v48, v46);
							v50 = ceq_r(v49, splat(1u32 as u32));
							v51 = v50;
							v52 = and_r(v42, v51);
							v53 = ld64n((cx.fp as u64).wrapping_add(9984) as u64);
							v56 = and_r(v50, eq64(v53, a3));
							v57 = and_r(v42, v56);
							v58 = bsl_r(v57, splat(if true { u32::MAX } else { 0 }), v31);
							v59 = orr_r(v32, v57);
							v60 = bic_r(v42, v59);
							v61 = any(&v60);
							if v61 {
								v65 = bsl_r(v60, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v60, v65, v58, v59);
								continue 'l3;
							} else {
								(v35, v36) = (v59, v58);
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
				v37 = bic_r(v3, v35);
				v38 = bsl_r(v37, splat(if false { u32::MAX } else { 0 }), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = i9a2100890d72c3bc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, v16, a2, a3);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `change_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn i7eb030aea0030500(cx: Cx) {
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
	ia4bebd56b2c3b158(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_semi_write`'s chunk of every lane.
pub(super) unsafe fn i7eb4da6c178766e7(cx: Cx) {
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
	i317d2c74fa4ac5ca(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

