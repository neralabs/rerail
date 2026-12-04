//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `probe_of_words`, called.
pub(super) unsafe fn i83d57da12c1bd704(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v37: R<4>;
	let mut v57: R<2>;
	'b3: {
		v0 = k;
		v9 = fla(cx.fp as u64 + 6656, 368);
		v10 = fla(cx.fp as u64 + 18432, 368);
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			i16def05f881e01d2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
			v18 = fla(cx.fp as u64 + 60416, 368);
			cpy(at((cx.fp as u64 + 18432), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v0, 368);
			break 'b3;
		} else {
			i86a79ec3fb1deacf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, v11, a1);
			v22 = fla(cx.fp as u64 + 60416, 368);
			cpy(at((cx.fp as u64 + 18432), iota(0), 368), at((cx.fp as u64 + 60416), iota(0), 368), &v0, 368);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 6656), iota(0), 368), at((cx.fp as u64 + 18432), iota(0), 368), &v0, 368);
	v26 = fla(cx.fp as u64 + 6960, 368);
	{ let i = words2(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64 + 6960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 6832, 368);
	{ let i = words2(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64 + 6832)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 6956, 368);
	{ let i = words2(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64 + 6956)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	(v33, v34) = (v0, splat(0u32 as u32));
	'l4: loop {
		'b9: {
			v35 = any(&v33);
			if v35 {
				v41 = clt_r(v34, a4);
				v42 = and_r(v33, v41);
				v43 = any(&v42);
				if v43 {
					v46 = fla(cx.fp as u64 + 6936, 368);
					v47 = cat_w(v34, R([vdupq_n_u32(0); 2]));
					v50 = shlv64(v47, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v34), R([vdupq_n_u32(0); 2]))), splat(63)));
					v51 = ld_u64(((cx.fp as u64 + 6936)) as *const u8, iota(0), 368);
					{ let i = words2(iota(0)); stj_u64(v42, orr_r(v51, v50), |j| (((cx.fp as u64 + 6936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					if v43 {
						v57 = bsl_r(v42, add_r(v34, splat(1u32 as u32)), v34);
						(v33, v34) = (v42, v57);
						continue 'l4;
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
		v37 = fla(cx.fp as u64 + 30720, 368);
		cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6656), iota(0), 368), &v0, 368);
		return ;
	}
}

/// `sk_atomic_register`, called.
pub(super) unsafe fn i83d8625f42f4fe25(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	v0 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v10 = a0.wrapping_add(80u64);
	v12 = and_r(a1, splat(((!3u32)) as u32));
	v14 = add64(splat64(v10 as u64), cat_w(v12, R([vdupq_n_u32(0); 2])));
	v16 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v17 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v12), 1);
	(v19, v20, v21, v22) = (v0, v17, v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v26 = cge_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), a2);
			v27 = and_r(v19, v26);
			v28 = orr_r(v21, v27);
			v29 = bic_r(v19, v28);
			v30 = any(&v29);
			if v30 {
				v34 = and_r(v20, mvn_r(R(core::array::from_fn(|r| vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))));
				v37 = { let a = at(0u64.wrapping_add((v10 as u64)), v12, 1); let xs = words2(v20); let ys = words2(orr_r(v34, R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))))); let b = bits(&v29); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v38 = bsl_r(v29, v37, v22);
				v40 = ceq_r(v38, v20);
				v41 = and_r(v29, v40);
				v42 = orr_r(v28, v41);
				v43 = bic_r(v29, v42);
				v44 = bsl_r(v43, v38, v20);
				(v47, v48, v49) = (v42, v44, v38);
				break 'b4;
			} else {
				(v47, v48, v49) = (v28, v20, v22);
				break 'b4;
			}
		}
		v50 = bic_r(v19, v47);
		v51 = any(&v50);
		if v51 {
			(v19, v20, v21, v22) = (v50, v48, v47, v49);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `k0_start`, called.
pub(super) unsafe fn i83e1d769c9ed9209(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 420u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), a3), splat(a4 as u32))));
			v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `state_layers`, called.
