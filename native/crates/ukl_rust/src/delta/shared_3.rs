//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_flips`, called.
pub(super) unsafe extern "C" fn i03efd04cc0ab11cb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: i32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v65: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	'b5: {
		v1 = k;
		v21 = (l64(a0)[first(&v1) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
			v32 = lda_u32_o(add64(v28, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v37 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
			v38 = and_r(v1, v37);
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v46 = add64(a0, splat64(184u64 as u64));
					v47 = lda_u64(v46, v39);
					v48 = (a5 > (0i64 as i32));
					if v48 {
						v53 = 3u32;
						break 'b8;
					} else {
						v53 = 2u32;
						break 'b8;
					}
				}
				'b11: {
					v54 = mul_r(splat(8u32 as u32), a3);
					v60 = lda_u32_o(add64(v47, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v54, splat(v53 as u32)))), R([vdupq_n_u32(0); 2]))), v39);
					v61 = lda_u64(v46, v39);
					if v48 {
						v65 = 2u32;
						break 'b11;
					} else {
						v65 = 3u32;
						break 'b11;
					}
				}
				'b14: {
					v71 = lda_u32_o(add64(v61, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v54, splat(v65 as u32)))), R([vdupq_n_u32(0); 2]))), v39);
					v72 = i12f92e4baece35b3(cx, fp.wrapping_add(11264), v39[0], v39[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], v60[0], v60[1], a4[0], a4[1], v71[0], v71[1]);
					v73 = ceq_r(v72, splat(4294967295u32 as u32));
					v74 = v73;
					v75 = and_r(v39, v74);
					v76 = any(&v75);
					if v76 {
						v78 = i12f92e4baece35b3(cx, fp.wrapping_add(11264), v75[0], v75[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], v60[0], v60[1], a4[0], a4[1], v60[0], v60[1]);
						v80 = bsl_r(v75, ceq_r(v78, a4), v73);
						v83 = v80;
						break 'b14;
					} else {
						v83 = v73;
						break 'b14;
					}
				}
				v84 = bsl_r(v39, v83, splat(if true { u32::MAX } else { 0 }));
				v44 = v84;
				break 'b5;
			} else {
				v44 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v42 = i148670c091eefd72(cx, fp.wrapping_add(0), v1[0], v1[1], v21, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `phase_ranges`, called.
pub(super) unsafe extern "C" fn i03f6a07e8b7e96c8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: i64;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v128: u32;
	v3 = k;
	v19 = fla((fp as u64).wrapping_add(3584), 288);
	cpy(at((fp as u64).wrapping_add(3584), iota(0), 288), l64(a2), &v3, 288);
	(v22, v23, v24, v25) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v37 = add64(v19, splat64(12u64 as u64));
				v39 = mul64(cat_w(v24, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v40 = add64(v37, v39);
				v41 = lda_u32(v40, v22);
				v43 = cge_r(v23, v41);
				v44 = and_r(v22, v43);
				v45 = any(&v44);
				if v45 {
					v48 = lda_u32(v40, v44);
					v51 = lda_u32(add64(add64(v19, splat64(24u64 as u64)), v39), v44);
					v54 = bsl_r(v44, add_r(v25, mul_r(v48, v51)), v25);
					v55 = lda_u32(v40, v44);
					v57 = bsl_r(v44, sub_r(v23, v55), v23);
					v59 = bsl_r(v44, add_r(v24, splat(1u32 as u32)), v24);
					(v22, v23, v24, v25) = (v44, v57, v59, v54);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v28 = add64(v19, splat64(24u64 as u64));
		v30 = mul64(cat_w(v24, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v31 = add64(v28, v30);
		v32 = lda_u32(v31, v3);
		v34 = add_r(v25, mul_r(v23, v32));
		v35 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(v62, v63, v64, v65) = (v3, 0u32, splat64((9223372036854775807i64 as i64) as u64), splat64(v35 as u64));
		'l7: loop {
			'b12: {
				v66 = any(&v62);
				if v66 {
					v93 = lda_u32(v31, v62);
					v95 = clt_r(splat(v63 as u32), v93);
					v96 = and_r(v62, v95);
					v97 = any(&v96);
					if v97 {
						v100 = lda_u64(a1, v96);
						v101 = add64(a1, splat64(16u64 as u64));
						v102 = lda_u32(v101, v96);
						v104 = mul_r(splat(16u32 as u32), add_r(v34, splat(v63 as u32)));
						v108 = lda_u64(add64(v100, cat_w(add_r(v102, v104), R([vdupq_n_u32(0); 2]))), v96);
						v109 = lda_u64(a1, v96);
						v110 = lda_u32(v101, v96);
						v115 = lda_u64(add64(v109, cat_w(add_r(add_r(v110, v104), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v96);
						v117 = lt64s(v108, v64);
						v118 = bic_r(v96, v117);
						v120 = bsl_w(v96, bsl_w(v118, v64, v108), v64);
						v122 = lt64s(v65, v115);
						v123 = bic_r(v96, v122);
						v125 = bsl_w(v96, bsl_w(v123, v65, v115), v65);
						if v97 {
							v128 = v63.wrapping_add(1u32);
							(v62, v63, v64, v65) = (v96, v128, v120, v125);
							continue 'l7;
						} else {
							(v68, v69) = (v120, v125);
							break 'b12;
						}
					} else {
						(v68, v69) = (v64, v65);
						break 'b12;
					}
				} else {
					(v68, v69) = (v64, v65);
					break 'b12;
				}
			}
			v71 = lda_u32_o(add64(v19, v30), v3);
			v72 = add_r(v71, splat(120u32 as u32));
			v75 = cat_w(and_r(v72, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v78 = lda_u32_o(add64(a0, cat_w(v72, R([vdupq_n_u32(0); 2]))), v3);
			v82 = lo::<2, 4>(add64(v75, mul64(sx64(v78), splat64((8i64 as i64) as u64))));
			v84 = add_r(v82, mul_r(splat(16u32 as u32), v23));
			sta_u64_o(add64(a0, cat_w(v84, R([vdupq_n_u32(0); 2]))), v3, v68);
			sta_u64_o(add64(a0, cat_w(add_r(v84, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3, v69);
			return ;
		}
	}
}

/// `text_len`, called.
pub(super) unsafe extern "C" fn i0401e65e839c0296(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: R<4>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v28: R<2>;
	v0 = k;
	v5 = 0u32;
	v6 = fla((fp as u64).wrapping_add(768), 4);
	v8 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v0);
	stj_u32(v0, v8, |j| (((fp as u64).wrapping_add(768)).wrapping_add(j as u64 * 4)) as *mut u8);
	(v11, v12, v13) = (v0, splat(v5 as u32), splat(0u32 as u32));
	'l1: loop {
		v14 = any(&v11);
		if v14 {
			v16 = fla((fp as u64).wrapping_add(1024), 4);
			v17 = i0f80b74a3465e50d(cx, fp.wrapping_add(2560), v11[0], v11[1], a0[0], a0[1], a0[2], a0[3], v6[0], v6[1], v6[2], v6[3], v16[0], v16[1], v16[2], v16[3]);
			v18 = bsl_r(v11, v17, v12);
			v19 = cne_r(v17, splat(0u32 as u32));
			v22 = and_r(v19, cne_r(v18, splat(4294967295u32 as u32)));
			v23 = and_r(v11, v22);
			v24 = any(&v23);
			if v24 {
				v28 = bsl_r(v23, add_r(v13, v18), v13);
				(v11, v12, v13) = (v23, v18, v28);
				continue 'l1;
			} else {
				return v13;
			}
		} else {
			return v13;
		}
	}
}

/// `ukl_ld_window`, called.
pub(super) unsafe extern "C" fn i040c67dcd782602c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `clif_rel_group_row`, called.
pub(super) unsafe extern "C" fn i0431ce63abcd48a9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `po_price`, called.
pub(super) unsafe extern "C" fn i04823702225b37bc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: R<4>;
	let mut v248: u64;
	let mut v110: R<4>;
	let mut v249: u64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v250: u64;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v186: R<2>;
	let mut v189: R<4>;
	let mut v192: R<2>;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v251: u64;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v218: R<4>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v229: R<2>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	'b3: {
		v2 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v25 = fla((fp as u64).wrapping_add(9472), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 48)) as *mut u8);
		v27 = fla((fp as u64).wrapping_add(9480), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
		v29 = fla((fp as u64).wrapping_add(9488), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
		v31 = fla((fp as u64).wrapping_add(9496), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9496)).wrapping_add(j as u64 * 48)) as *mut u8);
		v33 = fla((fp as u64).wrapping_add(9504), 48);
		stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(9504)).wrapping_add(j as u64 * 48)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(9512), 48);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
		v37 = fla((fp as u64).wrapping_add(9516), 48);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9516)).wrapping_add(j as u64 * 48)) as *mut u8);
		v39 = ibcb5fb4f478d7c97(cx, fp.wrapping_add(15872), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		v40 = fla((fp as u64).wrapping_add(11264), 4);
		v41 = i6853f61c28573b91(cx, fp.wrapping_add(15872), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v40[0], v40[1], v40[2], v40[3]);
		v42 = add64(a1, splat64(16u64 as u64));
		v43 = lda_u64(v42, v2);
		v44 = add64(a1, splat64(56u64 as u64));
		v45 = lda_u32(v44, v2);
		v46 = add_r(v45, splat(1448u32 as u32));
		v51 = lda_u32_o(add64(v43, cat_w(add_r(v46, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v2);
		v52 = ceq_r(v51, v41);
		v53 = lda_u64(v42, v2);
		v54 = lda_u32(v44, v2);
		v55 = add_r(v54, splat(936u32 as u32));
		v60 = lda_u64_o(add64(v53, cat_w(add_r(v55, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v2);
		v61 = i158516c5285c31c7(cx, fp.wrapping_add(15872), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		v62 = ceq_r(v61, R([vdupq_n_u32(0); 2]));
		v63 = v62;
		v64 = and_r(v2, v63);
		v65 = any(&v64);
		if v65 {
			v67 = lda_u64(a1, v64);
			v69 = lda_u32(add64(a0, splat64(180u64 as u64)), v64);
			v71 = lda_u64(add64(a1, splat64(24u64 as u64)), v64);
			v73 = lda_u64(add64(a1, splat64(32u64 as u64)), v64);
			v74 = ia1ed6dc8bed2b6a7(cx, fp.wrapping_add(25600), v64[0], v64[1], a0[0], a0[1], a0[2], a0[3], v71[0], v71[1], v71[2], v71[3], v73[0], v73[1], v73[2], v73[3], a2[0], a2[1]);
			v75 = { let c0: R<2> = splat(4u32 as u32); ifc3f9504c78f6e15(cx, fp.wrapping_add(25600), v64[0], v64[1], a0[0], a0[1], a0[2], a0[3], v69[0], v69[1], v74[0], v74[1], c0[0], c0[1]) };
			v76 = ie5ca439ba5c105a0(cx, fp.wrapping_add(15872), v64[0], v64[1], v67[0], v67[1], v67[2], v67[3], v75[0], v75[1], v75[2], v75[3]);
			v77 = bsl_r(v64, v76, v62);
			v80 = v77;
			break 'b3;
		} else {
			v80 = v62;
			break 'b3;
		}
	}
	'b6: {
		v81 = v80;
		v82 = and_r(v2, v81);
		v83 = any(&v82);
		if v83 {
			stj_u32(v82, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(9516)).wrapping_add(j as u64 * 48)) as *mut u8);
			v86 = v52;
			v87 = and_r(v82, v86);
			v88 = bic_r(v82, v86);
			v90 = lt64(v60, splat64(65536u64 as u64));
			v91 = bic_r(v87, v90);
			stj_u64(v82, bsl_w(v88, splat64(65536u64 as u64), bsl_w(v91, splat64(65536u64 as u64), v60)), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
			stj_u32(v82, orr_r(bsl_r(v88, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
			v98 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
			stj_u64(v82, v98, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
			v100 = fla((fp as u64).wrapping_add(14336), 48);
			cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v82, 48);
			v105 = v82;
			break 'b6;
		} else {
			v105 = v15;
			break 'b6;
		}
	}
	v106 = bic_r(v2, v105);
	v107 = any(&v106);
	if v107 {
		'b11: {
			v109 = fla((fp as u64).wrapping_add(12544), 4);
			v248 = (fp as u64).wrapping_add(12544);
			v110 = fla((fp as u64).wrapping_add(12800), 4);
			v249 = (fp as u64).wrapping_add(12800);
			v111 = i1d78a208807c460d(cx, fp.wrapping_add(15872), v106[0], v106[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v248, v249);
			v112 = ceq_r(v111, splat(4294967295u32 as u32));
			v113 = v112;
			v114 = and_r(v106, v113);
			v115 = any(&v114);
			if v115 {
				v118 = lda_u64(a1, v114);
				v120 = lda_u32(add64(a0, splat64(180u64 as u64)), v114);
				v122 = lda_u64(add64(a1, splat64(24u64 as u64)), v114);
				v124 = lda_u64(add64(a1, splat64(32u64 as u64)), v114);
				v125 = ia1ed6dc8bed2b6a7(cx, fp.wrapping_add(25600), v114[0], v114[1], a0[0], a0[1], a0[2], a0[3], v122[0], v122[1], v122[2], v122[3], v124[0], v124[1], v124[2], v124[3], a2[0], a2[1]);
				v126 = { let c0: R<2> = splat(5u32 as u32); ifc3f9504c78f6e15(cx, fp.wrapping_add(25600), v114[0], v114[1], a0[0], a0[1], a0[2], a0[3], v120[0], v120[1], v125[0], v125[1], c0[0], c0[1]) };
				v127 = ibcb5fb4f478d7c97(cx, fp.wrapping_add(15872), v114[0], v114[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
				v128 = i6e568d29ed083069(cx, fp.wrapping_add(15872), v114[0], v114[1], v118[0], v118[1], v118[2], v118[3], v126[0], v126[1], v126[2], v126[3], v127[0], v127[1]);
				v130 = bsl_r(v114, cne_r(v128, splat(4294967295u32 as u32)), v112);
				v133 = v130;
				break 'b11;
			} else {
				v133 = v112;
				break 'b11;
			}
		}
		v134 = v133;
		v135 = and_r(v106, v134);
		v136 = fla((fp as u64).wrapping_add(14336), 48);
		v137 = add64(splat64(a4 as u64), v136);
		cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v135, 48);
		v139 = orr_r(v105, v135);
		v140 = bic_r(v106, v139);
		v141 = any(&v140);
		if v141 {
			'b18: {
				v143 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
				v145 = cne_r(v143, splat(4294967295u32 as u32));
				v146 = and_r(v140, v145);
				v147 = bic_r(v140, v145);
				v148 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
				v149 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r))));
				v150 = bsl_r(v147, v149, v148);
				v151 = fla((fp as u64).wrapping_add(11520), 4);
				v250 = (fp as u64).wrapping_add(11520);
				v152 = i74d5eefe9c10f04a(cx, fp.wrapping_add(15872), v140[0], v140[1], v39[0], v39[1], v41[0], v41[1], v250);
				stj_u32(v140, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(9516)).wrapping_add(j as u64 * 48)) as *mut u8);
				v154 = { let c0: R<4> = splat64(0u64 as u64); let c1: R<2> = splat(0u32 as u32); i2420e8288b8e8dc8(cx, fp.wrapping_add(15872), v140[0], v140[1], a0[0], a0[1], a0[2], a0[3], v150[0], v150[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1]) };
				stj_u64(v140, v154, |j| (((fp as u64).wrapping_add(9496)).wrapping_add(j as u64 * 48)) as *mut u8);
				v156 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r))));
				v158 = { let c0: R<4> = add64(v25, splat64(32u64 as u64)); i8ef737cea2c2d422(cx, fp.wrapping_add(15872), v140[0], v140[1], a0[0], a0[1], a0[2], a0[3], v150[0], v150[1], v152[0], v152[1], v152[2], v152[3], v156[0], v156[1], c0[0], c0[1], c0[2], c0[3]) };
				stj_u64(v140, v158, |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 48)) as *mut u8);
				v160 = i158516c5285c31c7(cx, fp.wrapping_add(15872), v140[0], v140[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
				v162 = ceq_r(v160, R([vdupq_n_u32(0); 2]));
				v163 = and_r(v140, v162);
				v164 = any(&v163);
				if v164 {
					'b19: {
						stj_u64(v163, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
						stj_u32(v163, splat(5u32 as u32), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
						v169 = v52;
						v170 = and_r(v163, v169);
						v171 = any(&v170);
						if v171 {
							v179 = lt64(v60, splat64(65536u64 as u64));
							v180 = bic_r(v170, v179);
							stj_u64(v170, bsl_w(v180, splat64(65536u64 as u64), v60), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
							stj_u32(v170, splat(7u32 as u32), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v186 = ld_u32(((fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
					stj_u32(v163, orr_r(v186, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
					v189 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					stj_u64(v163, v189, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
					cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v163, 48);
					v192 = orr_r(v139, v163);
					v174 = v192;
					break 'b18;
				} else {
					v174 = v139;
					break 'b18;
				}
			}
			v175 = bic_r(v140, v174);
			v176 = any(&v175);
			if v176 {
				'b26: {
					v194 = ld_u64(((fp as u64).wrapping_add(9496)) as *const u8, iota(0), 48);
					v195 = fla((fp as u64).wrapping_add(13568), 4);
					v251 = (fp as u64).wrapping_add(13568);
					v196 = i7e5d2b6c15928b1c(cx, fp.wrapping_add(15872), v175[0], v175[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v150[0], v150[1], v41[0], v41[1], v194[0], v194[1], v194[2], v194[3], v251);
					v197 = v52;
					v198 = bic_r(v175, v197);
					stj_u64(v175, bsl_w(v198, v196, v60), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
					v201 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r))));
					stj_u32(v175, bsl_r(v198, v201, splat(7u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
					v204 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v206 = cne_r(v204, splat(0u32 as u32));
					v207 = and_r(v175, v206);
					v208 = any(&v207);
					if v208 {
						'b27: {
							v211 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
							v213 = lt64(splat64(65536u64 as u64), v211);
							v214 = and_r(v207, v213);
							v215 = any(&v214);
							if v215 {
								stj_u64(v214, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 48)) as *mut u8);
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v229 = ld_u32(((fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
						stj_u32(v207, orr_r(v229, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(9512)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v218 = ld_u64(((fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					stj_u64(v175, v218, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
					v220 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v222 = cne_r(v220, splat(0u32 as u32));
					v223 = bic_r(v175, v222);
					v224 = any(&v223);
					if v224 {
						v233 = ifb77bcfdefff7625(cx, fp.wrapping_add(15872), v223[0], v223[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v196[0], v196[1], v196[2], v196[3]);
						v234 = bsl_w(v223, v233, splat64(18446744073709551615u64 as u64));
						v237 = v234;
						break 'b30;
					} else {
						v237 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v239 = ne64(v237, splat64(18446744073709551615u64 as u64));
					v240 = and_r(v175, v239);
					v241 = any(&v240);
					if v241 {
						stj_u64(v240, v237, |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpyb((fp as u64).wrapping_add(14336).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(9472), &v175, 48);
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

/// `wv_index`, called.
pub(super) unsafe extern "C" fn i04a76ca3df28a01f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i6a5323e3610b1969(cx, fp.wrapping_add(3072), v1[0], v1[1], v11, v12, v13, a1[0], a1[1]);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = ibe94f0c4454a62c1(cx, fp.wrapping_add(2048), v34[0], v34[1], a0, v17[0], v17[1]);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i280caf6db4a01da3(cx, fp.wrapping_add(2048), v34[0], v34[1], a0, a1[0], a1[1], v17[0], v17[1]);
						(v16, v17, v18, v19) = (v34, v47, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `anti_rows_header`'s chunk of every lane.
pub(super) unsafe fn i04e2cd27320464af(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i8a8e30c1c6036934(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wave_seed_seed_items_inner`, called.
pub(super) unsafe extern "C" fn i04f0f9869486d3eb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v7: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v124: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v135: R<2>;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v168: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(7680), 176);
	v57 = (l64(v56)[first(&v7) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v45 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = i8de33ad058794304(cx, fp.wrapping_add(27136), v62[0], v62[1], v68);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v47)) {
					v83 = 0u32;
					'l13: loop {
						'b18: {
							v89 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v90 = a4.wrapping_add(v89);
							v91 = a5.wrapping_add(v89);
							v96 = (((v90.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v97 = (v96 != 0u32);
							if v97 {
								'b19: {
									v107 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v108 = (v107 != 0u32);
									if v108 {
										v122 = splat(if v108 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v62, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v124 = bsl_r(v62, ceq_r(v122, R([vdupq_n_u32(0); 2])), splat(if v97 { u32::MAX } else { 0 }));
								v111 = v124;
								break 'b18;
							} else {
								v111 = splat(if v97 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v112 = v111;
							v113 = and_r(v62, v112);
							v114 = any(&v113);
							if v114 {
								v129 = v90.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v130 = (((v129 as u64)) as *const u32).read_unaligned();
								(((v129 as u64)) as *mut u32).write_unaligned(v130.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v135 = bic_r(v62, v112);
							if v114 {
								v140 = a1.wrapping_add((((v83.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = a2.wrapping_add(((v83.wrapping_mul(v51) as u64)));
								v144 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v52 as u64) as *const u8, (v144 as u64) as *mut u8, 176);
								v147 = (((v140.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v148 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v113[0], v113[1], v144, v147);
								v150 = (((v140.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v151 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v113[0], v113[1], v144, v150);
								v153 = (((v140.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v154 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v113[0], v113[1], v144, v153);
								v156 = (((v140.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v157 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v113[0], v113[1], v144, v156);
								v159 = (((v143.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v160 = i1bac33b4702c96c7(cx, fp.wrapping_add(28672), v113[0], v113[1], v148, v151, v154, v157, v159);
								v163 = v160;
								break 'b25;
							} else {
								v163 = v44;
								break 'b25;
							}
						}
						v165 = (words2(bsl_r(v135, splat(0u32 as u32), splat(v163 as u32)))[first(&v62) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v62[0], v62[1], v90, v165);
						if v63 {
							v168 = v83.wrapping_add(1u32);
							if v63 {
								if ((v168 < v47)) {
									v83 = v168;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v62[0], v62[1]);
		return ;
	} else {
		return ;
	}
}

/// `delta_instance`, called.
pub(super) unsafe extern "C" fn i0521637286ba8265(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v56: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a1)[first(&v4) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v4);
			v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v29 = lda_u32(a1, v4);
			v34 = add64(add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(v20, v4);
			v39 = lda_u32_o(add64(v34, mul64(cat_w(v35, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v4);
			v41 = cge_r(splat(a2 as u32), v39);
			v42 = and_r(v4, v41);
			v43 = bic_r(v4, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53) = (v43, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v54 = any(&v52);
						if v54 {
							v58 = add_r(v53, splat(1u32 as u32));
							v62 = lda_u32(add64(v34, mul64(cat_w(v58, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v52);
							v64 = cle_r(v62, splat(a2 as u32));
							v65 = and_r(v52, v64);
							v66 = any(&v65);
							if v66 {
								v69 = bsl_r(v65, v58, v53);
								v70 = bic_r(v65, v42);
								(v52, v53) = (v70, v69);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v56 = bsl_r(v43, v53, splat(4294967295u32 as u32));
					v48 = v56;
					break 'b5;
				}
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = ifa213b77fa090d6c(cx, fp.wrapping_add(0), v4[0], v4[1], v14, a2);
			v48 = splat(v46 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `consolidate_ranges_inner`, called.
pub(super) unsafe extern "C" fn i05285d9be6beabf6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: R<4>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: R<4>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v163: R<4>;
	let mut v164: u64;
	let mut v165: u64;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: u64;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v186: R<4>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(100864);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(83968), v6[0], v6[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(83968), v6[0], v6[1], a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(83968), v6[0], v6[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v106 = fla((fp as u64).wrapping_add(19968), 216);
					v107 = (fp as u64).wrapping_add(19968);
					v108 = (fp as u64).wrapping_add(103936);
					i16f2f9b1bb968194(cx, fp.wrapping_add(83968), v103[0], v103[1], v53, v68, v71, true, v107.wrapping_sub(v108));
					v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = ifb64803d849ff25c(cx, fp.wrapping_add(83968), v103[0], v103[1], v53, v114);
					v116 = fla((fp as u64).wrapping_add(33792), 64);
					v117 = (fp as u64).wrapping_add(33792);
					v118 = (fp as u64).wrapping_add(87040);
					iee0448bf5190c878(cx, fp.wrapping_add(83968), v103[0], v103[1], v115, v112[0], v112[1], v117.wrapping_sub(v118));
					v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v123 = (((v113 as u64)) as *const u32).read_unaligned();
					v124 = ifb64803d849ff25c(cx, fp.wrapping_add(83968), v103[0], v103[1], v53, v123);
					v126 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v127 = ifb64803d849ff25c(cx, fp.wrapping_add(83968), v103[0], v103[1], v53, v126);
					v128 = fla((fp as u64).wrapping_add(83968), 64);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v103, 64);
					v130 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
					v132 = lda_u32_o(add64(v130, splat64(4u64 as u64)), v103);
					v133 = fla((fp as u64).wrapping_add(38144), 104);
					v134 = (fp as u64).wrapping_add(38144);
					v135 = (fp as u64).wrapping_add(110080);
					{ let c0: R<4> = splat64(v127 as u64); icaaadf0a52ad57b8(cx, fp.wrapping_add(83968), v103[0], v103[1], c0[0], c0[1], c0[2], c0[3], v106[0], v106[1], v106[2], v106[3], v132[0], v132[1], v134.wrapping_sub(v135)) };
					v139 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v141 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v142 = fla((fp as u64).wrapping_add(83968), 216);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(19968), &v103, 216);
					v144 = fla((fp as u64).wrapping_add(84152), 216);
					v145 = ld_u64(((fp as u64).wrapping_add(84152)) as *const u8, iota(0), 216);
					v147 = lda_u32_o(add64(v145, splat64(0u64 as u64)), v103);
					v150 = clt_r(v94, add_r(v147, splat(8u32 as u32)));
					v151 = and_r(v103, v150);
					v152 = any(&v151);
					if v152 {
						v155 = fla((fp as u64).wrapping_add(44800), 288);
						v156 = (fp as u64).wrapping_add(44800);
						v157 = (fp as u64).wrapping_add(109056);
						{ let c0: R<4> = splat64(v124 as u64); i41525acc379f05e0(cx, fp.wrapping_add(83968), v151[0], v151[1], v106[0], v106[1], v106[2], v106[3], c0[0], c0[1], c0[2], c0[3], v156.wrapping_sub(v157)) };
						{ let c0: R<4> = splat64(v124 as u64); i03f6a07e8b7e96c8(cx, fp.wrapping_add(83968), v151[0], v151[1], c0[0], c0[1], c0[2], c0[3], v133[0], v133[1], v133[2], v133[3], v155[0], v155[1], v155[2], v155[3], v94[0], v94[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v163 = fla((fp as u64).wrapping_add(54016), 216);
				v164 = (fp as u64).wrapping_add(54016);
				v165 = (fp as u64).wrapping_add(99840);
				iddc1612ed35ae6de(cx, fp.wrapping_add(83968), v103[0], v103[1], v106[0], v106[1], v106[2], v106[3], v164.wrapping_sub(v165));
				v168 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
				v169 = fla((fp as u64).wrapping_add(60928), 216);
				v170 = (fp as u64).wrapping_add(60928);
				iddc1612ed35ae6de(cx, fp.wrapping_add(83968), v103[0], v103[1], v106[0], v106[1], v106[2], v106[3], v170.wrapping_sub(v165));
				v174 = ld_u32(((fp as u64).wrapping_add(60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v175 = add_r(v168, v174);
				cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v103, 64);
				v177 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
				v179 = lda_u32_o(add64(v177, splat64(4u64 as u64)), v103);
				v182 = clt_r(v94, mul_r(v175, v179));
				v183 = and_r(v103, v182);
				v184 = any(&v183);
				if v184 {
					v186 = fla((fp as u64).wrapping_add(67840), 480);
					v187 = (fp as u64).wrapping_add(67840);
					v188 = (fp as u64).wrapping_add(121344);
					{ let c0: R<4> = splat64(v124 as u64); i92bbccf4e2a84c79(cx, fp.wrapping_add(83968), v183[0], v183[1], v106[0], v106[1], v106[2], v106[3], c0[0], c0[1], c0[2], c0[3], v187.wrapping_sub(v188)) };
					v192 = lda_u32_o(add64(v122, splat64(36u64 as u64)), v183);
					v194 = cne_r(v192, splat(0u32 as u32));
					v195 = bic_r(v183, v194);
					{ let c0: R<4> = splat64(v124 as u64); let c1: R<2> = bsl_r(v195, v139, v141); iccc375ded1c4db96(cx, fp.wrapping_add(83968), v183[0], v183[1], c0[0], c0[1], c0[2], c0[3], v133[0], v133[1], v133[2], v133[3], v186[0], v186[1], v186[2], v186[3], c1[0], c1[1], v94[0], v94[1]) };
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `own_row`, called.
pub(super) unsafe extern "C" fn i053730d56bb0c7a3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v8: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v53: bool;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v84: i64;
	let mut v86: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v77: R<2>;
	let mut v119: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<4>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v121: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v189: bool;
	let mut v146: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v191: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v207: R<2>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v217: u32;
	let mut v224: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v231: R<4>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v239: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v181: R<2>;
	let mut v253: u32;
	'b5: {
		v8 = k;
		v20 = add64(a1, splat64(48u64 as u64));
		v21 = lda_u32(v20, v8);
		v22 = add64(a1, splat64(44u64 as u64));
		v23 = lda_u32(v22, v8);
		v25 = ceq_r(v21, v23);
		v26 = and_r(v8, v25);
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v30 = lda_u64(a1, v27);
				v32 = lda_u32_o(add64(v30, splat64(36u64 as u64)), v27);
				v34 = ceq_r(v32, splat(0u32 as u32));
				v35 = and_r(v27, v34);
				v36 = any(&v35);
				if v36 {
					v41 = lda_u32(v22, v35);
					(v49, v50, v51, v52) = (v35, v41, splat(4294967295u32 as u32), v26);
					'l6: loop {
						'b14: {
							v53 = any(&v49);
							if v53 {
								v61 = lda_u32(v20, v49);
								v63 = clt_r(v50, v61);
								v64 = and_r(v49, v63);
								v65 = any(&v64);
								if v65 {
									v68 = ie57bff67d0806f03(cx, fp.wrapping_add(12288), v64[0], v64[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v50[0], v50[1], a2[0], a2[1]);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v77 = add_r(v50, splat(1u32 as u32));
										(v49, v50, v51, v52) = (v73, v77, v71, v72);
										continue 'l6;
									} else {
										(v55, v56) = (v72, v71);
										break 'b14;
									}
								} else {
									(v55, v56) = (v52, v51);
									break 'b14;
								}
							} else {
								(v55, v56) = (v52, v51);
								break 'b14;
							}
						}
						v57 = bic_r(v35, v55);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v56);
						v59 = orr_r(v55, v57);
						(v44, v45) = (v59, v58);
						break 'b7;
					}
				} else {
					(v44, v45) = (v26, splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			v46 = bic_r(v27, v44);
			v47 = any(&v46);
			if v47 {
				'b20: {
					v80 = lda_u64(a1, v46);
					v81 = lda_u64(a1, v46);
					v84 = (((112u32 & ((!7u32)))) as i64);
					v86 = lda_u32_o(add64(v81, splat64(112u64 as u64)), v46);
					v92 = add64(v80, cat_w((lo::<2, 4>(add64(splat64(v84 as u64), mul64(sx64(v86), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
					v94 = lda_u32(add64(v92, splat64(0u64 as u64)), v46);
					v96 = lda_u32(add64(v92, splat64(4u64 as u64)), v46);
					v98 = cne_r(v96, splat(0u32 as u32));
					v99 = and_r(v46, v98);
					v100 = any(&v99);
					if v100 {
						v104 = lda_u16(add64(v92, splat64(8u64 as u64)), v99);
						v105 = v104;
						v106 = i1a7daf82434ebd1c(cx, fp.wrapping_add(12288), v99[0], v99[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v105[0], v105[1]);
						v107 = lda_u32(v22, v99);
						v108 = lda_u32(v20, v99);
						(v116, v117, v118) = (v99, v107, v108);
						'l19: loop {
							'b27: {
								v119 = any(&v116);
								if v119 {
									v124 = clt_r(v117, v118);
									v125 = and_r(v116, v124);
									v126 = any(&v125);
									if v126 {
										v130 = R(core::array::from_fn(|r| vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1))));
										v131 = i40b03096a5ba4a9c(cx, fp.wrapping_add(12288), v125[0], v125[1], a1[0], a1[1], a1[2], a1[3], v130[0], v130[1], v105[0], v105[1]);
										v133 = lt64s(v131, v106);
										v134 = and_r(v125, v133);
										v135 = bic_r(v125, v133);
										v137 = bsl_r(v134, add_r(v130, splat(1u32 as u32)), v117);
										v138 = bsl_r(v135, v130, v118);
										v139 = bic_r(v125, v44);
										(v116, v117, v118) = (v139, v137, v138);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v121 = bic_r(v99, v44);
							(v142, v143, v144, v145) = (v121, v117, v45, v44);
							'l29: loop {
								'b39: {
									v146 = any(&v142);
									if v146 {
										'b43: {
											v154 = lda_u32(v20, v142);
											v155 = clt_r(v143, v154);
											v156 = v155;
											v157 = and_r(v142, v156);
											v158 = any(&v157);
											if v158 {
												v161 = i40b03096a5ba4a9c(cx, fp.wrapping_add(12288), v157[0], v157[1], a1[0], a1[1], a1[2], a1[3], v143[0], v143[1], v105[0], v105[1]);
												v163 = bsl_r(v157, eq64(v161, v106), v155);
												v166 = v163;
												break 'b43;
											} else {
												v166 = v155;
												break 'b43;
											}
										}
										v167 = v166;
										v168 = and_r(v142, v167);
										v169 = any(&v168);
										if v169 {
											v171 = ie57bff67d0806f03(cx, fp.wrapping_add(12288), v168[0], v168[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v143[0], v143[1], a2[0], a2[1]);
											v172 = v171;
											v173 = and_r(v168, v172);
											v174 = bsl_r(v173, v143, v144);
											v175 = orr_r(v145, v173);
											v176 = bic_r(v168, v175);
											v177 = any(&v176);
											if v177 {
												v181 = bsl_r(v176, add_r(v143, splat(1u32 as u32)), v143);
												(v142, v143, v144, v145) = (v176, v181, v174, v175);
												continue 'l29;
											} else {
												(v148, v149) = (v175, v174);
												break 'b39;
											}
										} else {
											(v148, v149) = (v145, v144);
											break 'b39;
										}
									} else {
										(v148, v149) = (v145, v144);
										break 'b39;
									}
								}
								v150 = bic_r(v121, v148);
								v151 = bsl_r(v150, splat(4294967295u32 as u32), v149);
								v152 = orr_r(v148, v150);
								(v111, v112) = (v152, v151);
								break 'b20;
							}
						}
					} else {
						(v111, v112) = (v44, v45);
						break 'b20;
					}
				}
				v113 = bic_r(v46, v111);
				v114 = any(&v113);
				if v114 {
					(v186, v187, v188) = (v113, 0u32, splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v189 = any(&v186);
							if v189 {
								v197 = clt_r(splat(v187 as u32), v94);
								v198 = and_r(v186, v197);
								v199 = any(&v198);
								if v199 {
									v202 = lda_u64(a1, v198);
									v203 = add64(v92, splat64(8u64 as u64));
									v207 = lda_u16(add64(v203, splat64(((2u32.wrapping_mul(v187) as u64)) as u64)), v198);
									v209 = i1a7daf82434ebd1c(cx, fp.wrapping_add(12288), v198[0], v198[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v207[0], v207[1]);
									v211 = i999a02521d33d465(cx, fp.wrapping_add(12288), v198[0], v198[1], v202[0], v202[1], v202[2], v202[3], 0u32, v188[0], v188[1], v188[2], v188[3], v209[0], v209[1], v209[2], v209[3]);
									v212 = bsl_w(v198, v211, v188);
									v213 = bic_r(v198, v111);
									v214 = any(&v213);
									if v214 {
										v217 = v187.wrapping_add(1u32);
										(v186, v187, v188) = (v213, v217, v212);
										continue 'l28;
									} else {
										v191 = v212;
										break 'b36;
									}
								} else {
									v191 = v188;
									break 'b36;
								}
							} else {
								v191 = v188;
								break 'b36;
							}
						}
						v192 = lda_u64(a1, v113);
						v193 = i22e0a49e3de5955c(cx, fp.wrapping_add(12288), v113[0], v113[1], v192[0], v192[1], v192[2], v192[3], 0u32, 0u32, v191[0], v191[1], v191[2], v191[3]);
						v194 = v193;
						(v220, v221, v222, v223) = (v113, 0u32, v112, v111);
						'l42: loop {
							'b50: {
								v224 = any(&v220);
								if v224 {
									v231 = v194;
									v234 = clt_r(splat(v221 as u32), (lo::<2, 4>(v231)));
									v235 = and_r(v220, v234);
									v236 = any(&v235);
									if v236 {
										v239 = lda_u64(a1, v235);
										v243 = { let c0: R<2> = splat(0u32 as u32); let c1: R<2> = add_r((lo::<2, 4>(shr64(v231, (32u64 as u32) % 64))), splat(v221 as u32)); iaeede52f6f082738(cx, fp.wrapping_add(12288), v235[0], v235[1], v239[0], v239[1], v239[2], v239[3], 0u32, c0[0], c0[1], c1[0], c1[1]) };
										v244 = ie57bff67d0806f03(cx, fp.wrapping_add(12288), v235[0], v235[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v243[0], v243[1], a2[0], a2[1]);
										v245 = v244;
										v246 = and_r(v235, v245);
										v247 = bsl_r(v246, v243, v222);
										v248 = orr_r(v223, v246);
										v249 = bic_r(v235, v248);
										v250 = any(&v249);
										if v250 {
											v253 = v221.wrapping_add(1u32);
											(v220, v221, v222, v223) = (v249, v253, v247, v248);
											continue 'l42;
										} else {
											(v226, v227) = (v248, v247);
											break 'b50;
										}
									} else {
										(v226, v227) = (v223, v222);
										break 'b50;
									}
								} else {
									(v226, v227) = (v223, v222);
									break 'b50;
								}
							}
							v228 = bic_r(v113, v226);
							v229 = bsl_r(v228, splat(4294967295u32 as u32), v227);
							v39 = v229;
							break 'b5;
						}
					}
				} else {
					v39 = v112;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v39 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v39;
}

/// `rl_find`, called.
pub(super) unsafe extern "C" fn i05ad92b8f2721b41(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v44: u64;
	let mut v45: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b5: {
		v1 = k;
		v11 = ceq_r(a1, splat(0u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b8: {
				if v14 {
					v44 = a0.wrapping_add(320u64);
					v45 = (((v44 as u64)) as *const u32).read_unaligned();
					if ((0u32 < v45)) {
						(v20, v21, v22, v23) = (v13, 0u32, splat(4294967295u32 as u32), v12);
						'l9: loop {
							v30 = (((base_on(&v20, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v32 = ceq_r(splat(v30 as u32), a1);
							v33 = and_r(v20, v32);
							v34 = bsl_r(v33, splat(v21 as u32), v22);
							v35 = orr_r(v23, v33);
							v36 = bic_r(v20, v35);
							v37 = any(&v36);
							if v37 {
								v51 = v21.wrapping_add(1u32);
								if v37 {
									v54 = (((v44 as u64)) as *const u32).read_unaligned();
									if ((v51 < v54)) {
										(v20, v21, v22, v23) = (v36, v51, v34, v35);
										continue 'l9;
									} else {
										(v39, v40) = (v35, v34);
										break 'b8;
									}
								} else {
									(v39, v40) = (v35, v34);
									break 'b8;
								}
							} else {
								(v39, v40) = (v35, v34);
								break 'b8;
							}
						}
					} else {
						(v39, v40) = (v12, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v39, v40) = (v12, splat(4294967295u32 as u32));
					break 'b8;
				}
			}
			v41 = bic_r(v13, v39);
			v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
			v18 = v42;
			break 'b5;
		} else {
			v18 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v18;
}

/// `merge_encplan_items_inner`, called.
pub(super) unsafe extern "C" fn i062a43470e2f28a4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i40666f5b75e0ca13(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `ranged_get`, called.
pub(super) unsafe extern "C" fn i0636f914340fb42d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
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
			v53 = { let c0: R<4> = add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))); iab69d4b15b0481b4(cx, fp.wrapping_add(3072), v8[0], v8[1], c0[0], c0[1], c0[2], c0[3], v45[0], v45[1]) };
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = { let c0: R<4> = add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))); iab69d4b15b0481b4(cx, fp.wrapping_add(3072), v8[0], v8[1], c0[0], c0[1], c0[2], c0[3], v45[0], v45[1]) };
			v64 = { let c0: R<4> = add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))); iab69d4b15b0481b4(cx, fp.wrapping_add(3072), v8[0], v8[1], c0[0], c0[1], c0[2], c0[3], v45[0], v45[1]) };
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

/// `wave_filter_scan_items`'s chunk of every lane.
pub(super) unsafe fn i066589d71871478d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i9162dc4aa15b0dd8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `po_subset`, called.
pub(super) unsafe extern "C" fn i06ceb710747c0e77(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v16: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v40: u32;
	v2 = k;
	(v11, v12, v13) = (v2, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v19 = clt_r(splat(v12 as u32), a2);
				v20 = and_r(v11, v19);
				v21 = any(&v20);
				if v21 {
					v28 = lda_u8(add64(a0, cat_w(add_r(add_r(a1, splat(114688u32 as u32)), splat(v12 as u32)), R([vdupq_n_u32(0); 2]))), v20);
					v33 = ne64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v28, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
					v34 = and_r(v20, v33);
					v37 = bsl_r(v34, orr_r(v13, splat(1u32.wrapping_shl(v12 as u32) as u32)), v13);
					if v21 {
						v40 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v20, v40, v37);
						continue 'l1;
					} else {
						v16 = v37;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `k0_put`, called.
pub(super) unsafe extern "C" fn i06f3a44df1d1e566(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a7_2: uint32x4_t, a7_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let a7 = R([a7_0, a7_1, a7_2, a7_3]);
	let mut v1: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v127: u64;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v122: R<2>;
	v1 = k;
	v24 = (l64(a0)[first(&v1) & 7] as u64);
	v26 = eq64(a0, splat64(v24 as u64));
	v27 = bic_r(v1, v26);
	v28 = any(&v27);
	if v28 {
		'b7: {
			v31 = cne_r(lda_u8(add64(a0, splat64(144u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v32 = v31;
			v33 = and_r(v1, v32);
			v34 = add64(a0, splat64(36u64 as u64));
			v35 = (a1 as u64);
			v36 = v35.wrapping_mul(4u64);
			v37 = add64(v34, splat64(v36 as u64));
			v38 = lda_u32(v37, v33);
			v41 = and_r(v31, cne_r(v38, splat(4294967295u32 as u32)));
			v42 = and_r(v1, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v47 = fla((fp as u64).wrapping_add(3328), 4);
					zrow((fp as u64).wrapping_add(3328), &v42, 36);
					{ let v = splat(3u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v50 = fla((fp as u64).wrapping_add(3456), 4);
					{ let v = splat(6u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3456)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3456)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v52 = fla((fp as u64).wrapping_add(3584), 4);
					{ let v = splat(6u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v54 = fla((fp as u64).wrapping_add(3712), 4);
					{ let v = splat(3u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3712)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3712)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v56 = fla((fp as u64).wrapping_add(3840), 4);
					{ let v = splat(3u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3840)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3840)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v58 = fla((fp as u64).wrapping_add(3968), 4);
					{ let v = splat(3u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3968)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3968)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v60 = fla((fp as u64).wrapping_add(4096), 4);
					{ let v = splat(2u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v62 = fla((fp as u64).wrapping_add(4224), 4);
					{ let v = splat(2u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4224)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v64 = fla((fp as u64).wrapping_add(4352), 4);
					{ let v = splat(6u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v127 = v36.wrapping_shl(5u64 as u32);
					v67 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v127 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
					v68 = add64(a0, splat64(72u64 as u64));
					v70 = add64(v68, splat64(v35.wrapping_mul(8u64) as u64));
					v71 = lda_u64(v70, v42);
					v72 = lda_u32(v37, v42);
					{ let c0: R<2> = splat(0u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v42[0], v42[1], v71[0], v71[1], v71[2], v71[3], v72[0], v72[1], c0[0], c0[1], a2[0], a2[1], a2[2], a2[3]) };
					v74 = lda_u64(v70, v42);
					v75 = lda_u32(v37, v42);
					{ let c0: R<2> = splat(1u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v42[0], v42[1], v74[0], v74[1], v74[2], v74[3], v75[0], v75[1], c0[0], c0[1], a3[0], a3[1], a3[2], a3[3]) };
					v78 = cgt_r(v67, splat(2u32 as u32));
					v79 = and_r(v42, v78);
					v80 = any(&v79);
					if v80 {
						v88 = lda_u64(v70, v79);
						v89 = lda_u32(v37, v79);
						{ let c0: R<2> = splat(2u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v79[0], v79[1], v88[0], v88[1], v88[2], v88[3], v89[0], v89[1], c0[0], c0[1], a4[0], a4[1], a4[2], a4[3]) };
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					v94 = cgt_r(v67, splat(3u32 as u32));
					v95 = and_r(v42, v94);
					v96 = any(&v95);
					if v96 {
						v98 = lda_u64(v70, v95);
						v99 = lda_u32(v37, v95);
						{ let c0: R<2> = splat(3u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v95[0], v95[1], v98[0], v98[1], v98[2], v98[3], v99[0], v99[1], c0[0], c0[1], a5[0], a5[1], a5[2], a5[3]) };
						v101 = lda_u64(v70, v95);
						v102 = lda_u32(v37, v95);
						{ let c0: R<2> = splat(4u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v95[0], v95[1], v101[0], v101[1], v101[2], v101[3], v102[0], v102[1], c0[0], c0[1], a6[0], a6[1], a6[2], a6[3]) };
						v104 = lda_u64(v70, v95);
						v105 = lda_u32(v37, v95);
						{ let c0: R<2> = splat(5u32 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(3072), v95[0], v95[1], v104[0], v104[1], v104[2], v104[3], v105[0], v105[1], c0[0], c0[1], a7[0], a7[1], a7[2], a7[3]) };
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v109 = lda_u64(v70, v42);
				v110 = lda_u32(v37, v42);
				v112 = lda_u32(add64(a0, splat64(148u64 as u64)), v42);
				v114 = lda_u64_o(add64(v109, splat64(600u64 as u64)), v42);
				sta_u32_o(add64(v109, add64(v114, cat_w(mul_r(splat(4u32 as u32), v110), R([vdupq_n_u32(0); 2])))), v42, v112);
				i0dd1303f761eb9bd(cx, fp.wrapping_add(4608), v42[0], v42[1], v109[0], v109[1], v109[2], v109[3], v110[0], v110[1], v112[0], v112[1]);
				v122 = lda_u32(v37, v42);
				sta_u32(v37, v42, add_r(v122, splat(1u32 as u32)));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v83 = add64(a0, splat64(v36 as u64));
		v84 = lda_u32(v83, v1);
		sta_u32(v83, v1, add_r(v84, splat(1u32 as u32)));
		return ;
	} else {
		i715c066a570e0a10(cx, fp.wrapping_add(0), v1[0], v1[1], v24, a1, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a6[2], a6[3], a7[0], a7[1], a7[2], a7[3]);
		return ;
	}
}

/// `order_rank`'s chunk of every lane.
pub(super) unsafe fn i07116a38b5ff911d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i65cc512debcae42c(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `delta_begin_runs`, called.
pub(super) unsafe extern "C" fn i07487b95872cd450(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) {
	let k = R([k_0, k_1]);
	let mut v25: R<2>;
	let mut v40: u32;
	let mut v42: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v59: u64;
	let mut v60: bool;
	let mut v81: u64;
	let mut v87: u8;
	let mut v92: u64;
	let mut v97: u32;
	let mut v93: bool;
	let mut v98: u64;
	let mut v104: u64;
	let mut v106: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v114: u64;
	let mut v117: u64;
	let mut v115: u64;
	let mut v120: u64;
	let mut v124: u64;
	let mut v130: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: bool;
	let mut v148: bool;
	let mut v151: bool;
	let mut v155: u64;
	let mut v159: u64;
	let mut v169: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v143: u64;
	let mut v182: u32;
	let mut v184: u32;
	let mut v215: u32;
	let mut v211: u64;
	v25 = k;
	v40 = i4f4ba5ea6087d0ce(cx, fp.wrapping_add(2560), v25[0], v25[1], a0, a1);
	v42 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v40);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v52 = 1103u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v54, v55) = (0u32, v52);
	'l1: loop {
		'b4: {
			v59 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v54)) as u64)));
			v60 = (v54 < v42);
			if v60 {
				v81 = v55;
				break 'b4;
			} else {
				v81 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v59 as u64)) as *mut u64).write_unaligned(v81);
			if v60 {
				'b10: {
					v87 = (((a0.wrapping_add(((376u32.wrapping_add(v54) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v87 as u32)) == 1u32)) {
						v97 = 8u32;
						break 'b10;
					} else {
						v97 = 4u32;
						break 'b10;
					}
				}
				v98 = (v97 as u64);
				v104 = v55.wrapping_add(v98.wrapping_mul(((v40 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v92 = v104;
				break 'b9;
			} else {
				v92 = v55;
				break 'b9;
			}
		}
		'b15: {
			v93 = any(&v25);
			if v93 {
				v106 = v54.wrapping_add(1u32);
				if v93 {
					if ((v106 < 16u32)) {
						(v54, v55) = (v106, v92);
						continue 'l1;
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
		'b21: {
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v92);
			v64 = (v40 as u64);
			v65 = 4u64.wrapping_mul(v64);
			v69 = v92.wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v69);
			v75 = v69.wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v76 = 2u64.wrapping_mul(v64);
			if ((16u64 < v76)) {
				v114 = 16u64;
				'l20: loop {
					v115 = v114.wrapping_mul(2u64);
					if v93 {
						if ((v115 < v76)) {
							v114 = v115;
							continue 'l20;
						} else {
							v117 = v115;
							break 'b21;
						}
					} else {
						v117 = v115;
						break 'b21;
					}
				}
			} else {
				v117 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v75);
		v120 = 4u64.wrapping_mul(v117);
		v124 = v75.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v124);
		v130 = v124.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v139, v140) = (0u32, v130);
		'l24: loop {
			'b29: {
				v141 = (v139 < v42);
				if v141 {
					v148 = i9eaada7e1fd6d192(cx, fp.wrapping_add(2560), v25[0], v25[1], a0, v139);
					v151 = v148;
					break 'b29;
				} else {
					v151 = v141;
					break 'b29;
				}
			}
			'b32: {
				v155 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v139)) as u64)));
				if v151 {
					v159 = v140;
					break 'b32;
				} else {
					v159 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v155 as u64)) as *mut u64).write_unaligned(v159);
				if v151 {
					v169 = v140.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v172 = v169;
					break 'b35;
				} else {
					v172 = v140;
					break 'b35;
				}
			}
			'b40: {
				if v93 {
					v174 = v139.wrapping_add(1u32);
					if v93 {
						if ((v174 < 16u32)) {
							(v139, v140) = (v174, v172);
							continue 'l24;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				} else {
					break 'b40;
				}
			}
			v143 = a0.wrapping_add(632u64);
			(((v143 as u64)) as *mut u32).write_unaligned(((v117.wrapping_sub(1u64) as u32)));
			v182 = 0u32;
			'l43: loop {
				'b48: {
					v184 = 776u32.wrapping_add(16u32.wrapping_mul(v182));
					(((a0.wrapping_add(((v184 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v184.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v184.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v184.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v93 {
						v215 = v182.wrapping_add(1u32);
						if v93 {
							if ((v215 < 16u32)) {
								v182 = v215;
								continue 'l43;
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
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(1032u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(1036u64) as u64)) as *mut u32).write_unaligned(0u32);
				v211 = a0.wrapping_add(320u64);
				(((v211 as u64)) as *mut u64).write_unaligned(v172.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `src_place`, called.
pub(super) unsafe extern "C" fn i074b4f8fd0da6001(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v36: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v59: R<2>;
	let mut v64: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v97: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v68: R<2>;
	v0 = k;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v12); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v21 = lda_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33) = (v0, v14, v23);
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = clt_r(v32, v29);
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b10: {
						v45 = ceq_r(v32, v16);
						v46 = and_r(v40, v45);
						v47 = bic_r(v40, v46);
						v48 = any(&v47);
						if v48 {
							v53 = clt_r(sub_r(v29, v32), a4);
							v54 = bic_r(v47, v53);
							v56 = bsl_r(v54, add_r(v32, a4), v29);
							(v61, v62, v63) = (v47, v32, v56);
							'l9: loop {
								'b17: {
									v64 = any(&v61);
									if v64 {
										v71 = clt_r(v62, v63);
										v72 = and_r(v61, v71);
										v73 = any(&v72);
										if v73 {
											v77 = R(core::array::from_fn(|r| vshlq_u32(add_r(v62, v63).0[r], vdupq_n_s32(-1))));
											v82 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v77)), R([vdupq_n_u32(0); 2]))), v72);
											v83 = i99616313cf067aa1(cx, fp.wrapping_add(19456), v72[0], v72[1], a0[0], a0[1], a0[2], a0[3], v82[0], v82[1], v21[0], v21[1]);
											v84 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v85 = ceq_r(v83, splat((0i64 as i32) as u32));
											v89 = orr_r(v84, and_r(v85, clt_r(v82, v21)));
											v90 = and_r(v72, v89);
											v91 = bic_r(v72, v89);
											v93 = bsl_r(v90, add_r(v77, splat(1u32 as u32)), v62);
											v94 = bsl_r(v91, v77, v63);
											(v61, v62, v63) = (v72, v93, v94);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v68 = bsl_r(v47, add_r(v33, sub_r(v62, v32)), v33);
								v59 = v68;
								break 'b10;
							}
						} else {
							v59 = v33;
							break 'b10;
						}
					}
					if v41 {
						v97 = add_r(v32, a4);
						(v31, v32, v33) = (v40, v97, v59);
						continue 'l1;
					} else {
						v36 = v59;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `k0_pass_header_items_inner`, called.
pub(super) unsafe extern "C" fn i0764c56cfb699cb1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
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
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `rr_child`, called.
pub(super) unsafe extern "C" fn i07893af8a51f01f5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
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
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v0);
	v13 = add64(a0, splat64(40u64 as u64));
	v14 = lda_u64(v11, v0);
	v15 = if748fbbf0d045cec(cx, fp.wrapping_add(2560), v0[0], v0[1], v12[0], v12[1], v12[2], v12[3], v13[0], v13[1], v13[2], v13[3], v14[0], v14[1], v14[2], v14[3], a1[0], a1[1]);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = ief1c5a36befb01a3(cx, fp.wrapping_add(2560), v30[0], v30[1], a0[0], a0[1], a0[2], a0[3], v18[0], v18[1]);
					v39 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = i36a47223d6f537ff(cx, fp.wrapping_add(1536), v43[0], v43[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v18[0], v18[1]);
						(v17, v18, v19, v20) = (v43, v47, v41, v42);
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

