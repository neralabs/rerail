//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `clif_f17_parent`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib80970b523b80573(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v69: R<2>;
	let mut v81: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	'b5: {
		v2 = k;
		v14 = 0u32;
		v17 = (l64(a0)[first(&v2) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = (l64(a1)[first(&v2) & 7] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a2)[first(&v2) & 7] as u64);
		v28 = eq64(a2, splat64(v26 as u64));
		v29 = bic_r(v2, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			'b7: {
				v33 = i29f5d4e88567486b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
				v35 = lo::<2, 4>(shr64(v33, (32u64 as u32) % 64));
				v36 = lo::<2, 4>(v33);
				v41 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
				v44 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v41)), v36);
				v45 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v35, v44, 1u32);
				v46 = lo::<2, 4>(v45);
				v47 = cge_r(v46, splat(240u32 as u32));
				v50 = and_r(v47, cne_r(v46, splat(255u32 as u32)));
				v51 = bic_r(v2, v50);
				v53 = bsl_r(v51, splat(0u32 as u32), sub_r(v46, splat(239u32 as u32)));
				v54 = sub_r(a3, v53);
				v56 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v35, sub_r(v44, v53), 1u32);
				v57 = lo::<2, 4>(v56);
				v59 = ceq_r(v57, splat(255u32 as u32));
				v60 = and_r(v2, v59);
				v61 = any(&v60);
				if v61 {
					(v78, v79, v80) = (v60, v60, splat(v14 as u32));
					'l6: loop {
						v81 = any(&v78);
						if v81 {
							v83 = iota(cx.lid0 % 32);
							v84 = (words2(v83)[first(&v78) & 7] as u32);
							v86 = ceq_r(v83, splat(v84 as u32));
							v87 = and_r(v78, v86);
							v88 = (l64(a0)[first(&v87) & 7] as u64);
							v89 = (l64(a1)[first(&v87) & 7] as u64);
							v90 = (l64(a2)[first(&v87) & 7] as u64);
							v91 = (words2(v54)[first(&v87) & 7] as u32);
							v92 = i2a778c0558adeb52(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v87, v88, v89, v90, 4u32, v91);
							v93 = bsl_r(v87, splat(v92 as u32), v80);
							v94 = bic_r(v78, v87);
							(v78, v79, v80) = (v94, v87, v93);
							continue 'l6;
						} else {
							v96 = bsl_r(v60, v80, v57);
							v69 = v96;
							break 'b7;
						}
					}
				} else {
					v69 = v57;
					break 'b7;
				}
			}
			v70 = ceq_r(v69, splat(0u32 as u32));
			v73 = orr_r(v70, cgt_r(v69, v54));
			v74 = bic_r(v2, v73);
			v76 = bsl_r(v74, sub_r(v54, v69), splat(4294967295u32 as u32));
			v65 = v76;
			break 'b5;
		} else {
			v63 = if136a268b82c21b7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, v21, v26, a3);
			v65 = v63;
			break 'b5;
		}
	}
	return v65;
}

/// `sk_estimate`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib80f3dec3c1b7f36(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v8: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v54: u64;
	let mut v58: u64;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v69: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v70: bool;
	let mut v73: R<4>;
	let mut v75: R<4>;
	'b5: {
		v8 = k;
		v17 = eq64(a2, splat64(0u64 as u64));
		v18 = and_r(v8, v17);
		v19 = bic_r(v8, v18);
		v20 = any(&v19);
		if v20 {
			'b8: {
				v23 = eq64(a0, splat64(0u64 as u64));
				v24 = bic_r(v19, v23);
				v25 = any(&v24);
				if v25 {
					'b9: {
						v30 = cgt_r(a1, splat(0u32 as u32));
						v31 = 2u64.wrapping_mul(51756994932945512u64);
						v35 = and_r(v30, ge64(mul64(splat64(1280u64 as u64), a0), splat64(v31 as u64)));
						v36 = and_r(v24, v35);
						v37 = bic_r(v24, v35);
						v38 = any(&v36);
						if v38 {
							v54 = (((256u64 & 0u64.wrapping_sub(256u64))).leading_zeros() as u64);
							v58 = ((63u32.wrapping_sub(((v54 as u32))) as u64)).wrapping_shl(30u64 as u32);
							v60 = i4253b1f060b58c5c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v36, cat_w(a1, R([vdupq_n_u32(0); 2])));
							v62 = mul64(sub64(splat64(v58 as u64), v60), splat64(11629080u64 as u64));
							v66 = bsl_w(v36, shr64(add64(v62, splat64(1u64.wrapping_shl(45u64 as u32) as u64)), (46u64 as u32) % 64), a2);
							v69 = v66;
							break 'b9;
						} else {
							v69 = a2;
							break 'b9;
						}
					}
					v70 = any(&v37);
					if v70 {
						v73 = add64(splat64(51756994932945512u64 as u64), shr64(a0, 1));
						v75 = bsl_w(v37, bsl_w(v37, { let w0 = l64(v73); let w1 = l64(a0); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), v69);
						v41 = v75;
						break 'b8;
					} else {
						v41 = v69;
						break 'b8;
					}
				} else {
					v41 = a2;
					break 'b8;
				}
			}
			v43 = lt64(v41, splat64(1u64 as u64));
			v44 = bic_r(v19, v43);
			v46 = lt64(a2, v41);
			v47 = bic_r(v44, v46);
			v50 = bsl_w(v19, bsl_w(v44, bsl_w(v47, v41, a2), splat64(1u64 as u64)), splat64(0u64 as u64));
			v28 = v50;
			break 'b5;
		} else {
			v28 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v28;
}

/// `sk_label_slot`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib81e81f010bca826(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v42: R<2>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = iac931384489f5fc6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<2, 4>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64))), splat64(0u64 as u64));
			v28 = ld_u64((0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v19, v20), 16);
			v29 = ne64(v28, splat64((-1i64 as i64) as u64));
			v30 = v29;
			v31 = and_r(v19, v30);
			v32 = ld_u64(base_on(&v31, 0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)), ix_on(v31, v20), 16);
			v35 = and_r(v29, ne64(v32, a1));
			v36 = and_r(v19, v35);
			v37 = any(&v36);
			if v37 {
				v42 = bsl_r(v36, and_r(add_r(v20, splat(1u32 as u32)), splat(v13 as u32)), v20);
				(v19, v20) = (v36, v42);
				continue 'l1;
			} else {
				return v20;
			}
		} else {
			return v20;
		}
	}
}

/// `clif_tape_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib82a2f60989276a1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v17: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v39: R<2>;
	let mut v28: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b3: {
		v0 = k;
		v14 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 17u32)) {
			v17 = ie069eb2549919da5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			v22 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v24 = clt_r(v17, splat(v22 as u32));
			v25 = bic_r(v0, v24);
			v26 = bsl_r(v25, splat(v22 as u32), v17);
			v39 = v26;
			break 'b3;
		} else {
			v28 = i058cae35b3a99376(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			v33 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v35 = clt_r(v28, splat(v33 as u32));
			v36 = bic_r(v0, v35);
			v37 = bsl_r(v36, splat(v33 as u32), v28);
			v39 = v37;
			break 'b3;
		}
	}
	return v39;
}