pub(super) unsafe fn i83f77d2b7fef27ab(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v53: R<4>;
	let mut v57: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a2)[first(&v1)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28) = (v1, splat(a1 as u32), splat(0u32 as u32));
			'l3: loop {
				v29 = any(&v26);
				if v29 {
					v31 = cne_r(v27, splat(4294967295u32 as u32));
					v34 = and_r(v31, clt_r(v28, splat(65u32 as u32)));
					v35 = and_r(v26, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v40 = bsl_r(v35, add_r(v28, splat(1u32 as u32)), v28);
							v43 = add64(a2, mul64(cat_w(v28, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
							v44 = fla(cx.fp as u64 + 6656, 80);
							v45 = (l64(a0)[first(&v35)] as u64);
							v47 = eq64(a0, splat64(v45 as u64));
							v48 = bic_r(v35, v47);
							v49 = any(&v48);
							if v49 {
								iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, a0, v27);
								v53 = fla(cx.fp as u64 + 18432, 80);
								cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v35, 80);
								break 'b11;
							} else {
								ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, v45, v27);
								v57 = fla(cx.fp as u64 + 18432, 80);
								cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v35, 80);
								break 'b11;
							}
						}
						cpy(l64(v43), at((cx.fp as u64 + 6656), iota(0), 80), &v35, 80);
						if v36 {
							v67 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v40, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(80u64 as u64))), splat64(52u64 as u64)), v35);
							v68 = bsl_r(v35, v67, v27);
							(v26, v27, v28) = (v35, v68, v40);
							continue 'l3;
						} else {
							v24 = v40;
							break 'b4;
						}
					} else {
						v24 = v28;
						break 'b4;
					}
				} else {
					v24 = v28;
					break 'b4;
				}
			}
		} else {
			v22 = i94b4c926e3d7cdae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, v14);
			v24 = splat(v22 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `clif_rel_group_row`, called.
pub(super) unsafe fn i842dd52dedca5812(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v38: R<2>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = v21.wrapping_add(a2.wrapping_mul(120u32)).wrapping_add(40u32);
	v27 = (((a0.wrapping_add(((v24 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = (((v27 as i32)) as u32);
	v31 = (v24 & ((18446744073709551612u64 as u32)));
	v33 = v31.wrapping_add(v29.wrapping_mul(4u32));
	v35 = add_r(splat(v33 as u32), mul_r(a3, splat(4u32 as u32)));
	v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `ord_place`, called.
pub(super) unsafe fn i845ef591bf1fa8ed(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v76: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v105: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v80: R<2>;
	'b4: {
		v0 = k;
		v8 = 0u32;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a4.wrapping_mul(16u32);
			v20 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(v18 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(v18 as u32));
			v22 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(a4 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(a4 as u32));
			v24 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
			v27 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v24), 1);
			v29 = add_r(v20, sub_r(a5, v22));
			v32 = clt_r(sub_r(splat(a3 as u32), v20), splat(v18 as u32));
			v33 = bic_r(v0, v32);
			v35 = bsl_r(v33, add_r(v20, splat(v18 as u32)), splat(a3 as u32));
			(v41, v42, v43, v44) = (v0, v20, splat(v8 as u32), v29);
			'l3: loop {
				v45 = any(&v41);
				if v45 {
					v48 = clt_r(v42, v35);
					v49 = and_r(v41, v48);
					v50 = any(&v49);
					if v50 {
						'b12: {
							v54 = ceq_r(v42, v22);
							v55 = and_r(v49, v54);
							v56 = bic_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v62 = clt_r(sub_r(v35, v42), splat(a4 as u32));
								v63 = and_r(v56, v62);
								v64 = bic_r(v56, v62);
								v65 = bsl_r(v63, v35, v43);
								v67 = bsl_r(v64, add_r(v42, splat(a4 as u32)), v65);
								(v73, v74, v75) = (v56, v42, v67);
								'l11: loop {
									'b19: {
										v76 = any(&v73);
										if v76 {
											v83 = clt_r(v74, v75);
											v84 = and_r(v73, v83);
											v85 = any(&v84);
											if v85 {
												v89 = R(core::array::from_fn(|r| vshlq_u32(add_r(v74, v75).0[r], vdupq_n_s32(-1))));
												v91 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v89));
												v94 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v84, v91), 1);
												v95 = i57b98cd46173d23d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v84, a0, v94, v27);
												v96 = v95;
												v97 = and_r(v84, v96);
												v98 = bic_r(v84, v96);
												v100 = bsl_r(v97, add_r(v89, splat(1u32 as u32)), v74);
												v101 = bsl_r(v98, v89, v75);
												(v73, v74, v75) = (v84, v100, v101);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v80 = bsl_r(v56, add_r(v44, sub_r(v74, v42)), v44);
									(v70, v71) = (v67, v80);
									break 'b12;
								}
							} else {
								(v70, v71) = (v43, v44);
								break 'b12;
							}
						}
						if v50 {
							v105 = bsl_r(v49, add_r(v42, splat(a4 as u32)), v42);
							(v41, v42, v43, v44) = (v49, v105, v70, v71);
							continue 'l3;
						} else {
							v39 = v71;
							break 'b4;
						}
					} else {
						v39 = v44;
						break 'b4;
					}
				} else {
					v39 = v44;
					break 'b4;
				}
			}
		} else {
			v37 = i2c6d95134dca7b73(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2, a3, a4, a5);
			v39 = v37;
			break 'b4;
		}
	}
	return v39;
}