/// `k0_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib8573bce7bf8e977(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v29: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v43: R<4>;
	let mut v49: R<4>;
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
	v21 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v23 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<2, 4>(v21)));
	v29 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v35 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v37 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<2, 4>(v35)));
	v43 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v49 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v55 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v57 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<2, 4>(v55)));
	v58 = fla((cx.fp as u64).wrapping_add(19712), 176);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v23, v29), |j| (((cx.fp as u64).wrapping_add(19712)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(19720), 176);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v37, v43), |j| (((cx.fp as u64).wrapping_add(19720)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(19728), 176);
	{ let i = words2(iota(0)); stj_u64(v1, v57, |j| (((cx.fp as u64).wrapping_add(19728)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(19736), 176);
	{ let i = words2(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(19736)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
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

/// `clif_rel_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib8642ba9eef6514f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u64) -> u64 {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v67: u64;
	let mut v69: u64;
	'b3: {
		v3 = k;
		v18 = (a3 as u32);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = 0u64;
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = (v18 & v44);
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = v55.wrapping_add(v45.wrapping_shl(2u32 as u32));
			v60 = (((a0.wrapping_add(((v57 as u64))) as u64)) as *const u32).read_unaligned();
			v64 = (((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v65 = v64.wrapping_sub(v60);
			v67 = ((v60 as u64)).wrapping_shl(32u64 as u32);
			v69 = (v67 | ((v65 as u64)));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `layer_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib8653624513351ac(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: i64;
	let mut v36: i64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v44: i64;
	let mut v47: i64;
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
			v32 = i8803d78fb8fd4cba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, a1.wrapping_sub(v20), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i53b1e8312d7369ba(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = (v38 as i64);
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i11d0d137c727d9d0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i8bc2900c67faede5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `enc_stats`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib88dbf8fec22ad0f(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v0: R<2>;
	let mut v28: i64;
	let mut v32: i64;
	let mut v36: u64;
	let mut v40: i64;
	let mut v44: u64;
	let mut v48: i64;
	let mut v52: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: i64;
	let mut v68: i64;
	let mut v72: i64;
	let mut v73: u64;
	v0 = k;
	v28 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const i64).read_unaligned();
	v32 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
	v36 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
	v40 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
	v44 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
	v52 = (((a0.wrapping_add(((a1.wrapping_add(48u32) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = (((a0.wrapping_add(((a1.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	v60 = (((a0.wrapping_add(((a1.wrapping_add(60u32) as u64))) as u64)) as *const u32).read_unaligned();
	v64 = (((a0.wrapping_add(((a1.wrapping_add(64u32) as u64))) as u64)) as *const i64).read_unaligned();
	v68 = (((a0.wrapping_add(((a1.wrapping_add(72u32) as u64))) as u64)) as *const i64).read_unaligned();
	v72 = (((a0.wrapping_add(((a1.wrapping_add(80u32) as u64))) as u64)) as *const i64).read_unaligned();
	v73 = (cx.fp as u64).wrapping_add(3584);
	(((v73.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v28);
	(((v73.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v32);
	(((v73.wrapping_add(16u64) as u64)) as *mut i64).write_unaligned(v64);
	(((v73.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(v68);
	(((v73.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned(v72);
	(((v73.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v36);
	(((v73.wrapping_add(48u64) as u64)) as *mut i64).write_unaligned(v40);
	(((v73.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v44);
	(((v73.wrapping_add(64u64) as u64)) as *mut i64).write_unaligned(v48);
	(((v73.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v52);
	(((v73.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v56);
	(((v73.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v60);
	return ;
}

/// `po_added`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib8acb4dddd003053(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b3: {
		v2 = k;
		v10 = lda_u64(a0, v2);
		v11 = i80773521b250bf55(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v10, 65536u64);
		v13 = lda_u64(add64(a0, splat64(16u64 as u64)), v2);
		v14 = add64(v11, v13);
		v16 = lt64(v14, v11);
		v17 = bic_r(v2, v16);
		v18 = bsl_w(v17, v14, splat64(18446744073709551615u64 as u64));
		v19 = ge64(splat64(4294967295u64 as u64), a2);
		v22 = and_r(v19, ge64(splat64(4294967295u64 as u64), v18));
		v23 = and_r(v2, v22);
		v25 = shr64(mul64(a2, v18), (16u64 as u32) % 64);
		v26 = bic_r(v2, v23);
		v27 = any(&v26);
		if v27 {
			v30 = ge64(a2, v18);
			v31 = bic_r(v26, v30);
			v32 = bsl_w(v31, v18, a2);
			v33 = bsl_w(v31, a2, v18);
			v35 = ifadd7b84a7a7633c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v26, shr64(v32, (16u64 as u32) % 64), v33);
			v36 = bsl_w(v26, v35, v25);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v25;
			break 'b3;
		}
	}
	v40 = add64(a1, v39);
	v42 = lt64(v40, a1);
	v43 = bic_r(v2, v42);
	v44 = bsl_w(v43, v40, splat64(18446744073709551615u64 as u64));
	v46 = lda_u64(add64(a0, splat64(32u64 as u64)), v2);
	v47 = i80773521b250bf55(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v46, 65536u64);
	v48 = add64(v44, v47);
	v50 = lt64(v48, v44);
	v51 = bic_r(v2, v50);
	return bsl_w(v51, v48, splat64(18446744073709551615u64 as u64));
}

/// `ranged_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib94cdf8b7644dd99(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v43: i64;
	let mut v45: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v80: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v94: R<4>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<2, 4>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
				v52 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
				v85 = if0e4079113324bd7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<2, 4>(cat_w(v88, R([vdupq_n_u32(0); 2]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = icaaa79d7efd037b0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `consolidate_encsum_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib96e5a5fd31d1730(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v58: u32;
	let mut v56: u32;
	'b3: {
		v3 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14336);
		ie6c0bb9264eb0079(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v16 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v23);
		v25 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v24, v20);
		v27 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v33);
		v35 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(28928);
		i631850ca9559c62b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v34, v13, v39);
		v42 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v58 = 0u32;
			break 'b3;
		} else {
			v56 = v47.wrapping_mul(v45).wrapping_mul(6u32);
			v58 = v56;
			break 'b3;
		}
	}
	return v58;
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib970b9d8641e5340(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
	v16 = lda_u32(add64(a2, splat64(220u64 as u64)), v1);
	v19 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v16, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v21, v22) = (v1, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v21);
			if v23 {
				v31 = clt_r(v22, v19);
				v32 = and_r(v21, v31);
				v33 = any(&v32);
				if v33 {
					v37 = bsl_r(v32, mul_r(v22, splat(2u32 as u32)), v22);
					(v21, v22) = (v32, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = ib5a9654e43e9913d(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a1, v14, v22, a3);
		sta_u64(add64(a1, cat_w(v25, R([vdupq_n_u32(0); 2]))), v1, splat64(0u64 as u64));
		return ;
	}
}

/// `fx_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ib9a7520307c2cc58(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	'b5: {
		v0 = k;
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v27 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
				v28 = cne_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = and_r(v0, v29);
				v31 = R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-3))));
				v33 = lda_u32(add64(a1, splat64(36u64 as u64)), v30);
				v36 = and_r(v28, ceq_r(v31, v33));
				v37 = and_r(v0, v36);
				v38 = bic_r(v0, v36);
				v39 = any(&v37);
				if v39 {
					v45 = and_r(v27, splat(7));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(v9 as u32);
					break 'b6;
				}
			}
			v49 = bsl_r(v38, splat(4294967295u32 as u32), v48);
			v43 = v49;
			break 'b5;
		} else {
			v41 = ia7c5ecb452126170(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, v14, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `merge_encruns_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iba19016810d7a9e6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v105: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: R<4>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v6, v94);
		v96 = bic_r(v6, v95);
		v97 = any(&v96);
		if v97 {
			v108 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v109 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i81444db4c39c0ee1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v63, v66, false);
			v111 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v96, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v96, 216);
			v115 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v116 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v117 = v63.wrapping_add(4u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v118);
			v120 = fla((cx.fp as u64).wrapping_add(35840), 64);
			ief1b1165bfe1b058(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v119, v115);
			v122 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v96, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v96, 64);
			v125 = (((v117 as u64)) as *const u32).read_unaligned();
			v126 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v125);
			v127 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v129 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v130 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v49, v129);
			v131 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v96, 64);
			v133 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v135 = lda_u32(add64(v133, splat64(4u64 as u64)), v96);
			v136 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i84b44fb37cc81e53(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, splat64(v130 as u64), v108, v135);
			v138 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v96, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v96, 104);
			v141 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i40009fbc1c20b9dd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v108, v116, splat64(v126 as u64), v127);
			v143 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v96, 360);
			ic3113739ad7985b9(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v96, v141, v77);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_encwords`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iba27bc5be2aed75a(cx: Cx) {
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
	ic7be598f64fe6727(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_place_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iba9accb60bc9787f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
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
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(56832);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v121 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i81444db4c39c0ee1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v65, v68, true);
			v123 = fla((cx.fp as u64).wrapping_add(59904), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v6, 216);
			v127 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v130);
			v132 = fla((cx.fp as u64).wrapping_add(36864), 64);
			ief1b1165bfe1b058(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v131, v127);
			v134 = fla((cx.fp as u64).wrapping_add(43008), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v6, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v51, v137);
			i803bf3fb1a0c9597(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v120, v128, splat64(v138 as u64), v77, a30, a31, a27);
			return ;
		}
	}
}

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibaae36790eea1864(cx: Cx) {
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
	i106b98203842dbd7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `packed_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibab392304dfcb602(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v25: R<4>;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: u32;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v31: i64;
	let mut v35: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v43: R<4>;
	'b3: {
		v5 = k;
		v10 = i8ce294c2d4db2b58(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i8cde38733617405d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = i8ce294c2d4db2b58(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = i8cde38733617405d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v17, a1);
			v20 = i89042175408ea925(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i89042175408ea925(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibab55ca5b5d3b5fc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = if261bc3164ef659d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = iae4bae836bc3f3c5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wv_xemit`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibafb22d7371642e7(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a4)[first(&v1) & 7] as u64);
		v20 = eq64(a4, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = ne64(a4, splat64(0u64 as u64));
				v27 = and_r(v1, v26);
				v28 = any(&v27);
				if v28 {
					v35 = lda_u64(add64(a0, splat64(192u64 as u64)), v27);
					v37 = lda_u32(add64(a0, splat64(200u64 as u64)), v27);
					v38 = add_r(a5, a6);
					v40 = lda_u64(add64(a0, splat64(176u64 as u64)), v27);
					v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v27);
					i1eb35e3a339b5018(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v27, v35, v37, a4, v38, a3, v44, a2);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v48 = add_r(a6, splat(1u32 as u32));
			v32 = v48;
			break 'b5;
		} else {
			v30 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3, v18, a5, a6);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibb06a19eb8246bbe(cx: Cx) {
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
	iac61dfaca8b82c70(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibb1f8708c2987725(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v15: R<2>;
	let mut v19: u32;
	let mut v30: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v111: u32;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v128: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v30 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v33 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a9), 1);
		v34 = ceq_r(v33, splat(6u32 as u32));
		v37 = orr_r(v34, ceq_r(v33, splat(8u32 as u32)));
		v38 = and_r(v3, v37);
		v39 = any(&v38);
		if v39 {
			v41 = ie68eee930a5f7ee8(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v38, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
			(v44, v45) = (v38, v41);
			break 'b3;
		} else {
			(v44, v45) = (v15, splat(v19 as u32));
			break 'b3;
		}
	}
	'b8: {
		v46 = bic_r(v3, v44);
		v47 = any(&v46);
		if v47 {
			'b11: {
				v49 = a7.wrapping_add(324u64);
				v50 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v50 as u32), a8), splat(0u32 as u32))));
				v57 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v46, v54), 1);
				v59 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v61 = add_r(splat(v59 as u32), mul_r(splat(4u32 as u32), v57));
				v64 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v46, v61), 1);
				v65 = add_r(v64, splat(20u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v46, v65), 1);
				v70 = ceq_r(v68, splat(0u32 as u32));
				v71 = and_r(v46, v70);
				v72 = any(&v71);
				if v72 {
					v77 = ceq_r(v33, splat(3u32 as u32));
					v80 = orr_r(v77, ceq_r(v33, splat(4u32 as u32)));
					v81 = and_r(v71, v80);
					v82 = bsl_r(v81, splat(1u32 as u32), v45);
					v83 = orr_r(v44, v81);
					v84 = bic_r(v71, v83);
					v85 = any(&v84);
					if v85 {
						'b16: {
							v93 = cne_r(v33, splat(1u32 as u32));
							v96 = and_r(v93, cne_r(v33, splat(2u32 as u32)));
							v97 = and_r(v84, v96);
							v98 = any(&v97);
							if v98 {
								v101 = ie68eee930a5f7ee8(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v97, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
								v102 = bsl_r(v97, v101, v82);
								v103 = orr_r(v83, v97);
								(v106, v107) = (v103, v102);
								break 'b16;
							} else {
								(v106, v107) = (v83, v82);
								break 'b16;
							}
						}
						v108 = bic_r(v84, v106);
						v109 = any(&v108);
						if v109 {
							v111 = (((v49 as u64)) as *const u32).read_unaligned();
							v115 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v111 as u32), a8), splat(1u32 as u32))));
							v118 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v108, v115), 1);
							v119 = fla((cx.fp as u64).wrapping_add(10240), 176);
							v120 = fla((cx.fp as u64).wrapping_add(15872), 176);
							iaa298b69769a319c(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v108, splat64(a0 as u64), a2, v118, a3, v30);
							v122 = fla((cx.fp as u64).wrapping_add(47616), 176);
							cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(47616), &v108, 176);
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(15872), &v108, 176);
							v128 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v118), splat(0u32 as u32))));
							v131 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v108, v128), 1);
							v133 = i24a6342bd40caa72(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v108, splat64(a1 as u64), v119, v131, splat64(a7 as u64), a8, a9);
							v134 = bsl_r(v108, v133, v107);
							v135 = orr_r(v106, v108);
							(v88, v89) = (v135, v134);
							break 'b11;
						} else {
							(v88, v89) = (v106, v107);
							break 'b11;
						}
					} else {
						(v88, v89) = (v83, v82);
						break 'b11;
					}
				} else {
					(v88, v89) = (v44, v45);
					break 'b11;
				}
			}
			v90 = bic_r(v46, v88);
			v91 = any(&v90);
			if v91 {
				'b21: {
					v139 = ceq_r(v33, splat(1u32 as u32));
					v140 = and_r(v90, v139);
					v141 = any(&v140);
					if v141 {
						v144 = fla((cx.fp as u64).wrapping_add(38144), 288);
						ifa7c731a43dc70a0(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v140, a0, a1, a4, a7, a8, a6, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
						v146 = fla((cx.fp as u64).wrapping_add(76288), 288);
						cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(76288), &v140, 288);
						v148 = fla((cx.fp as u64).wrapping_add(47616), 288);
						cpyb((cx.fp as u64).wrapping_add(47616), (cx.fp as u64).wrapping_add(38144), &v140, 288);
						v150 = fla((cx.fp as u64).wrapping_add(9984), 288);
						cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(47616), &v140, 288);
						v152 = i373b168c1cdf6109(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v140, v150, a9);
						v153 = bsl_r(v140, v152, v89);
						v154 = orr_r(v88, v140);
						(v157, v158) = (v154, v153);
						break 'b21;
					} else {
						(v157, v158) = (v88, v89);
						break 'b21;
					}
				}
				v159 = bic_r(v90, v157);
				v160 = any(&v159);
				if v160 {
					'b26: {
						v163 = ceq_r(v33, splat(2u32 as u32));
						v164 = and_r(v159, v163);
						v165 = any(&v164);
						if v165 {
							v168 = fla((cx.fp as u64).wrapping_add(19200), 4);
							{ let i = words2(iota(0)); stj_u32(v164, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v170 = fla((cx.fp as u64).wrapping_add(19456), 4);
							{ let i = words2(iota(0)); stj_u32(v164, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(19456)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v172 = fla((cx.fp as u64).wrapping_add(38144), 288);
							ifa7c731a43dc70a0(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v164, a0, a1, a4, a7, a8, a6, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
							v174 = fla((cx.fp as u64).wrapping_add(76288), 288);
							cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(76288), &v164, 288);
							v176 = fla((cx.fp as u64).wrapping_add(47616), 288);
							cpyb((cx.fp as u64).wrapping_add(47616), (cx.fp as u64).wrapping_add(38144), &v164, 288);
							v178 = fla((cx.fp as u64).wrapping_add(19712), 288);
							cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(47616), &v164, 288);
							v180 = i3a0a1f15ec950ca0(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v164, v178, a9, v168, v170);
							v181 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(4 * r))));
							v182 = bsl_r(v164, v181, v158);
							v183 = orr_r(v157, v164);
							(v186, v187) = (v183, v182);
							break 'b26;
						} else {
							(v186, v187) = (v157, v158);
							break 'b26;
						}
					}
					v188 = bic_r(v159, v186);
					v189 = any(&v188);
					if v189 {
						v191 = ceq_r(v33, splat(3u32 as u32));
						v194 = orr_r(v191, ceq_r(v33, splat(4u32 as u32)));
						v195 = and_r(v188, v194);
						v196 = bsl_r(v195, splat(1u32 as u32), v187);
						v197 = orr_r(v186, v195);
						v198 = bic_r(v188, v197);
						v199 = any(&v198);
						if v199 {
							v202 = ie68eee930a5f7ee8(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v198, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
							v203 = bsl_r(v198, v202, v196);
							v75 = v203;
							break 'b8;
						} else {
							v75 = v196;
							break 'b8;
						}
					} else {
						v75 = v187;
						break 'b8;
					}
				} else {
					v75 = v158;
					break 'b8;
				}
			} else {
				v75 = v89;
				break 'b8;
			}
		} else {
			v75 = v45;
			break 'b8;
		}
	}
	return v75;
}

/// `ic_run_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibb2b3433b71769e4(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v7: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u64;
	'b3: {
		v7 = k;
		v15 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v17)) {
			v21 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v21;
			break 'b3;
		} else {
			'b6: {
				v23 = iaba1806b1c341d09(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v7, a0);
				v24 = (a1 as u64);
				v25 = (v15 as u64);
				v26 = v24.wrapping_mul(v25);
				if ((v15 == 0u32)) {
					v34 = 0u64;
					break 'b6;
				} else {
					if ((v15 >= 64u32)) {
						v57 = (!0u64);
						v34 = v57;
						break 'b6;
					} else {
						v60 = 1u64.wrapping_shl(v25 as u32).wrapping_sub(1u64);
						v34 = v60;
						break 'b6;
					}
				}
			}
			v36 = (v26.wrapping_shr(6u64 as u32) as u32);
			v38 = (((v26 & 63u64)) as u32);
			v39 = 8u32.wrapping_mul(v36);
			v42 = (((v23.wrapping_add(((v39 as u64))) as u64)) as *const u64).read_unaligned();
			v46 = (((v23.wrapping_add(((v39.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
			v48 = v42.wrapping_shr(((v38 as u64)) as u32);
			v49 = v46.wrapping_shl(1u64 as u32);
			v55 = (((((v48 | v49.wrapping_shl(((63u32.wrapping_sub(v38) as u64)) as u32))) & v34)) as u32);
			v29 = v55;
			break 'b3;
		}
	}
	return v29;
}

/// `ukl_blocks`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibb375ea445b67b06(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<2>;
	let mut v43: u64;
	v0 = k;
	v43 = (cx.fp as u64).wrapping_add(10752);
	(((v43.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v43.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v43.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v43.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a3);
	(((v43.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(a4);
	(((v43.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(a5);
	(((v43.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v43.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(a7);
	(((v43.wrapping_add(64u64) as u64)) as *mut u64).write_unaligned(a8);
	(((v43.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(a9);
	(((v43.wrapping_add(80u64) as u64)) as *mut u64).write_unaligned(a10);
	(((v43.wrapping_add(88u64) as u64)) as *mut u64).write_unaligned(a11);
	(((v43.wrapping_add(96u64) as u64)) as *mut u64).write_unaligned(a12);
	(((v43.wrapping_add(104u64) as u64)) as *mut u64).write_unaligned(a13);
	(((v43.wrapping_add(112u64) as u64)) as *mut u64).write_unaligned(a14);
	(((v43.wrapping_add(120u64) as u64)) as *mut u64).write_unaligned(a15);
	(((v43.wrapping_add(128u64) as u64)) as *mut u64).write_unaligned(a16);
	(((v43.wrapping_add(136u64) as u64)) as *mut u64).write_unaligned(a17);
	(((v43.wrapping_add(144u64) as u64)) as *mut u64).write_unaligned(a18);
	(((v43.wrapping_add(152u64) as u64)) as *mut u64).write_unaligned(a19);
	(((v43.wrapping_add(160u64) as u64)) as *mut u64).write_unaligned(a20);
	return ;
}

/// `live_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibbc9a354c1ea61f3(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v7: u32;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v16: R<2>;
	let mut v35: R<4>;
	let mut v39: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v67: R<4>;
	let mut v68: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v79: R<4>;
	let mut v83: R<4>;
	let mut v76: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v7 = 0u32;
	(v9, v10, v11, v12, v13) = (v0, splat(a1 as u32), splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v14 = any(&v9);
			if v14 {
				v20 = cne_r(v10, splat(4294967295u32 as u32));
				v21 = and_r(v9, v20);
				v22 = any(&v21);
				if v22 {
					'b9: {
						v25 = fla((cx.fp as u64).wrapping_add(7680), 80);
						v26 = fla((cx.fp as u64).wrapping_add(10240), 80);
						v27 = (l64(a0)[first(&v21) & 7] as u64);
						v29 = eq64(a0, splat64(v27 as u64));
						v30 = bic_r(v21, v29);
						v31 = any(&v30);
						if v31 {
							ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v21, a0, v10);
							v35 = fla((cx.fp as u64).wrapping_add(22528), 80);
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22528), &v21, 80);
							break 'b9;
						} else {
							i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v21, v27, v10);
							v39 = fla((cx.fp as u64).wrapping_add(22528), 80);
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22528), &v21, 80);
							break 'b9;
						}
					}
					'b14: {
						cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v21, 80);
						v44 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v45 = bsl_r(v21, v44, v11);
						v46 = i90b2cdebdcd1b1e2(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v21, a0, v25, a2);
						v47 = cne_r(v46, splat(4294967295u32 as u32));
						v48 = v47;
						v49 = and_r(v21, v48);
						v50 = any(&v49);
						if v50 {
							'b17: {
								v52 = i33371c578793892a(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v49, a0, splat(a1 as u32), v46);
								v53 = cne_r(v52, splat(4294967295u32 as u32));
								v54 = v53;
								v55 = and_r(v49, v54);
								v56 = any(&v55);
								if v56 {
									'b18: {
										v67 = fla((cx.fp as u64).wrapping_add(20224), 80);
										v68 = (l64(a0)[first(&v55) & 7] as u64);
										v70 = eq64(a0, splat64(v68 as u64));
										v71 = bic_r(v55, v70);
										v72 = any(&v71);
										if v72 {
											ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v55, a0, v52);
											v79 = fla((cx.fp as u64).wrapping_add(32256), 80);
											cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(32256), &v55, 80);
											break 'b18;
										} else {
											i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v55, v68, v52);
											v83 = fla((cx.fp as u64).wrapping_add(32256), 80);
											cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(32256), &v55, 80);
											break 'b18;
										}
									}
									v86 = ib33bad4290825e00(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v55, a0, splat(a1 as u32), v52, v67, v46);
									v87 = bsl_r(v55, v86, v53);
									v75 = v87;
									break 'b17;
								} else {
									v75 = v53;
									break 'b17;
								}
							}
							v76 = bsl_r(v49, v75, v47);
							v59 = v76;
							break 'b14;
						} else {
							v59 = v47;
							break 'b14;
						}
					}
					v60 = v59;
					v61 = and_r(v21, v60);
					v62 = bsl_r(v61, v46, v12);
					v63 = orr_r(v13, v61);
					v64 = bic_r(v21, v63);
					v65 = bsl_r(v64, v45, v10);
					(v9, v10, v11, v12, v13) = (v64, v65, v45, v62, v63);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v16 = bic_r(v0, v13);
		return bsl_r(v16, splat(4294967295u32 as u32), v12);
	}
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibbdf26fce4914c27(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = i89042175408ea925(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, a0, v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `runs_claim`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibbe556a4768894cb(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v21: u32;
	let mut v23: R<2>;
	'b5: {
		v3 = k;
		v8 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v10 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v11 = (words2(v10)[first(&v3) & 7] as u32);
		v12 = v11.wrapping_add(a1);
		if ((v12 > v8)) {
			'b6: {
				v15 = a0.wrapping_add(340u64);
				if ((v11 > v8)) {
					v21 = v11;
					break 'b6;
				} else {
					v21 = v8;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let x = (v12.wrapping_sub(v21) as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			v25 = 4294967295u32;
			break 'b5;
		} else {
			v25 = v11;
			break 'b5;
		}
	}
	return v25;
}

/// `named_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibc6b566c357f6088(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: u32;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v85: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v72: R<4>;
	let mut v75: u32;
	let mut v95: u32;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(7424), 12);
	zrob((cx.fp as u64).wrapping_add(7424), &v0, 12);
	v17 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v17, |j| (((cx.fp as u64).wrapping_add(7424)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(7428), 12);
	v21 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v21, |j| (((cx.fp as u64).wrapping_add(7428)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(7432), 12);
	v25 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64).wrapping_add(7432)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
	(v28, v29) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v30 = any(&v0);
			if v30 {
				v32 = 0u32;
				'l4: loop {
					'b10: {
						v33 = fla((cx.fp as u64).wrapping_add(8448), 32);
						v35 = ((v32 as u64)).wrapping_mul(8u64);
						v36 = add64(v33, splat64(v35 as u64));
						v37 = lda_u64(a1, v0);
						v38 = lo::<2, 4>(v37);
						v40 = ((v28 as u64)).wrapping_mul(4u64);
						v42 = ld_u32(((cx.fp as u64).wrapping_add(7424).wrapping_add((v40 as u64))) as *const u8, iota(0), 12);
						v43 = add_r(v42, splat(v32 as u32));
						v44 = i33371c578793892a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v38, a2);
						v45 = fla((cx.fp as u64).wrapping_add(17152), 80);
						v46 = (l64(a0)[first(&v0) & 7] as u64);
						v48 = eq64(a0, splat64(v46 as u64));
						v49 = bic_r(v0, v48);
						v50 = any(&v49);
						if v50 {
							ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v44);
							v65 = fla((cx.fp as u64).wrapping_add(29184), 80);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v0, 80);
							break 'b10;
						} else {
							i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, v46, v44);
							v69 = fla((cx.fp as u64).wrapping_add(29184), 80);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v0, 80);
							break 'b10;
						}
					}
					v72 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, v45, a2, v43);
					{ let i = words2(iota(0)); stj_u64(v0, v72, |j| (((cx.fp as u64).wrapping_add(8448).wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					if v30 {
						v75 = v32.wrapping_add(1u32);
						if v30 {
							if ((v75 < 4u32)) {
								v32 = v75;
								continue 'l4;
							} else {
								break 'b5;
							}
						} else {
							break 'b5;
						}
					} else {
						break 'b5;
					}
				}
			} else {
				break 'b5;
			}
		}
		'b11: {
			v53 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
			v54 = lo::<2, 4>(v53);
			v55 = fla((cx.fp as u64).wrapping_add(8448), 32);
			v56 = fla((cx.fp as u64).wrapping_add(9472), 12);
			v57 = i1b243ff4b7db06c1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v54, v55, v56);
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = any(&v59);
			if v60 {
				v85 = bsl_r(v59, orr_r(v29, splat(1u32.wrapping_shl(v28 as u32) as u32)), v29);
				v88 = add64(a3, splat64((((v28 as u64)).wrapping_mul(4u64)) as u64));
				v89 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 12);
				sta_u32(v88, v59, v89);
				v93 = v85;
				break 'b11;
			} else {
				v93 = v29;
				break 'b11;
			}
		}
		if v30 {
			v95 = v28.wrapping_add(1u32);
			if v30 {
				if ((v95 < 3u32)) {
					(v28, v29) = (v95, v93);
					continue 'l1;
				} else {
					return v93;
				}
			} else {
				return v93;
			}
		} else {
			return v93;
		}
	}
}