/// `sk_remove_rows`, called.
pub(super) unsafe fn i847d37e3a41706a5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, splat64(a3 as u64), splat(a4.wrapping_add(40u32) as u32), splat(v14 as u32), splat(1u32 as u32));
			v19 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a1, a2, (lo::<2, 4>(v16)), a5);
			i930a3cf9add95bf9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v19, 1u64);
			v21 = any(&v1);
			if v21 {
				v25 = v14.wrapping_add(1u32);
				if v21 {
					if ((v25 < a7)) {
						v14 = v25;
						continue 'l3;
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
	} else {
		return ;
	}
}

/// `wv_run_walk`, called.
pub(super) unsafe fn i84983608899b8fd3(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: bool;
	let mut v24: i32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v133: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	'b5: {
		v3 = k;
		v15 = false;
		v24 = 0i32;
		v26 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v29 = a0.wrapping_add(208u64);
		v30 = fla(cx.fp as u64 + 13312, 48);
		cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v29 as u64); 8], &v3, 48);
		v32 = fla(cx.fp as u64 + 13356, 48);
		v33 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
		v34 = ceq_r(v33, splat(2u32 as u32));
		v35 = v34;
		v36 = and_r(v3, v35);
		v37 = fla(cx.fp as u64 + 13348, 48);
		v38 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
		v40 = and_r(v34, ceq_r(v38, splat(1u32 as u32)));
		v41 = v40;
		v42 = and_r(v3, v41);
		v43 = fla(cx.fp as u64 + 13344, 48);
		v44 = ld_u32(((cx.fp as u64 + 13344)) as *const u8, iota(0), 48);
		v47 = and_r(v40, cne_r(v44, splat(0u32 as u32)));
		v48 = and_r(v3, v47);
		v49 = bic_r(v3, v48);
		v50 = any(&v49);
		if v50 {
			v52 = fla(cx.fp as u64 + 10496, 4);
			{ let i = words2(iota(0)); stj_u32(v49, splat(0u32 as u32), |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v54 = ica2a36fb6f481b9b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v49, splat64(a0 as u64), a1, a2, v52);
			v56 = ceq_r(v54, splat(4294967295u32 as u32));
			v57 = and_r(v49, v56);
			v58 = orr_r(v48, v57);
			v59 = bic_r(v49, v58);
			v60 = any(&v59);
			if v60 {
				v65 = fla(cx.fp as u64 + 18944, 48);
				cpy(at((cx.fp as u64 + 18944), iota(0), 48), [(v29 as u64); 8], &v59, 48);
				v67 = ld_u64(((cx.fp as u64 + 18944)) as *const u8, iota(0), 48);
				v68 = fla(cx.fp as u64 + 18968, 48);
				v69 = ld_u32(((cx.fp as u64 + 18968)) as *const u8, iota(0), 48);
				v74 = lda_u32(add64(v67, mul64(cat_w(add_r(v69, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v59);
				v75 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v59, a0, v74);
				v77 = lda_u32(add64(v75, splat64(344u64 as u64)), v59);
				v78 = sub_r(v77, splat(1u32 as u32));
				v79 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v59, a0);
				v82 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v59, v54), 1);
				(v85, v86, v87, v88, v89, v90, v91) = (v59, v82, splat(v24 as u32), v58, splat(if v15 { u32::MAX } else { 0 }), a6, a6);
				'l6: loop {
					'b11: {
						v92 = any(&v85);
						if v92 {
							v101 = cne_r(v86, splat(0u32 as u32));
							v102 = and_r(v85, v101);
							v103 = any(&v102);
							if v103 {
								'b16: {
									v106 = sub_r(v86, splat(1u32 as u32));
									v107 = ica0573a2243ee7c1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v102, splat64(a0 as u64), a1, v75, v106);
									v108 = v107;
									v109 = and_r(v102, v108);
									v110 = any(&v109);
									if v110 {
										if ((v79 != 0u64)) {
											{ let b = bits(&v109); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v79.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v117 = lda_u64(add64(v75, splat64(600u64 as u64)), v102);
									v118 = mul_r(splat(4u32 as u32), v106);
									v123 = lda_u32(add64(v75, add64(v117, cat_w(v118, R([vdupq_n_u32(0); 2])))), v102);
									v124 = bsl_r(v102, v123, v87);
									v126 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v124.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v127 = and_r(v102, v126);
									v128 = bic_r(v102, v127);
									v129 = bic_r(v128, v88);
									v130 = any(&v129);
									if v130 {
										'b22: {
											cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v29 as u64); 8], &v129, 48);
											v137 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
											v138 = ceq_r(v137, splat(4u32 as u32));
											v139 = v138;
											v140 = and_r(v129, v139);
											v141 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
											v144 = bsl_r(v129, and_r(v138, ceq_r(v141, splat(1u32 as u32))), v89);
											v145 = v144;
											v146 = and_r(v129, v145);
											v147 = any(&v146);
											if v147 {
												v157 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v146, v75, v106, v78);
												v160 = bsl_r(v146, lt64s(splat64(((v28 as i64)) as u64), v157), v144);
												v163 = v160;
												break 'b22;
											} else {
												v163 = v144;
												break 'b22;
											}
										}
										v164 = v163;
										v165 = and_r(v129, v164);
										v166 = orr_r(v127, v165);
										v167 = bic_r(v129, v166);
										v168 = bic_r(v167, v88);
										v169 = any(&v168);
										if v169 {
											v171 = i140027fdb6449570(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v168, splat64(a0 as u64), a1, v75, v106);
											v173 = ceq_r(v171, R([vdupq_n_u32(0); 2]));
											v174 = and_r(v168, v173);
											v175 = orr_r(v166, v174);
											v176 = bic_r(v168, v175);
											v177 = bic_r(v176, v88);
											v178 = any(&v177);
											if v178 {
												v182 = i65f37ef520423f8b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v177, splat64(a0 as u64), a1, orr_r(v106, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), splat64(a4 as u64), a5, v90);
												v183 = bsl_r(v177, v182, v90);
												if a3 {
													v186 = bsl_r(v177, v182, v91);
													v187 = orr_r(v88, v177);
													(v150, v151, v152, v153) = (v187, v144, v183, v186);
													break 'b21;
												} else {
													(v150, v151, v152, v153) = (v88, v144, v183, v91);
													break 'b21;
												}
											} else {
												(v150, v151, v152, v153) = (v88, v144, v90, v91);
												break 'b21;
											}
										} else {
											(v150, v151, v152, v153) = (v88, v144, v90, v91);
											break 'b21;
										}
									} else {
										(v150, v151, v152, v153) = (v88, v89, v90, v91);
										break 'b21;
									}
								}
								v154 = bic_r(v102, v150);
								v155 = any(&v154);
								if v155 {
									v190 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 10496)) as *const u32).add(4 * r))));
									v191 = add_r(v190, v118);
									v194 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v154, v191), 1);
									v195 = bsl_r(v154, v194, v86);
									(v85, v86, v87, v88, v89, v90, v91) = (v154, v195, v124, v150, v151, v152, v153);
									continue 'l6;
								} else {
									(v94, v95, v96) = (v150, v152, v153);
									break 'b11;
								}
							} else {
								(v94, v95, v96) = (v88, v90, v91);
								break 'b11;
							}
						} else {
							(v94, v95, v96) = (v88, v90, v91);
							break 'b11;
						}
					}
					v97 = bic_r(v59, v94);
					v98 = bsl_r(v97, v95, v96);
					v63 = v98;
					break 'b5;
				}
			} else {
				v63 = a6;
				break 'b5;
			}
		} else {
			v63 = a6;
			break 'b5;
		}
	}
	return v63;
}