/// `tr_spec`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibc772c1e540dfb08(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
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
	let mut v69: u32;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v112: u32;
	let mut v91: u32;
	let mut v83: u32;
	let mut v81: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v116: bool;
	let mut v118: u32;
	let mut v119: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v129: bool;
	let mut v145: u32;
	let mut v506: u32;
	let mut v516: u32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v208: R<2>;
	let mut v209: u32;
	let mut v210: u32;
	let mut v211: u32;
	let mut v212: bool;
	let mut v527: u32;
	let mut v152: u32;
	let mut v216: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v159: u32;
	let mut v160: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v537: u32;
	let mut v545: u32;
	let mut v197: u32;
	let mut v165: u32;
	let mut v166: u32;
	let mut v171: u32;
	let mut v229: u32;
	let mut v169: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v230: bool;
	let mut v176: u32;
	let mut v227: u32;
	let mut v257: bool;
	let mut v254: bool;
	let mut v238: u32;
	let mut v260: bool;
	let mut v263: bool;
	let mut v247: u32;
	let mut v248: u32;
	let mut v249: bool;
	let mut v308: bool;
	let mut v302: u8;
	let mut v303: u32;
	let mut v305: bool;
	let mut v267: bool;
	let mut v268: u32;
	let mut v274: u8;
	let mut v276: bool;
	let mut v277: u32;
	let mut v322: bool;
	let mut v320: bool;
	let mut v326: bool;
	let mut v329: bool;
	let mut v279: u32;
	let mut v283: bool;
	let mut v310: u32;
	let mut v311: bool;
	let mut v286: bool;
	let mut v289: bool;
	let mut v313: u32;
	let mut v316: u32;
	let mut v318: bool;
	let mut v336: u32;
	let mut v338: bool;
	let mut v341: bool;
	let mut v429: bool;
	let mut v353: bool;
	let mut v350: bool;
	let mut v437: u32;
	let mut v445: u32;
	let mut v356: bool;
	let mut v359: bool;
	let mut v392: bool;
	let mut v455: u32;
	let mut v456: u32;
	let mut v343: u32;
	let mut v344: u32;
	let mut v345: bool;
	let mut v402: u8;
	let mut v403: u32;
	let mut v405: bool;
	let mut v408: u32;
	let mut v468: u32;
	let mut v495: u64;
	let mut v363: bool;
	let mut v364: u32;
	let mut v371: u8;
	let mut v373: bool;
	let mut v374: u32;
	let mut v411: bool;
	let mut v474: u64;
	let mut v477: u32;
	let mut v502: u32;
	let mut v415: bool;
	let mut v418: bool;
	let mut v480: u32;
	let mut v376: u32;
	let mut v380: bool;
	let mut v383: bool;
	let mut v386: bool;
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
									v69 = 0u32;
									'l21: loop {
										'b33: {
											v74 = a3.wrapping_add(((64u32.wrapping_add(v52.wrapping_mul(16u32)).wrapping_add(v69) as u64)));
											v78 = (((a0.wrapping_add(((v54.wrapping_add(v69) as u64))) as u64)) as *const u32).read_unaligned();
											(((v74 as u64)) as *mut u32).write_unaligned(v78);
											if v32 {
												v83 = v69.wrapping_add(4u32);
												if v32 {
													if ((v83 < 16u32)) {
														v69 = v83;
														continue 'l21;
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
										v81 = v52.wrapping_add(1u32);
										v65 = v81;
										break 'b20;
									}
								}
							}
							if v32 {
								v91 = v51.wrapping_add(1u32);
								if v32 {
									if ((v91 < v46)) {
										(v51, v52) = (v91, v65);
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
					'b28: {
						v100 = (((a1.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
						v102 = (((a1.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
						v104 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v106 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v106 != 0u32)) {
							v112 = 1u32;
							break 'b28;
						} else {
							v112 = 0u32;
							break 'b28;
						}
					}
					'b41: {
						if v32 {
							(v114, v115, v116) = (16u32, v61, true);
							'l40: loop {
								'b47: {
									if v32 {
										(v123, v124, v125, v126, v127, v128) = (v6, v12, 0u32, 0u32, v115, v116);
										'l46: loop {
											'b59: {
												v129 = any(&v123);
												if v129 {
													if ((0u32 < v102)) {
														(v136, v137) = (0u32, 4294967295u32);
														'l63: loop {
															'b77: {
																v139 = v100.wrapping_add(8u32.wrapping_mul(v136));
																v142 = (((a1.wrapping_add(((v139 as u64))) as u64)) as *const u32).read_unaligned();
																if ((v142 != a2)) {
																	v152 = v137;
																	break 'b77;
																} else {
																	if v129 {
																		'b101: {
																			v159 = (((a1.wrapping_add(((v139.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v160 = v159.wrapping_shr(16u32 as u32);
																			if v129 {
																				(v165, v166) = (0u32, 0u32);
																				'l100: loop {
																					v169 = v166.wrapping_add(((v160.wrapping_shr(v165 as u32) & 1u32)));
																					if v129 {
																						v176 = v165.wrapping_add(1u32);
																						if v129 {
																							if ((v176 < 32u32)) {
																								(v165, v166) = (v176, v169);
																								continue 'l100;
																							} else {
																								v171 = v169;
																								break 'b101;
																							}
																						} else {
																							v171 = v169;
																							break 'b101;
																						}
																					} else {
																						v171 = v169;
																						break 'b101;
																					}
																				}
																			} else {
																				v171 = 0u32;
																				break 'b101;
																			}
																		}
																		if ((v171 == v114)) {
																			'b129: {
																				if ((v125 == 0u32)) {
																					break 'b129;
																				} else {
																					if ((v160 > v126)) {
																						break 'b129;
																					} else {
																						v152 = v137;
																						break 'b77;
																					}
																				}
																			}
																			if ((v137 == 4294967295u32)) {
																				v152 = v160;
																				break 'b77;
																			} else {
																				if ((v160 < v137)) {
																					v152 = v160;
																					break 'b77;
																				} else {
																					v152 = v137;
																					break 'b77;
																				}
																			}
																		} else {
																			v152 = v137;
																			break 'b77;
																		}
																	} else {
																		v152 = v137;
																		break 'b77;
																	}
																}
															}
															if v129 {
																v197 = v136.wrapping_add(1u32);
																if v129 {
																	if ((v197 < v102)) {
																		(v136, v137) = (v197, v152);
																		continue 'l63;
																	} else {
																		v145 = v152;
																		break 'b59;
																	}
																} else {
																	v145 = v152;
																	break 'b59;
																}
															} else {
																v145 = v152;
																break 'b59;
															}
														}
													} else {
														v145 = 4294967295u32;
														break 'b59;
													}
												} else {
													v145 = 4294967295u32;
													break 'b59;
												}
											}
											'b74: {
												if v129 {
													if ((v145 == 4294967295u32)) {
														v216 = orr_r(v124, v123);
														(v208, v209, v210, v211, v212) = (v216, v125, v126, v127, v128);
														break 'b74;
													} else {
														if v129 {
															'b104: {
																v219 = if any(&v123) { 1u32 } else { v125 };
																v220 = if any(&v123) { v145 } else { v126 };
																if v129 {
																	if ((0u32.wrapping_add(v112) < v104)) {
																		(v223, v224) = (0u32, v112);
																		'l115: loop {
																			v227 = v224.wrapping_add(((v145.wrapping_shr(v223 as u32) & 1u32)));
																			if v129 {
																				v238 = v223.wrapping_add(1u32);
																				if v129 {
																					if ((v238.wrapping_add(v112) < v104)) {
																						(v223, v224) = (v238, v227);
																						continue 'l115;
																					} else {
																						v229 = v227;
																						break 'b104;
																					}
																				} else {
																					v229 = v227;
																					break 'b104;
																				}
																			} else {
																				v229 = v227;
																				break 'b104;
																			}
																		}
																	} else {
																		v229 = v112;
																		break 'b104;
																	}
																} else {
																	v229 = v112;
																	break 'b104;
																}
															}
															'b126: {
																v230 = (v229 <= v104);
																if v129 {
																	'b134: {
																		v257 = (0u32.wrapping_add(v112) < v104);
																		if v257 {
																			v260 = if any(&v123) { v230 } else { v257 };
																			v263 = v260;
																			break 'b134;
																		} else {
																			v263 = v257;
																			break 'b134;
																		}
																	}
																	if v263 {
																		(v247, v248, v249) = (0u32, 0u32, v230);
																		'l147: loop {
																			'b155: {
																				if ((((v145.wrapping_shr(v247 as u32) & 1u32)) == 0u32)) {
																					(v267, v268) = (v249, v248);
																					break 'b155;
																				} else {
																					v274 = (((a3.wrapping_add(((48u32.wrapping_add(v248) as u64))) as u64)) as *const u8).read_unaligned();
																					v276 = (((v274 as u32)) == v247);
																					v277 = v248.wrapping_add(1u32);
																					(v267, v268) = (v276, v277);
																					break 'b155;
																				}
																			}
																			if v129 {
																				v279 = v247.wrapping_add(1u32);
																				if v129 {
																					'b175: {
																						v283 = (v279.wrapping_add(v112) < v104);
																						if v283 {
																							v286 = if any(&v123) { v267 } else { v283 };
																							v289 = v286;
																							break 'b175;
																						} else {
																							v289 = v283;
																							break 'b175;
																						}
																					}
																					if v289 {
																						(v247, v248, v249) = (v279, v268, v267);
																						continue 'l147;
																					} else {
																						v254 = v267;
																						break 'b126;
																					}
																				} else {
																					v254 = v267;
																					break 'b126;
																				}
																			} else {
																				v254 = v267;
																				break 'b126;
																			}
																		}
																	} else {
																		v254 = v230;
																		break 'b126;
																	}
																} else {
																	v254 = v230;
																	break 'b126;
																}
															}
															if v129 {
																'b150: {
																	if v254 {
																		if ((v112 != 0u32)) {
																			v302 = (((a3.wrapping_add(((48u32.wrapping_add(v229).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																			v303 = (v302 as u32);
																			v305 = (v303 == v104.wrapping_sub(1u32));
																			v308 = v305;
																			break 'b150;
																		} else {
																			v308 = v254;
																			break 'b150;
																		}
																	} else {
																		v308 = v254;
																		break 'b150;
																	}
																}
																'b158: {
																	if v129 {
																		'b161: {
																			v322 = (0u32 < v127);
																			if v322 {
																				v326 = if any(&v123) { ((!v308)) } else { v322 };
																				v329 = v326;
																				break 'b161;
																			} else {
																				v329 = v322;
																				break 'b161;
																			}
																		}
																		if v329 {
																			(v310, v311) = (0u32, v308);
																			'l172: loop {
																				'b182: {
																					v313 = 64u32.wrapping_add(v310.wrapping_mul(16u32));
																					v316 = (((a3.wrapping_add(((v313 as u64))) as u64)) as *const u32).read_unaligned();
																					v318 = (((v316 & 1u32)) != 0u32);
																					if v318 {
																						v336 = (((a3.wrapping_add(((v313.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v338 = if any(&v123) { ((v336 >= v229)) } else { v318 };
																						v341 = v338;
																						break 'b182;
																					} else {
																						v341 = v318;
																						break 'b182;
																					}
																				}
																				'b192: {
																					if v129 {
																						'b195: {
																							v353 = (0u32.wrapping_add(v112) < v104);
																							if v353 {
																								v356 = if any(&v123) { v341 } else { v353 };
																								v359 = v356;
																								break 'b195;
																							} else {
																								v359 = v353;
																								break 'b195;
																							}
																						}
																						if v359 {
																							(v343, v344, v345) = (0u32, 0u32, v341);
																							'l209: loop {
																								'b226: {
																									if ((((v145.wrapping_shr(v343 as u32) & 1u32)) == 0u32)) {
																										(v363, v364) = (v345, v344);
																										break 'b226;
																									} else {
																										v371 = (((a3.wrapping_add(((v313.wrapping_add(8u32).wrapping_add(v344) as u64))) as u64)) as *const u8).read_unaligned();
																										v373 = (((v371 as u32)) == v343);
																										v374 = v344.wrapping_add(1u32);
																										(v363, v364) = (v373, v374);
																										break 'b226;
																									}
																								}
																								if v129 {
																									v376 = v343.wrapping_add(1u32);
																									if v129 {
																										'b244: {
																											v380 = (v376.wrapping_add(v112) < v104);
																											if v380 {
																												v383 = if any(&v123) { v363 } else { v380 };
																												v386 = v383;
																												break 'b244;
																											} else {
																												v386 = v380;
																												break 'b244;
																											}
																										}
																										if v386 {
																											(v343, v344, v345) = (v376, v364, v363);
																											continue 'l209;
																										} else {
																											v350 = v363;
																											break 'b192;
																										}
																									} else {
																										v350 = v363;
																										break 'b192;
																									}
																								} else {
																									v350 = v363;
																									break 'b192;
																								}
																							}
																						} else {
																							v350 = v341;
																							break 'b192;
																						}
																					} else {
																						v350 = v341;
																						break 'b192;
																					}
																				}
																				'b205: {
																					if v129 {
																						if v350 {
																							if ((v112 != 0u32)) {
																								v402 = (((a3.wrapping_add(((v313.wrapping_add(8u32).wrapping_add(v229).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																								v403 = (v402 as u32);
																								v405 = (v403 == v104.wrapping_sub(1u32));
																								v392 = v405;
																								break 'b205;
																							} else {
																								v392 = v350;
																								break 'b205;
																							}
																						} else {
																							v392 = v350;
																							break 'b205;
																						}
																					} else {
																						v392 = v311;
																						break 'b205;
																					}
																				}
																				if v129 {
																					v408 = v310.wrapping_add(1u32);
																					if v129 {
																						'b233: {
																							v411 = (v408 < v127);
																							if v411 {
																								v415 = if any(&v123) { ((!v392)) } else { v411 };
																								v418 = v415;
																								break 'b233;
																							} else {
																								v418 = v411;
																								break 'b233;
																							}
																						}
																						if v418 {
																							(v310, v311) = (v408, v392);
																							continue 'l172;
																						} else {
																							v320 = v392;
																							break 'b158;
																						}
																					} else {
																						v320 = v392;
																						break 'b158;
																					}
																				} else {
																					v320 = v392;
																					break 'b158;
																				}
																			}
																		} else {
																			v320 = v308;
																			break 'b158;
																		}
																	} else {
																		v320 = v308;
																		break 'b158;
																	}
																}
																if v129 {
																	if v320 {
																		(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																		break 'b74;
																	} else {
																		if v129 {
																			'b183: {
																				if ((v127 == 4u32)) {
																					break 'b183;
																				} else {
																					if ((v229 > 8u32)) {
																						break 'b183;
																					} else {
																						if v129 {
																							'b200: {
																								v437 = 64u32.wrapping_add(v127.wrapping_mul(16u32));
																								(((a3.wrapping_add(((v437 as u64))) as u64)) as *mut u32).write_unaligned(1u32);
																								(((a3.wrapping_add(((v437.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v229);
																								v445 = v437.wrapping_add(8u32);
																								(((a3.wrapping_add(((v445 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								(((a3.wrapping_add(((v437.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								if v129 {
																									if ((0u32.wrapping_add(v112) < v104)) {
																										(v455, v456) = (0u32, 0u32);
																										'l206: loop {
																											'b222: {
																												if ((((v145.wrapping_shr(v455 as u32) & 1u32)) == 0u32)) {
																													v468 = v456;
																													break 'b222;
																												} else {
																													if v129 {
																														v474 = a3.wrapping_add(((v445.wrapping_add(v456) as u64)));
																														(((v474 as u64)) as *mut u8).write_unaligned(((v455 as u8)));
																														v477 = v456.wrapping_add(1u32);
																														v468 = v477;
																														break 'b222;
																													} else {
																														v468 = v456;
																														break 'b222;
																													}
																												}
																											}
																											if v129 {
																												v480 = v455.wrapping_add(1u32);
																												if v129 {
																													if ((v480.wrapping_add(v112) < v104)) {
																														(v455, v456) = (v480, v468);
																														continue 'l206;
																													} else {
																														break 'b200;
																													}
																												} else {
																													break 'b200;
																												}
																											} else {
																												break 'b200;
																											}
																										}
																									} else {
																										break 'b200;
																									}
																								} else {
																									break 'b200;
																								}
																							}
																							if v129 {
																								'b225: {
																									if ((v112 != 0u32)) {
																										v495 = a3.wrapping_add(((v445.wrapping_add(v229).wrapping_sub(1u32) as u64)));
																										(((v495 as u64)) as *mut u8).write_unaligned(((v104.wrapping_sub(1u32) as u8)));
																										break 'b225;
																									} else {
																										break 'b225;
																									}
																								}
																								v502 = if any(&v123) { v127.wrapping_add(1u32) } else { v127 };
																								(v208, v209, v210, v211, v212) = (v124, v219, v220, v502, v128);
																								break 'b74;
																							} else {
																								(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																								break 'b74;
																							}
																						} else {
																							(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																							break 'b74;
																						}
																					}
																				}
																			}
																			v429 = if any(&v123) { false } else { v128 };
																			(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v429);
																			break 'b74;
																		} else {
																			(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																			break 'b74;
																		}
																	}
																} else {
																	(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																	break 'b74;
																}
															} else {
																(v208, v209, v210, v211, v212) = (v124, v219, v220, v127, v128);
																break 'b74;
															}
														} else {
															(v208, v209, v210, v211, v212) = (v124, v125, v126, v127, v128);
															break 'b74;
														}
													}
												} else {
													(v208, v209, v210, v211, v212) = (v124, v125, v126, v127, v128);
													break 'b74;
												}
											}
											v213 = bic_r(v123, v208);
											v214 = any(&v213);
											if v214 {
												(v123, v124, v125, v126, v127, v128) = (v213, v208, v209, v210, v211, v212);
												continue 'l46;
											} else {
												(v131, v132) = (v211, v212);
												break 'b47;
											}
										}
									} else {
										(v131, v132) = (v115, v116);
										break 'b47;
									}
								}
								if v32 {
									v506 = v114.wrapping_sub(1u32);
									if v32 {
										if ((v506 >= 1u32)) {
											(v114, v115, v116) = (v506, v131, v132);
											continue 'l40;
										} else {
											(v118, v119) = (v131, v132);
											break 'b41;
										}
									} else {
										(v118, v119) = (v131, v132);
										break 'b41;
									}
								} else {
									(v118, v119) = (v131, v132);
									break 'b41;
								}
							}
						} else {
							(v118, v119) = (v61, true);
							break 'b41;
						}
					}
					if v32 {
						'b56: {
							if v32 {
								if ((v118 < 4u32)) {
									v516 = v118;
									'l62: loop {
										'b76: {
											if v32 {
												v527 = 0u32;
												'l75: loop {
													(((a3.wrapping_add(((64u32.wrapping_add(v516.wrapping_mul(16u32)).wrapping_add(v527) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													if v32 {
														v537 = v527.wrapping_add(4u32);
														if v32 {
															if ((v537 < 16u32)) {
																v527 = v537;
																continue 'l75;
															} else {
																break 'b76;
															}
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												}
											} else {
												break 'b76;
											}
										}
										if v32 {
											v545 = v516.wrapping_add(1u32);
											if v32 {
												if ((v545 < 4u32)) {
													v516 = v545;
													continue 'l62;
												} else {
													break 'b56;
												}
											} else {
												break 'b56;
											}
										} else {
											break 'b56;
										}
									}
								} else {
									break 'b56;
								}
							} else {
								break 'b56;
							}
						}
						(((a3.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v118);
						v49 = v119;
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

/// `i128_max`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibc8a3816f29825cb(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v6: i64;
	let mut v8: i64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: bool;
	let mut v16: bool;
	let mut v14: bool;
	let mut v18: bool;
	let mut v23: u64;
	let mut v27: i64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a0 as u64)) as *const u64).read_unaligned();
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v11 = (v6 < v8);
		if v11 {
			v16 = v11;
			break 'b3;
		} else {
			v14 = (v6 == v8);
			if v14 {
				v18 = (v9 < v10);
				v16 = v18;
				break 'b3;
			} else {
				v16 = v14;
				break 'b3;
			}
		}
	}
	'b8: {
		if v16 {
			v23 = v10;
			break 'b8;
		} else {
			v23 = v9;
			break 'b8;
		}
	}
	'b11: {
		if v16 {
			v27 = v8;
			break 'b11;
		} else {
			v27 = v6;
			break 'b11;
		}
	}
	v28 = (cx.fp as u64).wrapping_add(4096);
	(((v28.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v28.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v27);
	v33 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::copy((v28 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