/// `chains_finish_items`'s chunk of every lane.
pub(super) unsafe fn i84e6591ecbe46ce2(cx: Cx) {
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
	i2d1a74dba78b6192(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_level`, called.
pub(super) unsafe fn i854de7251d068715(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v13: R<2>;
	let mut v16: u32;
	let mut v18: i64;
	let mut v31: bool;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v92: R<4>;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v385: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: u32;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v302: R<4>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v335: R<2>;
	let mut v339: R<2>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v350: R<4>;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<4>;
	let mut v353: bool;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v359: u32;
	let mut v360: R<2>;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v380: R<4>;
	let mut v381: R<4>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v18 = 0i64;
	v31 = false;
	v32 = 0u64;
	v33 = (((a3 as u64)) as *const u64).read_unaligned();
	v35 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v36 = a4.wrapping_add(324u64);
	v37 = (((v36 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a5), splat(0u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v41), 1);
	v46 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v48 = add_r(splat(v46 as u32), mul_r(splat(4u32 as u32), v44));
	v51 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v48), 1);
	v52 = add_r(v51, splat(24u32 as u32));
	v55 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v52), 1);
	v56 = fla(cx.fp as u64 + 8704, 280);
	v57 = fla(cx.fp as u64 + 17664, 280);
	iab9f8d0ce39185aa(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v5, a0, a1, a2, a4, a5, a3);
	v59 = fla(cx.fp as u64 + 46592, 280);
	cpy(at((cx.fp as u64 + 17664), iota(0), 280), at((cx.fp as u64 + 46592), iota(0), 280), &v5, 280);
	cpy(at((cx.fp as u64 + 8704), iota(0), 280), at((cx.fp as u64 + 17664), iota(0), 280), &v5, 280);
	(v63, v64, v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89) = (v5, splat(0u32 as u32), splat(v16 as u32), splat(if v31 { u32::MAX } else { 0 }), v13, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v31 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v32 as u64), splat(v16 as u32), splat64(v18 as u64), splat64(v32 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v90 = any(&v63);
			if v90 {
				v96 = clt_r(v64, v55);
				v97 = and_r(v63, v96);
				v98 = any(&v97);
				if v98 {
					'b11: {
						v101 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v97, splat64(a1 as u64), v44, v64);
						v103 = add64(splat64(a1 as u64), cat_w(v101, R([vdupq_n_u32(0); 2])));
						v104 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v97, v101), 1);
						v105 = bsl_r(v97, v104, v65);
						v106 = ceq_r(v105, splat(6u32 as u32));
						v109 = bsl_r(v97, orr_r(v106, ceq_r(v105, splat(8u32 as u32))), v66);
						v110 = v109;
						v111 = and_r(v97, v110);
						v112 = orr_r(v67, v111);
						v113 = bic_r(v97, v112);
						v114 = any(&v113);
						if v114 {
							'b12: {
								v117 = add_r(v101, splat(24u32 as u32));
								v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 2])));
								v120 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v113, v117), 1);
								v121 = bsl_r(v113, v120, v68);
								v122 = ceq_r(v121, splat(4294967295u32 as u32));
								v123 = v122;
								v124 = bic_r(v113, v123);
								v125 = any(&v124);
								if v125 {
									v151 = add_r(v101, splat(12u32 as u32));
									v154 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v124, v151), 1);
									v156 = bsl_r(v124, and_r(v154, splat(255u32 as u32)), v69);
									v158 = bsl_r(v124, cne_r(v156, splat(255u32 as u32)), v122);
									(v161, v162) = (v158, v156);
									break 'b12;
								} else {
									(v161, v162) = (v122, v69);
									break 'b12;
								}
							}
							'b17: {
								v163 = v161;
								v164 = bic_r(v113, v163);
								v165 = any(&v164);
								if v165 {
									v167 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v164, v101), 1);
									v168 = bsl_r(v164, v167, v70);
									v170 = bsl_r(v164, ceq_r(v168, splat(7u32 as u32)), v161);
									(v173, v174) = (v170, v168);
									break 'b17;
								} else {
									(v173, v174) = (v161, v70);
									break 'b17;
								}
							}
							v175 = v173;
							v176 = and_r(v113, v175);
							v177 = bic_r(v113, v176);
							v178 = any(&v177);
							if v178 {
								'b22: {
									v180 = add_r(v101, splat(4u32 as u32));
									v183 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v177, v180), 1);
									v184 = bsl_r(v177, v183, v71);
									v185 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v177, splat64(a2 as u64), v184);
									v186 = ceq_r(v185, splat(4294967295u32 as u32));
									v187 = v186;
									v188 = bic_r(v177, v187);
									v189 = any(&v188);
									if v189 {
										v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v185), splat(4u32 as u32))));
										v198 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v188, v195), 1);
										v199 = bsl_r(v188, v198, v72);
										v201 = bsl_r(v188, ceq_r(v199, splat(4294967295u32 as u32)), v186);
										(v204, v205) = (v201, v199);
										break 'b22;
									} else {
										(v204, v205) = (v186, v72);
										break 'b22;
									}
								}
								'b25: {
									v206 = v204;
									v207 = bic_r(v177, v206);
									v208 = any(&v207);
									if v208 {
										v213 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v185), splat(4u32 as u32))));
										v216 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v207, v213), 1);
										v217 = bsl_r(v207, v216, v73);
										v219 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v222 = add_r(add_r(splat(v219 as u32), mul_r(splat(128u32 as u32), v217)), splat(8u32 as u32));
										v225 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v207, v222), 1);
										v227 = bsl_r(v207, cne_r(v225, splat(0u32 as u32)), v74);
										v229 = bsl_r(v207, ceq_r(v227, R([vdupq_n_u32(0); 2])), v204);
										(v232, v233, v234) = (v229, v217, v227);
										break 'b25;
									} else {
										(v232, v233, v234) = (v204, v73, v74);
										break 'b25;
									}
								}
								v235 = v232;
								v236 = and_r(v177, v235);
								v237 = orr_r(v176, v236);
								v238 = bic_r(v177, v112);
								v239 = bic_r(v238, v237);
								v240 = any(&v239);
								if v240 {
									'b30: {
										v242 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v239, v117), 1);
										v243 = bsl_r(v239, v242, v75);
										v244 = add_r(splat(4u32 as u32), v243);
										v245 = (((v36 as u64)) as *const u32).read_unaligned();
										v246 = bsl_r(v239, splat(v245 as u32), v76);
										v251 = bsl_r(v239, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v246, a5), v244))), v77);
										v254 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v239, v251), 1);
										v255 = add_r(v101, splat(12u32 as u32));
										v257 = add64(splat64(a1 as u64), cat_w(v255, R([vdupq_n_u32(0); 2])));
										v258 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v239, v255), 1);
										v261 = bsl_r(v239, and_r(R(core::array::from_fn(|r| vshlq_u32(v258.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v78);
										v263 = ceq_r(v261, splat(2u32 as u32));
										v264 = and_r(v239, v263);
										v265 = bic_r(v239, v263);
										v266 = any(&v264);
										if v266 {
											v269 = i0a3ab903eff28b43(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v264, splat64(a2 as u64), splat64(a3 as u64), v185);
											v270 = bsl_r(v264, v269, v79);
											v273 = v270;
											break 'b30;
										} else {
											v273 = v79;
											break 'b30;
										}
									}
									'b33: {
										v274 = bsl_r(v265, splat(4294967295u32 as u32), v273);
										v275 = ceq_r(v274, splat(4294967295u32 as u32));
										v278 = and_r(v275, cne_r(and_r(v254, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v279 = v278;
										v280 = and_r(v239, v279);
										v281 = any(&v280);
										if v281 {
											v283 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v280, splat64(a2 as u64), splat64(a3 as u64), v185);
											v285 = bsl_r(v280, cne_r(v283, splat(4294967295u32 as u32)), v278);
											v288 = v285;
											break 'b33;
										} else {
											v288 = v278;
											break 'b33;
										}
									}
									'b36: {
										v289 = v288;
										v290 = and_r(v239, v289);
										v291 = bic_r(v239, v289);
										v292 = any(&v290);
										if v292 {
											v294 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v290, splat64(a2 as u64), splat64(a3 as u64), v185);
											v295 = i45ba023bdac51235(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v290, splat64(a2 as u64), splat64(a3 as u64), v185);
											v296 = add_r(splat(v35 as u32), v295);
											v300 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v290, v296), 4);
											v301 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v290, a0, v300);
											v302 = bsl_w(v290, v301, v80);
											v304 = lda_u32(add64(v302, splat64(344u64 as u64)), v290);
											v305 = bsl_r(v290, v304, v81);
											v307 = ica25cc158bf2c36b(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v290, a0, a3, v294, v254, sub_r(v305, splat(1u32 as u32)));
											v308 = bsl_w(v290, v307, v82);
											(v311, v312, v313) = (v308, v302, v305);
											break 'b36;
										} else {
											(v311, v312, v313) = (v82, v80, v81);
											break 'b36;
										}
									}
									'b41: {
										v314 = any(&v291);
										if v314 {
											'b42: {
												v317 = cne_r(v274, splat(4294967295u32 as u32));
												v318 = and_r(v291, v317);
												v319 = bic_r(v291, v317);
												v320 = any(&v318);
												if v320 {
													v335 = add_r(splat(v35 as u32), v274);
													v339 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v318, v335), 4);
													v340 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v318, a0, v339);
													v341 = bsl_w(v318, v340, v83);
													v343 = lda_u32(add64(v341, splat64(344u64 as u64)), v318);
													v344 = bsl_r(v318, v343, v84);
													v346 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v318, v341, v254, sub_r(v344, splat(1u32 as u32)));
													v347 = bsl_w(v318, v346, v311);
													(v350, v351, v352) = (v347, v341, v344);
													break 'b42;
												} else {
													(v350, v351, v352) = (v311, v83, v84);
													break 'b42;
												}
											}
											v353 = any(&v319);
											if v353 {
												v355 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v319, v255), 1);
												v358 = bsl_r(v319, and_r(R(core::array::from_fn(|r| vshlq_u32(v355.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v85);
												v359 = (((v36 as u64)) as *const u32).read_unaligned();
												v360 = bsl_r(v319, splat(v359 as u32), v86);
												v365 = bsl_r(v319, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v360, a5), splat(2u32 as u32)))), v87);
												v368 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v319, v365), 1);
												v370 = ie953ac538a852a99(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v319, v56, v185, v358, v368);
												v374 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v185), splat(1u32 as u32))));
												v377 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v319, v374), 1);
												v378 = bsl_r(v319, v377, v88);
												v380 = icdab8386a358393f(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v319, a0, v370, v254, sub_r(v378, splat(1u32 as u32)));
												v381 = bsl_w(v319, v380, v350);
												(v323, v324, v325, v326, v327, v328, v329) = (v381, v351, v352, v358, v360, v365, v378);
												break 'b41;
											} else {
												(v323, v324, v325, v326, v327, v328, v329) = (v350, v351, v352, v85, v86, v87, v88);
												break 'b41;
											}
										} else {
											(v323, v324, v325, v326, v327, v328, v329) = (v311, v83, v84, v85, v86, v87, v88);
											break 'b41;
										}
									}
									v331 = lt64s(v89, v323);
									v332 = and_r(v239, v331);
									v333 = bsl_w(v332, v323, v89);
									(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143, v144, v145, v146, v147, v148, v149) = (v121, v162, v174, v184, v205, v233, v234, v243, v246, v251, v261, v274, v312, v313, v323, v324, v325, v326, v327, v328, v329, v333);
									break 'b11;
								} else {
									(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143, v144, v145, v146, v147, v148, v149) = (v121, v162, v174, v184, v205, v233, v234, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89);
									break 'b11;
								}
							} else {
								(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143, v144, v145, v146, v147, v148, v149) = (v121, v162, v174, v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89);
								break 'b11;
							}
						} else {
							(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143, v144, v145, v146, v147, v148, v149) = (v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89);
							break 'b11;
						}
					}
					if v114 {
						v385 = bsl_r(v113, add_r(v64, splat(1u32 as u32)), v64);
						(v63, v64, v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89) = (v113, v385, v105, v109, v112, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143, v144, v145, v146, v147, v148, v149);
						continue 'l1;
					} else {
						v92 = v149;
						break 'b6;
					}
				} else {
					v92 = v89;
					break 'b6;
				}
			} else {
				v92 = v89;
				break 'b6;
			}
		}
		return add64(v92, splat64((1i64 as i64) as u64));
	}
}

/// `wv_doc`, called.
pub(super) unsafe fn i85579f9cc6cc950d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64) {
	let mut v0: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v41: R<4>;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v81: R<4>;
	'b3: {
		v0 = k;
		v13 = mul_r(splat(8u32 as u32), a2);
		v16 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(1u32 as u32))));
		v19 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v16), 1);
		v21 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v19)));
		v24 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(4u32 as u32))));
		v27 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v24), 1);
		v30 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(2u32 as u32))));
		v33 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v30), 1);
		v35 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v33)));
		v38 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(6u32 as u32))));
		v41 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v38), 1);
		v44 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(7u32 as u32))));
		v47 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v44), 1);
		v50 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(3u32 as u32))));
		v53 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v50), 1);
		v55 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v53)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v57 = (l64(v21)[first(&v0)] as u64);
		v59 = eq64(v21, splat64(v57 as u64));
		v60 = bic_r(v0, v59);
		v61 = (l64(v35)[first(&v0)] as u64);
		v63 = eq64(v35, splat64(v61 as u64));
		v64 = bic_r(v0, v63);
		v65 = orr_r(v60, v64);
		v66 = (l64(v55)[first(&v0)] as u64);
		v68 = eq64(v55, splat64(v66 as u64));
		v69 = bic_r(v0, v68);
		v70 = orr_r(v65, v69);
		v71 = any(&v70);
		if v71 {
			i216f9b548e21fe5c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, splat64(a3 as u64));
			v74 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		} else {
			i520970b942a12144(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v57, v27, v61, v41, v47, v66, a3);
			v78 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		}
	}
	v81 = fla(cx.fp as u64 + 11776, 168);
	cpy(at((cx.fp as u64 + 11776), iota(0), 168), at((cx.fp as u64 + 6400), iota(0), 168), &v0, 168);
	return ;
}

/// `merge_enckeys_items`'s chunk of every lane.
pub(super) unsafe fn i8569f1d392c0c04a(cx: Cx) {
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
	i45b078a3167dea75(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `change_rows_header_inner`, called.
pub(super) unsafe fn i85947e50764a636e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 37376);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v6, v85);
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
		v96 = and_r(v6, v95);
		v97 = bic_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_enckeys_items_n`, called.
pub(super) unsafe fn i85ad0d2b6ff2fab3(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v59: R<4>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: u32;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: u64;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<4>;
	let mut v91: R<4>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 216);
				v25 = fla(cx.fp as u64 + 14336, 216);
				v26 = any(&v16);
				if v26 {
					i8b684ae52a7876f5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 52736, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v3, 216);
					break 'b6;
				} else {
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 52736, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v3, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
				v41 = fla(cx.fp as u64 + 21248, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7636, 216);
				v46 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v47 = fla(cx.fp as u64 + 23296, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 35840, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 35840, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
				v63 = (((v42 as u64)) as *const u32).read_unaligned();
				v64 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, splat(v63 as u32));
				v65 = fla(cx.fp as u64 + 25600, 104);
				v67 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v68 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, splat(v67 as u32));
				v69 = fla(cx.fp as u64 + 32768, 64);
				cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
				v71 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
				v73 = lda_u32(add64(v71, splat64(4u64 as u64)), v3);
				v74 = fla(cx.fp as u64 + 28928, 104);
				v75 = (l64(v68)[first(&v3)] as u64);
				v77 = eq64(v68, splat64(v75 as u64));
				v78 = bic_r(v3, v77);
				v79 = (l64(v24)[first(&v3)] as u64);
				v81 = eq64(v24, splat64(v79 as u64));
				v82 = bic_r(v3, v81);
				v83 = orr_r(v78, v82);
				v84 = any(&v83);
				if v84 {
					i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v68, v24, v73);
					v87 = fla(cx.fp as u64 + 58880, 104);
					cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
					break 'b12;
				} else {
					ic0b26129d5253967(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v75, v79, v73);
					v91 = fla(cx.fp as u64 + 58880, 104);
					cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v3, 104);
			cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
			v96 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
			v98 = lda_u32(add64(v96, splat64(8u64 as u64)), v3);
			v100 = cne_r(v98, splat(0u32 as u32));
			v101 = bic_r(v3, v100);
			v102 = fla(cx.fp as u64 + 25676, 104);
			v103 = ld_u32(((cx.fp as u64 + 25676)) as *const u8, iota(0), 104);
			v104 = mul_r(splat(2u32 as u32), v103);
			v105 = fla(cx.fp as u64 + 25692, 104);
			v106 = ld_u32(((cx.fp as u64 + 25692)) as *const u8, iota(0), 104);
			v108 = bsl_r(v101, mul_r(v104, v106), splat(0u32 as u32));
			v30 = v108;
			break 'b5;
		} else {
			v28 = iaa6536a2c00f47f9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `wave_head_header`'s chunk of every lane.
pub(super) unsafe fn i85b4f9eefb4e3fef(cx: Cx) {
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
	i2b3110205de104fa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `refs_header_inner`, called.
pub(super) unsafe fn i85cb5676a299ca09(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v78: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: u64;
	let mut v128: u64;
	v5 = k;
	v43 = (l64(a3)[first(&v5)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v5, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words2(v55)[first(&v59)] as u32);
				v65 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				v124 = lda_u32(add64(v72, splat64(0u64 as u64)), v120);
				v125 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v49, v124);
				v126 = add64(v78, splat64(0u64 as u64));
				v127 = (l64(v125)[first(&v120)] as u64);
				v128 = (l64(v126)[first(&v120)] as u64);
				i474d9280e17233c0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v127, v128, 30u32);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		ia688b26bbc40b243(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_xoutputs`, called.
pub(super) unsafe fn i85f9252a1a3e3729(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v11: R<2>;
	let mut v13: u32;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v129: R<4>;
	let mut v133: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v216: R<4>;
	let mut v218: R<2>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v154: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v195: bool;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	'b5: {
		v5 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v28 = (l64(a0)[first(&v5)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v5, v30);
		v32 = (l64(a1)[first(&v5)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v5, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(a3)[first(&v5)] as u64);
		v39 = eq64(a3, splat64(v37 as u64));
		v40 = bic_r(v5, v39);
		v41 = orr_r(v36, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v44 = add64(a0, splat64(176u64 as u64));
				v45 = lda_u64(v44, v5);
				v48 = lda_u32(add64(v45, cat_w(a2, R([vdupq_n_u32(0); 2]))), v5);
				v49 = fla(cx.fp as u64 + 10496, 4);
				{ let i = words2(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v51 = ceq_r(v48, splat(2u32 as u32));
				v52 = v51;
				v53 = and_r(v5, v52);
				v54 = bic_r(v5, v52);
				v55 = any(&v53);
				if v55 {
					v61 = fla(cx.fp as u64 + 10240, 4);
					v62 = ic7ffdb9295980b50(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v53, a0, a2, v61, v49);
					v65 = v62;
					break 'b6;
				} else {
					v65 = splat(v13 as u32);
					break 'b6;
				}
			}
			'b9: {
				v66 = bsl_r(v54, splat(4294967295u32 as u32), v65);
				v68 = cne_r(v66, splat(4294967295u32 as u32));
				v69 = and_r(v5, v68);
				v70 = any(&v69);
				if v70 {
					v72 = i8a186a0d6c1fc995(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v69, a0, a2, v66, a3, a4);
					(v75, v76) = (v69, v72);
					break 'b9;
				} else {
					(v75, v76) = (v11, splat(v13 as u32));
					break 'b9;
				}
			}
			v77 = bic_r(v5, v75);
			v78 = any(&v77);
			if v78 {
				'b14: {
					v82 = orr_r(ceq_r(v48, splat(1u32 as u32)), v51);
					v83 = and_r(v77, v82);
					v84 = any(&v83);
					if v84 {
						v87 = iea0d9792a67c2df7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v83, a0, a2, false, a3, a4);
						v88 = bsl_r(v83, v87, v76);
						v89 = orr_r(v75, v83);
						(v92, v93) = (v89, v88);
						break 'b14;
					} else {
						(v92, v93) = (v75, v76);
						break 'b14;
					}
				}
				v94 = bic_r(v77, v92);
				v95 = any(&v94);
				if v95 {
					'b19: {
						v98 = ceq_r(v48, splat(7u32 as u32));
						v99 = and_r(v94, v98);
						v100 = bic_r(v94, v98);
						v101 = any(&v99);
						if v101 {
							v104 = fla(cx.fp as u64 + 10240, 4);
							v105 = i902ea7e0d2012f1c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v99, a0, a1, a2);
							v106 = v105;
							v107 = bic_r(v99, v106);
							{ let i = words2(iota(0)); stj_u32(v99, bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					'b24: {
						v112 = any(&v100);
						if v112 {
							'b25: {
								v114 = ceq_r(v48, splat(4u32 as u32));
								v115 = v114;
								v116 = and_r(v100, v115);
								v117 = any(&v116);
								if v117 {
									v129 = lda_u64(v44, v116);
									v133 = lda_u32(add64(v129, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v116);
									v137 = bsl_r(v116, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v114);
									v140 = v137;
									break 'b25;
								} else {
									v140 = v114;
									break 'b25;
								}
							}
							'b33: {
								v141 = v140;
								v142 = and_r(v100, v141);
								v143 = bic_r(v100, v141);
								v144 = any(&v142);
								if v144 {
									'b34: {
										v146 = fla(cx.fp as u64 + 10240, 4);
										v147 = i42513922ccdd268c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v142, a0, a2, 0u32);
										v148 = ceq_r(v147, R([vdupq_n_u32(0); 2]));
										v149 = v148;
										v150 = and_r(v142, v149);
										v151 = any(&v150);
										if v151 {
											v156 = i42513922ccdd268c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v150, a0, a2, 1u32);
											v158 = bsl_r(v150, ceq_r(v156, R([vdupq_n_u32(0); 2])), v148);
											v161 = v158;
											break 'b34;
										} else {
											v161 = v148;
											break 'b34;
										}
									}
									v162 = v161;
									v163 = bic_r(v142, v162);
									{ let i = words2(iota(0)); stj_u32(v142, bsl_r(v163, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v154 = any(&v143);
							if v154 {
								'b39: {
									v169 = orr_r(ceq_r(v48, splat(3u32 as u32)), v114);
									v170 = and_r(v143, v169);
									v171 = bic_r(v143, v169);
									v172 = any(&v170);
									if v172 {
										v175 = fla(cx.fp as u64 + 10240, 4);
										v176 = iea0d9792a67c2df7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v170, a0, a2, true, splat64(0u64 as u64), splat(0u32 as u32));
										v177 = cgt_r(v176, splat(0u32 as u32));
										v178 = lda_u64(v44, v170);
										v182 = lda_u32(add64(v178, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v170);
										v186 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v182.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
										v189 = cne_r(and_r(v177, splat(1)), v186);
										v190 = bic_r(v170, v189);
										{ let i = words2(iota(0)); stj_u32(v170, bsl_r(v190, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b39;
									} else {
										break 'b39;
									}
								}
								v195 = any(&v171);
								if v195 {
									v197 = fla(cx.fp as u64 + 10240, 4);
									v198 = lda_u64(v44, v171);
									v202 = lda_u32(add64(v198, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v171);
									v203 = and_r(v202, splat(255u32 as u32));
									v205 = i7b2a7756b65fad08(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v171, a0, add_r(a2, splat(32u32 as u32)));
									v207 = i7b2a7756b65fad08(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v171, a0, add_r(a2, splat(48u32 as u32)));
									v208 = i666126ce3a9f4857(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v171, v203, v205, v207);
									v209 = v208;
									v210 = bic_r(v171, v209);
									{ let i = words2(iota(0)); stj_u32(v171, bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64 + 10240)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b24;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					'b30: {
						v120 = fla(cx.fp as u64 + 10240, 4);
						v121 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 10240)) as *const u32).add(4 * r))));
						v122 = ceq_r(v121, splat(1u32 as u32));
						v125 = and_r(v122, ne64(a3, splat64(0u64 as u64)));
						v126 = and_r(v94, v125);
						v127 = any(&v126);
						if v127 {
							v216 = lda_u64(add64(a0, splat64(192u64 as u64)), v126);
							v218 = lda_u32(add64(a0, splat64(200u64 as u64)), v126);
							id224f8a7cf1374fe(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v126, v216, v218, a3, a4, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
							break 'b30;
						} else {
							break 'b30;
						}
					}
					v222 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 10240)) as *const u32).add(4 * r))));
					v223 = bsl_r(v94, v222, v93);
					v59 = v223;
					break 'b5;
				} else {
					v59 = v93;
					break 'b5;
				}
			} else {
				v59 = v76;
				break 'b5;
			}
		} else {
			v57 = id0bdbee2dd797ca9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v28, v32, a2, v37, a4);
			v59 = v57;
			break 'b5;
		}
	}
	return v59;
}

/// `clif_f16_end`, called.
pub(super) unsafe fn i8602e02f5aa6530f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v8 = i7d4367e51831a109(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = ib73fa2c466717aa0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `runs_row_digest`, called.
pub(super) unsafe fn i8647c2015b4b7a25(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<4> {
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
				v15 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, splat64(a0 as u64), splat(a1 as u32), splat(v14 as u32));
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

/// `drop_parts_clear_items_n`, called.
pub(super) unsafe fn i865ebbf033f10fb7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v13 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `rel_claim_rows`, called.
pub(super) unsafe fn i8675419a723ff5e1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v26: u64;
	let mut v27: bool;
	let mut v28: u32;
	let mut v32: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v40: i64;
	let mut v43: i32;
	let mut v47: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v74: u64;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v82: R<4>;
	let mut v85: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v107: bool;
	let mut v193: u64;
	let mut v194: u32;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v160: R<2>;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v157: R<2>;
	let mut v188: R<2>;
	v4 = k;
	v11 = 0u32;
	v15 = R([vdupq_n_u32(0); 2]);
	v26 = 0u64;
	v27 = false;
	v28 = a3.wrapping_add(40u32);
	v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v36 = (((a0.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
	v37 = v28.wrapping_add(24u32);
	v40 = (((v37 & ((!7u32)))) as i64);
	v43 = (((a0.wrapping_add(((v37 as u64))) as u64)) as *const i32).read_unaligned();
	v47 = (v40.wrapping_add((((v43 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v50 = a0.wrapping_add(((v28.wrapping_add(12u32) as u64)));
	v51 = (((v50 as u64)) as *const u32).read_unaligned();
	(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v4, splat(v51 as u32), splat64(v26 as u64), splat64(v26 as u64), splat64(v26 as u64), splat(v11 as u32), splat(if v27 { u32::MAX } else { 0 }), v15, splat64(v26 as u64), splat64(v26 as u64));
	'l1: loop {
		'b6: {
			v63 = any(&v53);
			if v63 {
				v70 = R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))));
				v73 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v70, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64));
				v74 = (v32 as u64);
				v75 = shl64(v73, (v74 as u32) % 64);
				v77 = cat_w(and_r(v54, splat(3)), R([vdupq_n_u32(0); 2]));
				v82 = bsl_w(v53, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(splat(v32 as u32), v70), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), v55);
				v85 = bsl_w(v53, add64(v75, mul64(v77, v82)), v56);
				v88 = lt64(v85, splat64(((a4 as u64)) as u64));
				v89 = and_r(v53, v88);
				v90 = any(&v89);
				if v90 {
					v98 = bsl_w(v89, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(splat(v32 as u32), R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), v57);
					v99 = lo::<2, 4>(v98);
					(v102, v103, v104, v105, v106) = (v89, splat(0u32 as u32), v58, v59, v60);
					'l7: loop {
						'b15: {
							v107 = any(&v102);
							if v107 {
								v116 = clt_r(v103, splat(v36 as u32));
								v117 = and_r(v102, v116);
								v118 = any(&v117);
								if v118 {
									'b20: {
										v122 = add_r(splat(v47 as u32), mul_r(v103, splat(776u32 as u32)));
										v123 = add_r(v122, splat(0u32 as u32));
										v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v117, v123), 1);
										v127 = mul_r(v99, v126);
										v129 = cge_r(v127, splat(16384u32 as u32));
										v130 = and_r(v117, v129);
										v131 = bic_r(v117, v129);
										v133 = bsl_r(v131, splat(64u32 as u32), bsl_r(v130, splat(16384u32 as u32), v104));
										v134 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v117, a1, a2, v127, v133);
										v136 = ceq_r(v134, splat(4294967295u32 as u32));
										v137 = and_r(v117, v136);
										v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v105);
										v139 = orr_r(v106, v137);
										v140 = bic_r(v117, v139);
										v141 = any(&v140);
										if v141 {
											v144 = add_r(v122, splat(8u32 as u32));
											v146 = add_r(v144, mul_r(splat(8u32 as u32), v54));
											v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 2])));
											v149 = cat_w(v134, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v146); stj_u64(v140, sub64(v149, cat_w(v122, R([vdupq_n_u32(0); 2]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v141 {
										v157 = bsl_r(v140, add_r(v103, splat(1u32 as u32)), v103);
										(v102, v103, v104, v105, v106) = (v140, v157, v133, v138, v139);
										continue 'l7;
									} else {
										(v109, v110, v111) = (v139, v133, v138);
										break 'b15;
									}
								} else {
									(v109, v110, v111) = (v106, v104, v105);
									break 'b15;
								}
							} else {
								(v109, v110, v111) = (v106, v104, v105);
								break 'b15;
							}
						}
						'b21: {
							v112 = bic_r(v89, v109);
							v113 = any(&v112);
							if v113 {
								v160 = add_r(v54, splat(1u32 as u32));
								(((v50 as u64)) as *mut u32).write_unaligned((words2(v160)[last(&v112)] as u32));
								v164 = a0.wrapping_add(((v28.wrapping_add(4u32) as u64)));
								v165 = R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-2))));
								v169 = shl64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v165, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), (v74 as u32) % 64);
								v171 = cat_w(and_r(v160, splat(3)), R([vdupq_n_u32(0); 2]));
								v176 = bsl_w(v112, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(splat(v32 as u32), v165), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), v61);
								v179 = bsl_w(v112, add64(v169, mul64(v171, v176)), v62);
								(((v164 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v179)))[last(&v112)] as u32));
								(v184, v185) = (v176, v179);
								break 'b21;
							} else {
								(v184, v185) = (v61, v62);
								break 'b21;
							}
						}
						if v113 {
							v188 = bsl_r(v112, add_r(v54, splat(1u32 as u32)), v54);
							(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v112, v188, v82, v85, v98, v110, v111, v109, v184, v185);
							continue 'l1;
						} else {
							(v65, v66) = (v109, v111);
							break 'b6;
						}
					}
				} else {
					(v65, v66) = (v60, v59);
					break 'b6;
				}
			} else {
				(v65, v66) = (v60, v59);
				break 'b6;
			}
		}
		'b12: {
			v67 = bic_r(v4, v65);
			v68 = any(&v67);
			if v68 {
				v193 = a0.wrapping_add(((v28.wrapping_add(0u32) as u64)));
				v194 = (((v193 as u64)) as *const u32).read_unaligned();
				(((v193 as u64)) as *mut u32).write_unaligned(v194.wrapping_add(a4));
				v197 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
				v200 = v197;
				break 'b12;
			} else {
				v200 = v66;
				break 'b12;
			}
		}
		return v200;
	}
}

/// `probe_none`, called.
pub(super) unsafe fn i86a79ec3fb1deacf(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	v3 = k;
	v9 = fla(cx.fp as u64 + 5888, 368);
	cpy(at((cx.fp as u64 + 5888), iota(0), 368), [(a0 as u64); 8], &v3, 176);
	v11 = fla(cx.fp as u64 + 6196, 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla(cx.fp as u64 + 6200, 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 6204, 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6192, 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 6208, 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 6212, 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 6216, 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 6220, 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 6224, 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 6228, 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 6232, 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 6240, 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 6248, 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 6064, 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 6184, 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 6188, 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 6152, 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 6160, 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 6168, 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla(cx.fp as u64 + 6176, 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla(cx.fp as u64 + 17920, 368);
	cpy(at((cx.fp as u64 + 17920), iota(0), 368), at((cx.fp as u64 + 5888), iota(0), 368), &v3, 368);
	return ;
}

/// `rr_next`, called.
pub(super) unsafe fn i86b3ec673fa41e38(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(8u64 as u64));
			v14 = lda_u64(v13, v0);
			v15 = add64(a0, splat64(32u64 as u64));
			v16 = lda_u64(v13, v0);
			v17 = ic05ee6dbca8098b8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v14, v15, v16, a2);
			v18 = lda_u64(v13, v0);
			v19 = lda_u64(v13, v0);
			v20 = ic05ee6dbca8098b8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v18, v15, v19, a1);
			v22 = clt_r(v17, v20);
			v23 = bic_r(v0, v22);
			v24 = bsl_r(v23, splat(4294967295u32 as u32), v17);
			v28 = v24;
			break 'b3;
		} else {
			v26 = i4d539b3935b629e0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `consolidate_sort_items_inner`, called.
pub(super) unsafe fn i86bcdbdde492d4ae(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 2])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 2])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = idad1e42003fff86e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words2(v177)[first(&v101)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i23a983c8246576f9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

