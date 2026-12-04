//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_doc`, called.
pub(super) unsafe fn i43629f6db08a68ca(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64) {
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
			icc3d11bffbd7aef6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, splat64(a3 as u64));
			v74 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		} else {
			i6885903e176e43ae(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v57, v27, v61, v41, v47, v66, a3);
			v78 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		}
	}
	v81 = fla(cx.fp as u64 + 11776, 168);
	cpy(at((cx.fp as u64 + 11776), iota(0), 168), at((cx.fp as u64 + 6400), iota(0), 168), &v0, 168);
	return ;
}

/// `wv_run_bound`, called.
pub(super) unsafe fn i439863c4f919a142(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v79: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v80: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(208u64 as u64));
			v19 = fla(cx.fp as u64 + 11264, 48);
			cpy(at((cx.fp as u64 + 11264), iota(0), 48), l64(v18), &v0, 48);
			v21 = fla(cx.fp as u64 + 11308, 48);
			v22 = ld_u32(((cx.fp as u64 + 11308)) as *const u8, iota(0), 48);
			v23 = ceq_r(v22, splat(2u32 as u32));
			v24 = v23;
			v25 = and_r(v0, v24);
			v26 = fla(cx.fp as u64 + 11300, 48);
			v27 = ld_u32(((cx.fp as u64 + 11300)) as *const u8, iota(0), 48);
			v29 = and_r(v23, ceq_r(v27, splat(1u32 as u32)));
			v30 = v29;
			v31 = and_r(v0, v30);
			v32 = fla(cx.fp as u64 + 11296, 48);
			v33 = ld_u32(((cx.fp as u64 + 11296)) as *const u8, iota(0), 48);
			v36 = and_r(v29, cne_r(v33, splat(0u32 as u32)));
			v37 = and_r(v0, v36);
			v38 = bic_r(v0, v37);
			v39 = any(&v38);
			if v39 {
				v45 = fla(cx.fp as u64 + 9472, 4);
				{ let i = words2(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v47 = i7f14559f35ee2f66(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, a1, a2, v45);
				v49 = ceq_r(v47, splat(4294967295u32 as u32));
				v50 = and_r(v38, v49);
				v51 = orr_r(v37, v50);
				v52 = bic_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					v56 = fla(cx.fp as u64 + 16896, 48);
					cpy(at((cx.fp as u64 + 16896), iota(0), 48), l64(v18), &v52, 48);
					v58 = ld_u64(((cx.fp as u64 + 16896)) as *const u8, iota(0), 48);
					v59 = fla(cx.fp as u64 + 16920, 48);
					v60 = ld_u32(((cx.fp as u64 + 16920)) as *const u8, iota(0), 48);
					v65 = lda_u32(add64(v58, mul64(cat_w(add_r(v60, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v52);
					v66 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v52, a0, v65);
					v67 = add64(a0, splat64(224u64 as u64));
					v68 = lda_u64(v67, v52);
					v71 = lda_u32(add64(v68, cat_w(v47, R([vdupq_n_u32(0); 2]))), v52);
					(v74, v75, v76) = (v52, v71, splat(0u32 as u32));
					'l8: loop {
						'b13: {
							v77 = any(&v74);
							if v77 {
								v83 = cne_r(v75, splat(0u32 as u32));
								v84 = and_r(v74, v83);
								v85 = any(&v84);
								if v85 {
									v88 = sub_r(v75, splat(1u32 as u32));
									v89 = id5b5a144eb46a143(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v84, a0, a1, v66, v88);
									v90 = v89;
									v91 = and_r(v84, v90);
									v93 = bsl_r(v91, add_r(v76, splat(1u32 as u32)), v76);
									v94 = bic_r(v84, v51);
									v95 = any(&v94);
									if v95 {
										v98 = lda_u64(v67, v94);
										v99 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 9472)) as *const u32).add(4 * r))));
										v104 = lda_u32(add64(v98, cat_w(add_r(v99, mul_r(splat(4u32 as u32), v88)), R([vdupq_n_u32(0); 2]))), v94);
										v105 = bsl_r(v94, v104, v75);
										(v74, v75, v76) = (v94, v105, v93);
										continue 'l8;
									} else {
										v79 = v93;
										break 'b13;
									}
								} else {
									v79 = v76;
									break 'b13;
								}
							} else {
								v79 = v76;
								break 'b13;
							}
						}
						v80 = bsl_r(v52, v79, splat(0u32 as u32));
						v43 = v80;
						break 'b5;
					}
				} else {
					v43 = splat(0u32 as u32);
					break 'b5;
				}
			} else {
				v43 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v41 = idc78fc695c03f098(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `runs_get`, called.
pub(super) unsafe fn i43a07b67cb6eb116(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `sk_log2_q30`, called.
pub(super) unsafe fn i43b5140931deb7d4(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v5: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u32;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: bool;
	let mut v36: u32;
	v5 = k;
	v10 = { let w0 = l64(a0); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v13 = sub64(splat64(63u64 as u64), cat_w((lo::<2, 4>(v10)), R([vdupq_n_u32(0); 2])));
	v15 = shrv64(shl64(a0, (30u64 as u32) % 64), and_r(lo::<2, 4>(v13), splat(63)));
	(v17, v18, v19) = (v15, splat64(0u64 as u64), 0u32);
	'l1: loop {
		'b6: {
			v21 = shr64(mul64(v17, v17), (30u64 as u32) % 64);
			v22 = shl64(v18, (1u64 as u32) % 64);
			v25 = ge64(v21, splat64(1u64.wrapping_shl(31u64 as u32) as u64));
			v26 = and_r(v5, v25);
			v28 = bsl_w(v26, shr64(v21, (1u64 as u32) % 64), v21);
			v30 = bsl_w(v26, orr_r(v22, splat64(1u64 as u64)), v22);
			v31 = any(&v5);
			if v31 {
				v36 = v19.wrapping_add(1u32);
				if v31 {
					if ((v36 < 30u32)) {
						(v17, v18, v19) = (v28, v30, v36);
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
		return orr_r(shl64(v13, (30u64 as u32) % 64), v30);
	}
}

/// `intern_scan_items_inner`, called.
pub(super) unsafe fn i43be1a49df526b05(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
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

/// `wv_ends_here`, called.
pub(super) unsafe fn i440bdfa0b58b7f57(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v39: R<2>;
	'b3: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = lda_u32(add64(a1, splat64(324u64 as u64)), v1);
			v30 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v23, a2), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
			v31 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v30, splat(a3 as u32));
			v34 = lda_u32(add64(a0, cat_w(v31, R([vdupq_n_u32(0); 2]))), v1);
			v35 = ceq_r(v34, splat(6u32 as u32));
			v37 = orr_r(v35, ceq_r(v34, splat(8u32 as u32)));
			v41 = v37;
			break 'b3;
		} else {
			v39 = i44c8b7749dbb4dc5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2, a3);
			v41 = v39;
			break 'b3;
		}
	}
	return v41;
}

/// `state_first`, called.
pub(super) unsafe fn i444e41664ef9a2cf(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v27: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = fla(cx.fp as u64 + 6400, 368);
				v12 = fla(cx.fp as u64 + 18176, 368);
				if v9 {
					ib5f08e89a291063b(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, a0, splat(a1 as u32), a2, a3);
					v19 = fla(cx.fp as u64 + 60928, 368);
					cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 60928), iota(0), 368), &v0, 368);
					break 'b6;
				} else {
					i3e0ceecc0f4efe67(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v5, a1, a2, a3);
					v23 = fla(cx.fp as u64 + 60928, 368);
					cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 60928), iota(0), 368), &v0, 368);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v0, 368);
			v27 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v11);
			v16 = v27;
			break 'b5;
		} else {
			v14 = i33e4e393e6f0ea64(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `wv_xwalk`, called.
pub(super) unsafe fn i445a68fa3d322ffd(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: bool, a3: u64, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v68: u32;
	let mut v75: u32;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v282: u64;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v290: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v315: R<4>;
	let mut v317: R<4>;
	let mut v318: R<4>;
	let mut v319: R<2>;
	let mut v324: R<2>;
	let mut v325: R<4>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v333: bool;
	let mut v390: R<4>;
	let mut v392: R<4>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v153: u32;
	let mut v160: u32;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v348: u64;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v353: R<2>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v463: R<4>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v181: bool;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v474: bool;
	let mut v526: u64;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v365: R<4>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v533: R<2>;
	let mut v536: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v387: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v501: R<2>;
	let mut v544: bool;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: bool;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v562: R<2>;
	let mut v611: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v576: R<2>;
	let mut v626: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v633: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v581: R<2>;
	let mut v583: R<2>;
	let mut v586: R<2>;
	let mut v641: R<4>;
	let mut v643: R<4>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: bool;
	let mut v651: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v665: bool;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: bool;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v608: R<2>;
	let mut v677: R<4>;
	let mut v678: R<4>;
	let mut v680: R<4>;
	let mut v683: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v781: bool;
	let mut v691: bool;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v696: R<2>;
	let mut v697: R<4>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v799: R<2>;
	let mut v711: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: bool;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v812: R<2>;
	let mut v722: R<4>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v726: R<2>;
	let mut v729: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: bool;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: bool;
	let mut v817: R<2>;
	let mut v819: R<2>;
	let mut v822: R<2>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v739: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: bool;
	let mut v827: R<2>;
	let mut v829: R<2>;
	let mut v832: R<2>;
	let mut v744: R<2>;
	let mut v746: R<2>;
	let mut v749: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: bool;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: bool;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v846: R<2>;
	let mut v847: bool;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v854: R<2>;
	let mut v771: R<2>;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v39 = add_r(a1, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v3, v39), 1);
		v43 = i71431aa99c991e87(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v32, v42);
		v45 = ceq_r(v43, splat(4294967295u32 as u32));
		v46 = and_r(v3, v45);
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			'b8: {
				v50 = add_r(a1, splat(12u32 as u32));
				v52 = add64(splat64(v34 as u64), cat_w(v50, R([vdupq_n_u32(0); 2])));
				v53 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v47, v50), 1);
				v57 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v58 = and_r(v47, v57);
				v59 = any(&v58);
				if v59 {
					'b11: {
						v64 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v58, v50), 1);
						v66 = and_r(R(core::array::from_fn(|r| vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v67 = v36.wrapping_add(324u64);
						v68 = (((v67 as u64)) as *const u32).read_unaligned();
						v75 = (((v36.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v68.wrapping_mul(v38).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v77 = i7eec9579df043ed7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v58, a0, v43, v66, ((v75 as i32)));
						v78 = a0.wrapping_add(208u64);
						v79 = ieadd1a37dcd540f4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v58, v32, v78, v43);
						v81 = ceq_r(v77, splat(4294967295u32 as u32));
						v82 = and_r(v58, v81);
						v83 = any(&v82);
						if v83 {
							'b14: {
								v93 = cne_r(v79, splat(4294967295u32 as u32));
								v94 = and_r(v82, v93);
								v95 = bic_r(v82, v93);
								v96 = any(&v94);
								if v96 {
									v104 = i33b624e8fe000a36(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v94, a0, a1, v79, a2, a3, a4, 0u32);
									v107 = v104;
									break 'b14;
								} else {
									v107 = splat(v14 as u32);
									break 'b14;
								}
							}
							v109 = bsl_r(v82, bsl_r(v95, splat(0u32 as u32), v107), splat(0u32 as u32));
							v110 = orr_r(v46, v82);
							(v99, v100) = (v110, v109);
							break 'b11;
						} else {
							(v99, v100) = (v46, splat(0u32 as u32));
							break 'b11;
						}
					}
					v101 = bic_r(v58, v99);
					v102 = any(&v101);
					if v102 {
						v112 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v101, v50), 1);
						v115 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v119 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32))));
						v122 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v101, v119), 1);
						v125 = and_r(v115, ceq_r(v122, splat(4294967295u32 as u32)));
						v126 = and_r(v101, v125);
						v127 = bsl_r(v126, splat(0u32 as u32), v100);
						v128 = orr_r(v99, v126);
						v129 = bic_r(v101, v128);
						v130 = any(&v129);
						if v130 {
							'b29: {
								v133 = v115;
								v134 = and_r(v129, v133);
								v135 = bic_r(v129, v133);
								v136 = any(&v134);
								if v136 {
									v139 = i3639bd77c5ca0ccb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v134, a0, v122);
									v142 = v139;
									break 'b29;
								} else {
									v142 = splat(v14 as u32);
									break 'b29;
								}
							}
							'b41: {
								v143 = bsl_r(v135, splat(0u32 as u32), v142);
								v144 = ieadd1a37dcd540f4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v129, v32, v78, v43);
								v145 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v129, v50), 1);
								v148 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v149 = v148;
								v150 = and_r(v129, v149);
								v151 = any(&v150);
								if v151 {
									v153 = (((v67 as u64)) as *const u32).read_unaligned();
									v160 = (((v36.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v153.wrapping_mul(v38).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v163 = bsl_r(v150, splat(if ((((v160 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v148);
									v166 = v163;
									break 'b41;
								} else {
									v166 = v148;
									break 'b41;
								}
							}
							v167 = fla(cx.fp as u64 + 12288, 368);
							v168 = fla(cx.fp as u64 + 24064, 368);
							ie76a72f4668cd0f0(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v129, a0, a1, v43, v77);
							v170 = fla(cx.fp as u64 + 71680, 368);
							cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v129, 368);
							cpy(at((cx.fp as u64 + 12288), iota(0), 368), at((cx.fp as u64 + 24064), iota(0), 368), &v129, 368);
							ied16c6fc4a84c810(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v129, splat64(a0 as u64), v167, v43, v144);
							v174 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v129, v167);
							(v176, v177, v178, v179, v180) = (v129, v174, v128, splat(0u32 as u32), v127);
							'l47: loop {
								'b62: {
									v181 = any(&v176);
									if v181 {
										v190 = cne_r(v177, splat(4294967295u32 as u32));
										v191 = and_r(v176, v190);
										v192 = any(&v191);
										if v192 {
											'b81: {
												v195 = and_r(v191, v133);
												v196 = any(&v195);
												if v196 {
													'b87: {
														v199 = cge_r(v177, v143);
														v200 = v199;
														v201 = bic_r(v195, v200);
														v202 = any(&v201);
														if v202 {
															v212 = ic2b5f995cd44d025(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v201, a0, v122, v177);
															v214 = bsl_r(v201, ceq_r(v212, R([vdupq_n_u32(0); 2])), v199);
															v217 = v214;
															break 'b87;
														} else {
															v217 = v199;
															break 'b87;
														}
													}
													v218 = bsl_r(v195, v217, v115);
													v205 = v218;
													break 'b81;
												} else {
													v205 = v115;
													break 'b81;
												}
											}
											'b98: {
												v206 = v205;
												v207 = and_r(v191, v206);
												v208 = bic_r(v191, v207);
												v209 = bic_r(v208, v178);
												v210 = any(&v209);
												if v210 {
													v220 = i0c393d679caef12c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v209, a0, a1, v43, v77, v177);
													v222 = ceq_r(v220, R([vdupq_n_u32(0); 2]));
													v223 = and_r(v209, v222);
													v224 = orr_r(v207, v223);
													v225 = bic_r(v209, v224);
													v226 = bic_r(v225, v178);
													v227 = any(&v226);
													if v227 {
														'b115: {
															v236 = cne_r(v144, splat(4294967295u32 as u32));
															v237 = v236;
															v238 = and_r(v226, v237);
															v239 = any(&v238);
															if v239 {
																v242 = icf773872722f1c5e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v238, a0, v32, v78, v43, v144, v77, v177, v166);
																v244 = bsl_r(v238, ceq_r(v242, R([vdupq_n_u32(0); 2])), v236);
																v247 = v244;
																break 'b115;
															} else {
																v247 = v236;
																break 'b115;
															}
														}
														v248 = v247;
														v249 = and_r(v226, v248);
														v250 = orr_r(v224, v249);
														v251 = bic_r(v226, v250);
														v252 = bic_r(v251, v178);
														v253 = any(&v252);
														if v253 {
															v255 = ia0ba6ebf2ad9327a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v252, splat64(a0 as u64), a1, v177, splat((1i64 as i32) as u32), splat64(a3 as u64), a4, v179);
															v256 = bsl_r(v252, v255, v179);
															if a2 {
																v259 = bsl_r(v252, v255, v180);
																v260 = orr_r(v178, v252);
																(v230, v231, v232) = (v260, v256, v259);
																break 'b98;
															} else {
																(v230, v231, v232) = (v178, v256, v180);
																break 'b98;
															}
														} else {
															(v230, v231, v232) = (v178, v179, v180);
															break 'b98;
														}
													} else {
														(v230, v231, v232) = (v178, v179, v180);
														break 'b98;
													}
												} else {
													(v230, v231, v232) = (v178, v179, v180);
													break 'b98;
												}
											}
											v233 = bic_r(v191, v230);
											v234 = any(&v233);
											if v234 {
												v263 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v233, v167);
												v264 = bsl_r(v233, v263, v177);
												(v176, v177, v178, v179, v180) = (v233, v264, v230, v231, v232);
												continue 'l47;
											} else {
												(v183, v184, v185) = (v230, v231, v232);
												break 'b62;
											}
										} else {
											(v183, v184, v185) = (v178, v179, v180);
											break 'b62;
										}
									} else {
										(v183, v184, v185) = (v178, v179, v180);
										break 'b62;
									}
								}
								v186 = bic_r(v129, v183);
								v187 = any(&v186);
								if v187 {
									'b90: {
										v268 = cne_r(v144, splat(4294967295u32 as u32));
										v269 = and_r(v186, v268);
										v270 = bic_r(v186, v268);
										v271 = any(&v269);
										if v271 {
											v274 = i6016fd2258b742a4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v269, a0, a1, v144, a2, a3, a4, v184);
											v277 = v274;
											break 'b90;
										} else {
											v277 = splat(v14 as u32);
											break 'b90;
										}
									}
									v279 = bsl_r(v186, bsl_r(v270, v184, v277), v185);
									v280 = orr_r(v183, v186);
									(v86, v87, v88) = (v280, v279, v184);
									break 'b8;
								} else {
									(v86, v87, v88) = (v183, v185, v184);
									break 'b8;
								}
							}
						} else {
							(v86, v87, v88) = (v128, v127, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v86, v87, v88) = (v99, v100, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v86, v87, v88) = (v46, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v89 = bic_r(v47, v86);
			v90 = any(&v89);
			if v90 {
				'b23: {
					v282 = a0.wrapping_add(208u64);
					v283 = i9b8910276b3dc34b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v89, v32, v282, v43);
					v285 = cne_r(v283, splat(4294967295u32 as u32));
					v286 = and_r(v89, v285);
					v287 = any(&v286);
					if v287 {
						v290 = fla(cx.fp as u64 + 36864, 48);
						cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v282 as u64); 8], &v286, 48);
						v292 = fla(cx.fp as u64 + 36872, 48);
						v293 = ld_u64(((cx.fp as u64 + 36872)) as *const u8, iota(0), 48);
						v298 = lda_u32(add64(v293, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v283)), R([vdupq_n_u32(0); 2]))), v286);
						v299 = ib3802049aec2c3c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v286, v282, v283);
						v301 = cge_r(v298, v299);
						v302 = and_r(v286, v301);
						v303 = bsl_r(v302, splat(0u32 as u32), v87);
						v304 = orr_r(v86, v302);
						v305 = bic_r(v286, v304);
						v306 = any(&v305);
						if v306 {
							v315 = fla(cx.fp as u64 + 42496, 48);
							cpy(at((cx.fp as u64 + 42496), iota(0), 48), [(v282 as u64); 8], &v305, 48);
							v317 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 48);
							v318 = fla(cx.fp as u64 + 42520, 48);
							v319 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 48);
							v324 = lda_u32(add64(v317, mul64(cat_w(add_r(v319, v283), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v305);
							v325 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v305, a0, v324);
							(v328, v329, v330, v331, v332) = (v305, v298, v304, v88, v303);
							'l26: loop {
								'b38: {
									v333 = any(&v328);
									if v333 {
										v343 = clt_r(v329, v299);
										v344 = and_r(v328, v343);
										v345 = any(&v344);
										if v345 {
											'b48: {
												v348 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v344, a0);
												if ((v348 != 0u64)) {
													{ let b = bits(&v344); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v348.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b65: {
												v356 = i9beb5854b8bce912(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v344, splat64(a0 as u64), a1, v325, v329);
												v358 = ceq_r(v356, R([vdupq_n_u32(0); 2]));
												v359 = and_r(v344, v358);
												v360 = bic_r(v344, v359);
												v361 = bic_r(v360, v330);
												v362 = any(&v361);
												if v362 {
													v365 = lda_u64(add64(v325, splat64(600u64 as u64)), v361);
													v371 = lda_u32(add64(v325, add64(v365, cat_w(mul_r(splat(4u32 as u32), v329), R([vdupq_n_u32(0); 2])))), v361);
													v372 = ia0ba6ebf2ad9327a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v361, splat64(a0 as u64), a1, v329, v371, splat64(a3 as u64), a4, v331);
													v373 = bsl_r(v361, v372, v331);
													if a2 {
														v382 = bsl_r(v361, v372, v332);
														v383 = orr_r(v330, v361);
														(v376, v377, v378) = (v383, v373, v382);
														break 'b65;
													} else {
														(v376, v377, v378) = (v330, v373, v332);
														break 'b65;
													}
												} else {
													(v376, v377, v378) = (v330, v331, v332);
													break 'b65;
												}
											}
											v379 = bic_r(v344, v376);
											v380 = any(&v379);
											if v380 {
												v387 = bsl_r(v379, add_r(v329, splat(1u32 as u32)), v329);
												(v328, v329, v330, v331, v332) = (v379, v387, v376, v377, v378);
												continue 'l26;
											} else {
												(v335, v336, v337) = (v376, v377, v378);
												break 'b38;
											}
										} else {
											(v335, v336, v337) = (v330, v331, v332);
											break 'b38;
										}
									} else {
										(v335, v336, v337) = (v330, v331, v332);
										break 'b38;
									}
								}
								v338 = bic_r(v305, v335);
								v339 = bsl_r(v338, v336, v337);
								v340 = orr_r(v335, v338);
								(v309, v310, v311) = (v340, v339, v336);
								break 'b23;
							}
						} else {
							(v309, v310, v311) = (v304, v303, v88);
							break 'b23;
						}
					} else {
						(v309, v310, v311) = (v86, v87, v88);
						break 'b23;
					}
				}
				v312 = bic_r(v89, v309);
				v313 = any(&v312);
				if v313 {
					v390 = fla(cx.fp as u64 + 36864, 48);
					cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v282 as u64); 8], &v312, 48);
					v392 = fla(cx.fp as u64 + 36896, 48);
					v393 = ld_u32(((cx.fp as u64 + 36896)) as *const u8, iota(0), 48);
					v394 = cle_r(v393, splat(1u32 as u32));
					v395 = v394;
					v396 = bic_r(v312, v395);
					v397 = fla(cx.fp as u64 + 36900, 48);
					v398 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 48);
					v402 = ceq_r(orr_r(v394, ceq_r(v398, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v403 = and_r(v312, v402);
					v404 = bsl_r(v403, splat(0u32 as u32), v310);
					v405 = orr_r(v309, v403);
					v406 = bic_r(v312, v405);
					v407 = any(&v406);
					if v407 {
						'b46: {
							v410 = mul_r(splat(8u32 as u32), v43);
							v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(2u32 as u32))));
							v416 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v413), 1);
							v419 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(3u32 as u32))));
							v422 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v419), 1);
							v423 = i3639bd77c5ca0ccb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v406, a0, v416);
							v424 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v406, v50), 1);
							v428 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v424.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v429 = bic_r(v406, v428);
							v431 = bsl_r(v429, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v432 = ib174b33bd2042f43(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v406, a0);
							v433 = v431;
							v434 = id09839cecc425d95(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v406, v282, v433, splat(if v432 { u32::MAX } else { 0 }));
							v435 = sub_r(R([vdupq_n_u32(0); 2]), v433);
							v436 = id09839cecc425d95(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v406, v282, v435, splat(if v432 { u32::MAX } else { 0 }));
							v438 = ceq_r(v422, splat(4294967295u32 as u32));
							v439 = and_r(v406, v438);
							v440 = any(&v439);
							if v440 {
								v443 = ceq_r(v416, splat(4294967295u32 as u32));
								v446 = orr_r(v443, ceq_r(v436, R([vdupq_n_u32(0); 2])));
								v447 = and_r(v439, v446);
								v448 = bsl_r(v447, splat(0u32 as u32), v404);
								v449 = orr_r(v405, v447);
								v450 = bic_r(v439, v449);
								v451 = any(&v450);
								if v451 {
									v460 = fla(cx.fp as u64 + 12544, 368);
									v461 = fla(cx.fp as u64 + 24320, 368);
									i86a79ec3fb1deacf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, a0, v416);
									v463 = fla(cx.fp as u64 + 54784, 368);
									cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v450, 368);
									cpy(at((cx.fp as u64 + 12544), iota(0), 368), at((cx.fp as u64 + 24320), iota(0), 368), &v450, 368);
									v466 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, v460);
									(v469, v470, v471, v472, v473) = (v450, v466, v449, v311, v448);
									'l49: loop {
										'b68: {
											v474 = any(&v469);
											if v474 {
												v484 = cne_r(v470, splat(4294967295u32 as u32));
												v485 = and_r(v469, v484);
												v486 = any(&v485);
												if v486 {
													'b84: {
														v489 = i0c393d679caef12c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v485, a0, a1, v43, v416, v470);
														v490 = ceq_r(v489, R([vdupq_n_u32(0); 2]));
														v491 = v490;
														v492 = bic_r(v485, v491);
														v493 = any(&v492);
														if v493 {
															v496 = ia6d85960527a08a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v492, a0, a1, v43, v470, (-1i64 as i32));
															v498 = bsl_r(v492, ceq_r(v496, R([vdupq_n_u32(0); 2])), v490);
															v501 = v498;
															break 'b84;
														} else {
															v501 = v490;
															break 'b84;
														}
													}
													'b101: {
														v502 = v501;
														v503 = and_r(v485, v502);
														v504 = bic_r(v485, v503);
														v505 = bic_r(v504, v471);
														v506 = any(&v505);
														if v506 {
															v508 = ia0ba6ebf2ad9327a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v505, splat64(a0 as u64), a1, v470, v435, splat64(a3 as u64), a4, v472);
															v509 = bsl_r(v505, v508, v472);
															if a2 {
																v518 = bsl_r(v505, v508, v473);
																v519 = orr_r(v471, v505);
																(v512, v513, v514) = (v519, v509, v518);
																break 'b101;
															} else {
																(v512, v513, v514) = (v471, v509, v473);
																break 'b101;
															}
														} else {
															(v512, v513, v514) = (v471, v472, v473);
															break 'b101;
														}
													}
													v515 = bic_r(v485, v512);
													v516 = any(&v515);
													if v516 {
														v522 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v515, v460);
														v523 = bsl_r(v515, v522, v470);
														(v469, v470, v471, v472, v473) = (v515, v523, v512, v513, v514);
														continue 'l49;
													} else {
														(v476, v477, v478) = (v512, v513, v514);
														break 'b68;
													}
												} else {
													(v476, v477, v478) = (v471, v472, v473);
													break 'b68;
												}
											} else {
												(v476, v477, v478) = (v471, v472, v473);
												break 'b68;
											}
										}
										v479 = bic_r(v450, v476);
										v480 = bsl_r(v479, v477, v478);
										v481 = orr_r(v476, v479);
										(v454, v455, v456) = (v481, v477, v480);
										break 'b46;
									}
								} else {
									(v454, v455, v456) = (v449, v311, v448);
									break 'b46;
								}
							} else {
								(v454, v455, v456) = (v405, v311, v404);
								break 'b46;
							}
						}
						v457 = bic_r(v406, v454);
						v458 = any(&v457);
						if v458 {
							'b69: {
								v526 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v457, a0);
								v527 = v434;
								v528 = and_r(v457, v527);
								v529 = bic_r(v457, v527);
								v530 = any(&v528);
								if v530 {
									v533 = i3639bd77c5ca0ccb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v528, a0, v422);
									v536 = v533;
									break 'b69;
								} else {
									v536 = splat(v14 as u32);
									break 'b69;
								}
							}
							v537 = bsl_r(v529, v423, v536);
							(v539, v540, v541, v542, v543) = (v457, v423, v454, v455, v456);
							'l78: loop {
								'b95: {
									v544 = any(&v539);
									if v544 {
										v553 = clt_r(v540, v537);
										v554 = and_r(v539, v553);
										v555 = any(&v554);
										if v555 {
											'b112: {
												if ((v526 != 0u64)) {
													{ let b = bits(&v554); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v526.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b112;
												} else {
													break 'b112;
												}
											}
											'b121: {
												v565 = ic2b5f995cd44d025(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v554, a0, v422, v540);
												v566 = ceq_r(v565, R([vdupq_n_u32(0); 2]));
												v567 = v566;
												v568 = bic_r(v554, v567);
												v569 = any(&v568);
												if v569 {
													v571 = i0c393d679caef12c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v568, a0, a1, v43, v422, v540);
													v573 = bsl_r(v568, ceq_r(v571, R([vdupq_n_u32(0); 2])), v566);
													v576 = v573;
													break 'b121;
												} else {
													v576 = v566;
													break 'b121;
												}
											}
											'b131: {
												v577 = v576;
												v578 = bic_r(v554, v577);
												v579 = any(&v578);
												if v579 {
													v581 = ia6d85960527a08a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v578, a0, a1, v43, v540, (1i64 as i32));
													v583 = bsl_r(v578, ceq_r(v581, R([vdupq_n_u32(0); 2])), v576);
													v586 = v583;
													break 'b131;
												} else {
													v586 = v576;
													break 'b131;
												}
											}
											'b140: {
												v587 = v586;
												v588 = and_r(v554, v587);
												v589 = bic_r(v554, v588);
												v590 = bic_r(v589, v541);
												v591 = any(&v590);
												if v591 {
													v593 = ia0ba6ebf2ad9327a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v590, splat64(a0 as u64), a1, v540, v433, splat64(a3 as u64), a4, v542);
													v594 = bsl_r(v590, v593, v542);
													if a2 {
														v603 = bsl_r(v590, v593, v543);
														v604 = orr_r(v541, v590);
														(v597, v598, v599) = (v604, v594, v603);
														break 'b140;
													} else {
														(v597, v598, v599) = (v541, v594, v543);
														break 'b140;
													}
												} else {
													(v597, v598, v599) = (v541, v542, v543);
													break 'b140;
												}
											}
											v600 = bic_r(v554, v597);
											v601 = any(&v600);
											if v601 {
												v608 = bsl_r(v600, add_r(v540, splat(1u32 as u32)), v540);
												(v539, v540, v541, v542, v543) = (v600, v608, v597, v598, v599);
												continue 'l78;
											} else {
												(v546, v547, v548) = (v597, v598, v599);
												break 'b95;
											}
										} else {
											(v546, v547, v548) = (v541, v542, v543);
											break 'b95;
										}
									} else {
										(v546, v547, v548) = (v541, v542, v543);
										break 'b95;
									}
								}
								v549 = bic_r(v457, v546);
								v550 = any(&v549);
								if v550 {
									v611 = ceq_r(v416, splat(4294967295u32 as u32));
									v614 = orr_r(v611, ceq_r(v436, R([vdupq_n_u32(0); 2])));
									v615 = and_r(v549, v614);
									v616 = bsl_r(v615, v547, v548);
									v617 = orr_r(v546, v615);
									v618 = bic_r(v549, v617);
									v619 = any(&v618);
									if v619 {
										(v624, v625) = (v618, v422);
										'l118: loop {
											'b130: {
												v626 = any(&v624);
												if v626 {
													v633 = cne_r(v625, splat(4294967295u32 as u32));
													v636 = and_r(v633, cne_r(v625, v416));
													v637 = and_r(v624, v636);
													v638 = any(&v637);
													if v638 {
														v641 = fla(cx.fp as u64 + 13056, 80);
														i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v637, a0, v625);
														v643 = fla(cx.fp as u64 + 45568, 80);
														cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v637, 80);
														v646 = ld_u32(((cx.fp as u64 + 13056).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v647 = bsl_r(v637, v646, v625);
														v648 = bic_r(v637, v617);
														(v624, v625) = (v648, v647);
														continue 'l118;
													} else {
														break 'b130;
													}
												} else {
													break 'b130;
												}
											}
											'b137: {
												v629 = ceq_r(v625, v416);
												v630 = and_r(v618, v629);
												v631 = any(&v630);
												if v631 {
													v651 = bsl_r(v630, v422, v625);
													(v660, v661, v662, v663, v664) = (v630, v651, v617, v547, v616);
													'l136: loop {
														'b149: {
															v665 = any(&v660);
															if v665 {
																v672 = cne_r(v661, v416);
																v673 = and_r(v660, v672);
																v674 = any(&v673);
																if v674 {
																	v677 = fla(cx.fp as u64 + 13056, 80);
																	v678 = fla(cx.fp as u64 + 15616, 80);
																	i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v673, a0, v661);
																	v680 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v673, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 15616), iota(0), 80), &v673, 80);
																	v683 = ie9cddeb60a0e0146(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v673, v677);
																	(v686, v687, v688, v689, v690) = (v673, splat(0u32 as u32), v662, v663, v664);
																	'l151: loop {
																		'b161: {
																			v691 = any(&v686);
																			if v691 {
																				v702 = clt_r(v687, v683);
																				v703 = and_r(v686, v702);
																				v704 = any(&v703);
																				if v704 {
																					'b167: {
																						if ((v526 != 0u64)) {
																							{ let b = bits(&v703); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v526.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																							break 'b167;
																						} else {
																							break 'b167;
																						}
																					}
																					'b173: {
																						v714 = i02710481ba8f8949(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v703, splat64(a0 as u64), v677, v687);
																						v715 = ceq_r(v714, splat(4294967295u32 as u32));
																						v717 = orr_r(v715, cge_r(v714, v423));
																						v718 = v717;
																						v719 = bic_r(v703, v718);
																						v720 = any(&v719);
																						if v720 {
																							v722 = fla(cx.fp as u64 + 13108, 80);
																							v723 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																							v724 = ic2b5f995cd44d025(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v719, a0, v723, v714);
																							v726 = bsl_r(v719, ceq_r(v724, R([vdupq_n_u32(0); 2])), v717);
																							v729 = v726;
																							break 'b173;
																						} else {
																							v729 = v717;
																							break 'b173;
																						}
																					}
																					'b179: {
																						v730 = v729;
																						v731 = bic_r(v703, v730);
																						v732 = any(&v731);
																						if v732 {
																							v734 = i0c393d679caef12c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v731, a0, a1, v43, v416, v714);
																							v736 = bsl_r(v731, ceq_r(v734, R([vdupq_n_u32(0); 2])), v729);
																							v739 = v736;
																							break 'b179;
																						} else {
																							v739 = v729;
																							break 'b179;
																						}
																					}
																					'b185: {
																						v740 = v739;
																						v741 = bic_r(v703, v740);
																						v742 = any(&v741);
																						if v742 {
																							v744 = ia6d85960527a08a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v741, a0, a1, v43, v714, (-1i64 as i32));
																							v746 = bsl_r(v741, ceq_r(v744, R([vdupq_n_u32(0); 2])), v739);
																							v749 = v746;
																							break 'b185;
																						} else {
																							v749 = v739;
																							break 'b185;
																						}
																					}
																					'b195: {
																						v750 = v749;
																						v751 = and_r(v703, v750);
																						v752 = bic_r(v703, v751);
																						v753 = bic_r(v752, v688);
																						v754 = any(&v753);
																						if v754 {
																							v756 = ia0ba6ebf2ad9327a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v753, splat64(a0 as u64), a1, v714, v435, splat64(a3 as u64), a4, v689);
																							v757 = bsl_r(v753, v756, v689);
																							if a2 {
																								v766 = bsl_r(v753, v756, v690);
																								v767 = orr_r(v688, v753);
																								(v760, v761, v762) = (v767, v757, v766);
																								break 'b195;
																							} else {
																								(v760, v761, v762) = (v688, v757, v690);
																								break 'b195;
																							}
																						} else {
																							(v760, v761, v762) = (v688, v689, v690);
																							break 'b195;
																						}
																					}
																					v763 = bic_r(v703, v760);
																					v764 = any(&v763);
																					if v764 {
																						v771 = bsl_r(v763, add_r(v687, splat(1u32 as u32)), v687);
																						(v686, v687, v688, v689, v690) = (v763, v771, v760, v761, v762);
																						continue 'l151;
																					} else {
																						(v693, v694, v695) = (v760, v761, v762);
																						break 'b161;
																					}
																				} else {
																					(v693, v694, v695) = (v688, v689, v690);
																					break 'b161;
																				}
																			} else {
																				(v693, v694, v695) = (v688, v689, v690);
																				break 'b161;
																			}
																		}
																		v696 = bic_r(v673, v693);
																		v697 = fla(cx.fp as u64 + 13108, 80);
																		v698 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																		v699 = bsl_r(v696, v698, v661);
																		(v660, v661, v662, v663, v664) = (v696, v699, v693, v694, v695);
																		continue 'l136;
																	}
																} else {
																	break 'b149;
																}
															} else {
																break 'b149;
															}
														}
														v667 = bic_r(v630, v662);
														v668 = bsl_r(v667, v663, v664);
														v669 = orr_r(v662, v667);
														(v654, v655, v656) = (v669, v663, v668);
														break 'b137;
													}
												} else {
													(v654, v655, v656) = (v617, v547, v616);
													break 'b137;
												}
											}
											v657 = bic_r(v618, v654);
											v658 = any(&v657);
											if v658 {
												(v776, v777, v778, v779, v780) = (v657, splat(0u32 as u32), v654, v655, v656);
												'l150: loop {
													'b158: {
														v781 = any(&v776);
														if v781 {
															v790 = clt_r(v777, v423);
															v791 = and_r(v776, v790);
															v792 = any(&v791);
															if v792 {
																'b166: {
																	if ((v526 != 0u64)) {
																		{ let b = bits(&v791); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v526.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																		break 'b166;
																	} else {
																		break 'b166;
																	}
																}
																'b172: {
																	v802 = ic2b5f995cd44d025(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v791, a0, v416, v777);
																	v803 = ceq_r(v802, R([vdupq_n_u32(0); 2]));
																	v804 = v803;
																	v805 = bic_r(v791, v804);
																	v806 = any(&v805);
																	if v806 {
																		v808 = ic2b5f995cd44d025(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v805, a0, v422, v777);
																		v809 = bsl_r(v805, v808, v803);
																		v812 = v809;
																		break 'b172;
																	} else {
																		v812 = v803;
																		break 'b172;
																	}
																}
																'b178: {
																	v813 = v812;
																	v814 = bic_r(v791, v813);
																	v815 = any(&v814);
																	if v815 {
																		v817 = i0c393d679caef12c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v814, a0, a1, v43, v416, v777);
																		v819 = bsl_r(v814, ceq_r(v817, R([vdupq_n_u32(0); 2])), v812);
																		v822 = v819;
																		break 'b178;
																	} else {
																		v822 = v812;
																		break 'b178;
																	}
																}
																'b184: {
																	v823 = v822;
																	v824 = bic_r(v791, v823);
																	v825 = any(&v824);
																	if v825 {
																		v827 = ia6d85960527a08a5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v824, a0, a1, v43, v777, (-1i64 as i32));
																		v829 = bsl_r(v824, ceq_r(v827, R([vdupq_n_u32(0); 2])), v822);
																		v832 = v829;
																		break 'b184;
																	} else {
																		v832 = v822;
																		break 'b184;
																	}
																}
																'b192: {
																	v833 = v832;
																	v834 = and_r(v791, v833);
																	v835 = bic_r(v791, v834);
																	v836 = bic_r(v835, v778);
																	v837 = any(&v836);
																	if v837 {
																		v839 = ia0ba6ebf2ad9327a(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v836, splat64(a0 as u64), a1, v777, v435, splat64(a3 as u64), a4, v779);
																		v840 = bsl_r(v836, v839, v779);
																		if a2 {
																			v849 = bsl_r(v836, v839, v780);
																			v850 = orr_r(v778, v836);
																			(v843, v844, v845) = (v850, v840, v849);
																			break 'b192;
																		} else {
																			(v843, v844, v845) = (v778, v840, v780);
																			break 'b192;
																		}
																	} else {
																		(v843, v844, v845) = (v778, v779, v780);
																		break 'b192;
																	}
																}
																v846 = bic_r(v791, v843);
																v847 = any(&v846);
																if v847 {
																	v854 = bsl_r(v846, add_r(v777, splat(1u32 as u32)), v777);
																	(v776, v777, v778, v779, v780) = (v846, v854, v843, v844, v845);
																	continue 'l150;
																} else {
																	(v783, v784, v785) = (v843, v844, v845);
																	break 'b158;
																}
															} else {
																(v783, v784, v785) = (v778, v779, v780);
																break 'b158;
															}
														} else {
															(v783, v784, v785) = (v778, v779, v780);
															break 'b158;
														}
													}
													v786 = bic_r(v657, v783);
													v787 = bsl_r(v786, v784, v785);
													v62 = v787;
													break 'b5;
												}
											} else {
												v62 = v656;
												break 'b5;
											}
										}
									} else {
										v62 = v616;
										break 'b5;
									}
								} else {
									v62 = v548;
									break 'b5;
								}
							}
						} else {
							v62 = v456;
							break 'b5;
						}
					} else {
						v62 = v404;
						break 'b5;
					}
				} else {
					v62 = v310;
					break 'b5;
				}
			} else {
				v62 = v87;
				break 'b5;
			}
		} else {
			v62 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v62;
}

/// `named_blocks_named_blocks_items_inner`, called.
pub(super) unsafe fn i447d5d0f69544c64(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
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

/// `runs_net_at`, called.
pub(super) unsafe fn i448849481e07b5be(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v14: R<4>;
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
			v12 = lda_u64(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i608a6bcb7616946d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `semi_flipped`, called.
pub(super) unsafe fn i4494275bb01db6be(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: bool, a4: R<2>, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: i64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: i64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v11 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a1 as u64)) as *const u32).read_unaligned();
		if a3 {
			v16 = v11;
			break 'b3;
		} else {
			v16 = v12;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v20 = v12;
			break 'b6;
		} else {
			v20 = v11;
			break 'b6;
		}
	}
	'b9: {
		v21 = idcc83c02d1cc97d4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v16, a4);
		v22 = ceq_r(v21, R([vdupq_n_u32(0); 2]));
		v23 = v22;
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = idcc83c02d1cc97d4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v24, a0, v20, a4);
			v28 = bsl_r(v24, v27, v22);
			v31 = v28;
			break 'b9;
		} else {
			v31 = v22;
			break 'b9;
		}
	}
	'b14: {
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b15: {
				v37 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v34, a0, v16, a4, a2);
				(((a5 as u64)) as *mut i64).write_unaligned((l64(v37)[last(&v34)] as i64));
				v39 = (((a5 as u64)) as *const i64).read_unaligned();
				v40 = i0da18a724286dff4(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v34, a0, v20, a2, v39);
				v42 = ceq_r(cne_r(v40, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 2]));
				v43 = v42;
				v44 = and_r(v34, v43);
				v45 = any(&v44);
				if v45 {
					v50 = (((a5 as u64)) as *const i64).read_unaligned();
					v51 = i0da18a724286dff4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v44, a0, v16, a2, v50);
					v53 = bsl_r(v44, ceq_r(v51, a4), v42);
					v56 = v53;
					break 'b15;
				} else {
					v56 = v42;
					break 'b15;
				}
			}
			v57 = bsl_r(v34, v56, splat(if false { u32::MAX } else { 0 }));
			v48 = v57;
			break 'b14;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v48;
}

/// `wv_ends_here`, called.
pub(super) unsafe fn i44c8b7749dbb4dc5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
	v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `drop_parts_clear_inner`, called.
pub(super) unsafe fn i44ccc18589eea32c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 37376);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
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
			'b13: {
				v113 = (((v70.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words2(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_parent`, called.
pub(super) unsafe fn i44edcf31705a37d3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v22: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(8u64 as u64));
			v13 = lda_u64(v12, v0);
			v14 = add64(a0, splat64(32u64 as u64));
			v15 = lda_u64(v12, v0);
			v16 = i9f4af8ec21d9c9d5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v13, v14, v15, a1);
			v18 = ceq_r(v16, splat(4294967295u32 as u32));
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, v16, splat(4294967295u32 as u32));
			v24 = v20;
			break 'b3;
		} else {
			v22 = i575031d86d7c8eba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v24 = v22;
			break 'b3;
		}
	}
	return v24;
}

/// `probe_bound`, called.
pub(super) unsafe fn i4546fa82db74eb96(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v12: R<2>;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v53: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: u64;
	let mut v85: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v94: R<4>;
	let mut v96: u64;
	let mut v104: R<4>;
	let mut v107: R<4>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: bool;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v121: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v149: bool;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v151: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v152: R<2>;
	let mut v228: u32;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v233: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v185: R<4>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v240: bool;
	let mut v248: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<4>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: u64;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v242: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v284: R<2>;
	let mut v299: bool;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v349: R<4>;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<4>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v301: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v364: bool;
	let mut v324: bool;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v366: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v376: u32;
	let mut v377: R<4>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v385: u32;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v393: bool;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: u32;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<4>;
	let mut v453: R<4>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<4>;
	let mut v459: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v402: u32;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v395: R<2>;
	let mut v467: R<4>;
	let mut v469: u64;
	let mut v473: R<4>;
	let mut v475: R<4>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v482: R<2>;
	let mut v410: R<4>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: u64;
	let mut v424: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v492: R<4>;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v495: u64;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<4>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v428: R<2>;
	let mut v432: u32;
	let mut v433: u32;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v503: R<4>;
	let mut v507: R<4>;
	let mut v520: bool;
	let mut v511: R<4>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v530: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v522: R<2>;
	let mut v441: R<2>;
	let mut v538: u32;
	let mut v539: R<4>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v547: u32;
	let mut v549: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v555: bool;
	let mut v564: u32;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v557: R<2>;
	let mut v572: R<4>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v579: u64;
	let mut v586: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: bool;
	let mut v590: R<2>;
	let mut v595: R<2>;
	let mut v611: u32;
	let mut v604: R<4>;
	let mut v597: R<4>;
	let mut v598: u32;
	let mut v605: R<4>;
	let mut v606: u32;
	let mut v607: R<4>;
	let mut v609: R<2>;
	let mut v627: R<2>;
	let mut v599: R<4>;
	let mut v600: R<4>;
	let mut v602: R<4>;
	let mut v617: u32;
	let mut v620: u32;
	v12 = k;
	v31 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v33, v34, v35) = (v12, splat(v31 as u32), splat(0u32 as u32));
	'l1: loop {
		v36 = any(&v33);
		if v36 {
			v39 = cne_r(v34, splat(4294967295u32 as u32));
			v40 = and_r(v33, v39);
			v41 = any(&v40);
			if v41 {
				'b8: {
					v44 = fla(cx.fp as u64 + 768, 80);
					v45 = fla(cx.fp as u64 + 3328, 80);
					v47 = splat(if ((a0 == a0)) { u32::MAX } else { 0 });
					v48 = bic_r(v40, v47);
					v49 = any(&v48);
					if v49 {
						i109159ceb49c965c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v40, splat64(a0 as u64), v34);
						v53 = fla(cx.fp as u64 + 17920, 80);
						cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v40, 80);
						break 'b8;
					} else {
						i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v40, a0, v34);
						v57 = fla(cx.fp as u64 + 17920, 80);
						cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v40, 80);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 768), iota(0), 80), at((cx.fp as u64 + 3328), iota(0), 80), &v40, 80);
				v61 = fla(cx.fp as u64 + 816, 80);
				v62 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
				v63 = fla(cx.fp as u64 + 812, 80);
				v64 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
				v65 = sub_r(v62, v64);
				v66 = fla(cx.fp as u64 + 820, 80);
				v67 = ld_u32(((cx.fp as u64 + 820)) as *const u8, iota(0), 80);
				v68 = bsl_r(v40, v67, v34);
				v69 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64 + 768), iota(0), 80); core::ptr::copy(f[first(&v40)] as *const u8, (v69 as u64) as *mut u8, 80); }
				v72 = ceq_r(v65, splat(0u32 as u32));
				v73 = and_r(v40, v72);
				v74 = bic_r(v40, v73);
				v75 = any(&v74);
				if v75 {
					'b15: {
						v77 = fla(cx.fp as u64 + 832, 80);
						v78 = cne_r(ld_u8(((cx.fp as u64 + 832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v79 = v78;
						v80 = and_r(v74, v79);
						v81 = any(&v80);
						if v81 {
							'b16: {
								v84 = a0.wrapping_add(304u64);
								v85 = (((v84 as u64)) as *const u32).read_unaligned();
								if ((v85 != 0u32)) {
									v94 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
									v96 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v104 = lda_u64(add64(v94, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v96.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v80);
									v107 = v104;
									break 'b16;
								} else {
									v107 = splat64(0u64 as u64);
									break 'b16;
								}
							}
							v109 = eq64(v107, splat64(0u64 as u64));
							v110 = and_r(v80, v109);
							v112 = bsl_r(v110, add_r(v35, v65), v35);
							v113 = orr_r(v73, v110);
							v114 = bic_r(v80, v113);
							v115 = any(&v114);
							if v115 {
								v117 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
								v119 = lda_u32(add64(v117, splat64(632u64 as u64)), v114);
								v121 = v107;
								v128 = mul64(shr64(add64(add64(v121, mul64(splat64(4u64 as u64), add64(cat_w(v119, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v129 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
								v130 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v114, splat64(a0 as u64), 0u32);
								v143 = lda_u32(add64(v129, add64(v107, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v130, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v119)), R([vdupq_n_u32(0); 2])))), v114);
								(v146, v147, v148) = (v114, v143, v112);
								'l23: loop {
									'b31: {
										v149 = any(&v146);
										if v149 {
											v155 = cne_r(v147, splat(0u32 as u32));
											v156 = and_r(v146, v155);
											v157 = any(&v156);
											if v157 {
												'b38: {
													v160 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
													v162 = sub_r(add_r(v160, v147), splat(1u32 as u32));
													v163 = (((v84 as u64)) as *const u32).read_unaligned();
													v164 = i6cca567203e6dce4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v156, splat64(a0 as u64), v44, v162, splat(v163 as u32));
													v165 = ceq_r(v164, splat((0i64 as i32) as u32));
													v166 = v165;
													v167 = and_r(v156, v166);
													v168 = any(&v167);
													if v168 {
														v171 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
														v174 = i68060ab3a2e285c1(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v167, splat64(a0 as u64), v44, sub_r(add_r(v171, v147), splat(1u32 as u32)));
														v176 = bsl_r(v167, ceq_r(v174, R([vdupq_n_u32(0); 2])), v165);
														v179 = v176;
														break 'b38;
													} else {
														v179 = v165;
														break 'b38;
													}
												}
												v180 = v179;
												v181 = and_r(v156, v180);
												v183 = bsl_r(v181, add_r(v148, splat(1u32 as u32)), v148);
												if v157 {
													v185 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
													v192 = lda_u32(add64(v185, add64(v128, cat_w(mul_r(splat(4u32 as u32), sub_r(v147, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v156);
													v193 = bsl_r(v156, v192, v147);
													(v146, v147, v148) = (v156, v193, v183);
													continue 'l23;
												} else {
													v151 = v183;
													break 'b31;
												}
											} else {
												v151 = v148;
												break 'b31;
											}
										} else {
											v151 = v148;
											break 'b31;
										}
									}
									v152 = orr_r(v113, v114);
									(v89, v90) = (v152, v151);
									break 'b15;
								}
							} else {
								(v89, v90) = (v113, v112);
								break 'b15;
							}
						} else {
							(v89, v90) = (v73, v35);
							break 'b15;
						}
					}
					v91 = bic_r(v74, v89);
					v92 = any(&v91);
					if v92 {
						'b24: {
							v196 = a0.wrapping_add(304u64);
							v197 = (((v196 as u64)) as *const u32).read_unaligned();
							v198 = (v197 != 0u32);
							if v198 {
								v201 = i05989d887be4b6ca(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v91, splat64(a0 as u64), v34);
								v203 = bsl_r(v91, ceq_r(v201, R([vdupq_n_u32(0); 2])), splat(if v198 { u32::MAX } else { 0 }));
								v206 = v203;
								break 'b24;
							} else {
								v206 = splat(if v198 { u32::MAX } else { 0 });
								break 'b24;
							}
						}
						v207 = v206;
						v208 = and_r(v91, v207);
						v209 = orr_r(v89, v208);
						v210 = bic_r(v91, v209);
						v211 = any(&v210);
						if v211 {
							v213 = i8fd63f3a66e9e4b4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v210, splat64(a0 as u64), v44);
							v214 = v213;
							v215 = and_r(v210, v214);
							v216 = a0.wrapping_add(332u64);
							v217 = (((base_on(&v215, (v216 as u64)) as u64)) as *const u32).read_unaligned();
							v218 = a0.wrapping_add(328u64);
							v219 = (((base_on(&v215, (v218 as u64)) as u64)) as *const u32).read_unaligned();
							v222 = bsl_r(v215, add_r(v90, splat(v217.wrapping_sub(v219) as u32)), v90);
							v223 = orr_r(v209, v215);
							v224 = bic_r(v210, v223);
							v225 = any(&v224);
							if v225 {
								v228 = (((v196 as u64)) as *const u32).read_unaligned();
								if ((v228 == 0u32)) {
									v233 = bsl_r(v224, add_r(v222, v65), v222);
									(v33, v34, v35) = (v40, v68, v233);
									continue 'l1;
								} else {
									if v225 {
										(v238, v239) = (v224, splat(0u32 as u32));
										'l43: loop {
											'b48: {
												v240 = any(&v238);
												if v240 {
													'b49: {
														v248 = (((v196 as u64)) as *const u32).read_unaligned();
														v249 = clt_r(v239, splat(v248 as u32));
														v250 = v249;
														v251 = and_r(v238, v250);
														v252 = fla(cx.fp as u64 + 824, 80);
														v253 = ld_u32(((cx.fp as u64 + 824)) as *const u8, iota(0), 80);
														v255 = and_r(v249, clt_r(v239, v253));
														v256 = v255;
														v257 = and_r(v238, v256);
														v258 = any(&v257);
														if v258 {
															v261 = fla(cx.fp as u64 + 792, 80);
															v262 = ld_u64(((cx.fp as u64 + 792)) as *const u8, iota(0), 80);
															v265 = lda_u8(add64(v262, cat_w(v239, R([vdupq_n_u32(0); 2]))), v257);
															v266 = v265;
															v268 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v275 = bsl_r(v257, ceq_r(v266, and_r((lo::<2, 4>(shrv64(splat64(v268 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v239), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v255);
															v278 = v275;
															break 'b49;
														} else {
															v278 = v255;
															break 'b49;
														}
													}
													v279 = v278;
													v280 = and_r(v238, v279);
													v281 = any(&v280);
													if v281 {
														v284 = bsl_r(v280, add_r(v239, splat(1u32 as u32)), v239);
														(v238, v239) = (v280, v284);
														continue 'l43;
													} else {
														break 'b48;
													}
												} else {
													break 'b48;
												}
											}
											'b55: {
												v242 = (((v196 as u64)) as *const u32).read_unaligned();
												v244 = ceq_r(v239, splat(v242 as u32));
												v245 = and_r(v224, v244);
												v246 = any(&v245);
												if v246 {
													v287 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
													v288 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
													(v296, v297, v298) = (v245, v287, v288);
													'l54: loop {
														'b62: {
															v299 = any(&v296);
															if v299 {
																v304 = clt_r(v297, v298);
																v305 = and_r(v296, v304);
																v306 = any(&v305);
																if v306 {
																	v310 = R(core::array::from_fn(|r| vshlq_u32(add_r(v297, v298).0[r], vdupq_n_s32(-1))));
																	v311 = i6cca567203e6dce4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v305, splat64(a0 as u64), v44, v310, v239);
																	v313 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v311.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v314 = and_r(v305, v313);
																	v315 = bic_r(v305, v313);
																	v317 = bsl_r(v314, add_r(v310, splat(1u32 as u32)), v297);
																	v318 = bsl_r(v315, v310, v298);
																	(v296, v297, v298) = (v305, v317, v318);
																	continue 'l54;
																} else {
																	break 'b62;
																}
															} else {
																break 'b62;
															}
														}
														v301 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
														(v321, v322, v323) = (v245, v297, v301);
														'l64: loop {
															'b74: {
																v324 = any(&v321);
																if v324 {
																	v332 = clt_r(v322, v323);
																	v333 = and_r(v321, v332);
																	v334 = any(&v333);
																	if v334 {
																		v338 = R(core::array::from_fn(|r| vshlq_u32(add_r(v322, v323).0[r], vdupq_n_s32(-1))));
																		v339 = i6cca567203e6dce4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v333, splat64(a0 as u64), v44, v338, v239);
																		v341 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v339.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v342 = and_r(v333, v341);
																		v343 = bic_r(v333, v341);
																		v345 = bsl_r(v342, add_r(v338, splat(1u32 as u32)), v322);
																		v346 = bsl_r(v343, v338, v323);
																		(v321, v322, v323) = (v333, v345, v346);
																		continue 'l64;
																	} else {
																		break 'b74;
																	}
																} else {
																	break 'b74;
																}
															}
															v328 = bsl_r(v245, add_r(v222, sub_r(v322, v297)), v222);
															v329 = orr_r(v223, v245);
															(v291, v292) = (v329, v328);
															break 'b55;
														}
													}
												} else {
													(v291, v292) = (v223, v222);
													break 'b55;
												}
											}
											v293 = bic_r(v224, v291);
											v294 = any(&v293);
											if v294 {
												v349 = fla(cx.fp as u64 + 9216, 80);
												cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v293, 80);
												v351 = fla(cx.fp as u64 + 9280, 80);
												v352 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
												v353 = v352;
												v354 = bic_r(v293, v353);
												v355 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
												v357 = lda_u32(add64(v355, splat64(36u64 as u64)), v354);
												v358 = bsl_r(v354, v357, splat(0u32 as u32));
												(v361, v362, v363) = (v293, splat(0u32 as u32), splat(4294967295u32 as u32));
												'l63: loop {
													'b71: {
														v364 = any(&v361);
														if v364 {
															v368 = clt_r(v362, v358);
															v371 = and_r(v368, ceq_r(v363, splat(4294967295u32 as u32)));
															v372 = and_r(v361, v371);
															v373 = any(&v372);
															if v373 {
																v376 = (words2(v362)[first(&v372)] as u32);
																v377 = ib8659f7e7c6c2fee(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v372, v44, v376);
																v379 = lda_u32(add64(v377, splat64(4u64 as u64)), v372);
																v380 = ceq_r(v379, splat(2u32 as u32));
																v381 = v380;
																v382 = and_r(v372, v381);
																v384 = lda_u32(add64(v377, splat64(0u64 as u64)), v382);
																v385 = (((base_on(&v382, (v196 as u64)) as u64)) as *const u32).read_unaligned();
																v387 = and_r(v380, cge_r(v384, splat(v385 as u32)));
																(v390, v391, v392) = (v372, splat(0u32 as u32), v387);
																'l75: loop {
																	'b84: {
																		v393 = any(&v390);
																		if v393 {
																			v402 = (((v196 as u64)) as *const u32).read_unaligned();
																			v405 = and_r(clt_r(v391, splat(v402 as u32)), v392);
																			v406 = and_r(v390, v405);
																			v407 = any(&v406);
																			if v407 {
																				v410 = add64(v377, splat64(8u64 as u64));
																				v414 = lda_u16(add64(v410, cat_w(mul_r(splat(2u32 as u32), v391), R([vdupq_n_u32(0); 2]))), v406);
																				v415 = v414;
																				v417 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v424 = bsl_r(v406, ceq_r(v415, and_r((lo::<2, 4>(shrv64(splat64(v417 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v391), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v392);
																				if v407 {
																					v428 = bsl_r(v406, add_r(v391, splat(1u32 as u32)), v391);
																					(v390, v391, v392) = (v406, v428, v424);
																					continue 'l75;
																				} else {
																					v395 = v424;
																					break 'b84;
																				}
																			} else {
																				v395 = v392;
																				break 'b84;
																			}
																		} else {
																			v395 = v392;
																			break 'b84;
																		}
																	}
																	'b95: {
																		v397 = ceq_r(v395, R([vdupq_n_u32(0); 2]));
																		v398 = and_r(v372, v397);
																		v399 = bic_r(v372, v398);
																		v400 = any(&v399);
																		if v400 {
																			ic9ee87fa6ae1371e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v399, splat64(a0 as u64), v377);
																			v432 = (((v216 as u64)) as *const u32).read_unaligned();
																			v433 = (((v218 as u64)) as *const u32).read_unaligned();
																			v435 = bsl_r(v399, splat(v432.wrapping_sub(v433) as u32), v363);
																			v438 = v435;
																			break 'b95;
																		} else {
																			v438 = v363;
																			break 'b95;
																		}
																	}
																	if v373 {
																		v441 = bsl_r(v372, add_r(v362, splat(1u32 as u32)), v362);
																		(v361, v362, v363) = (v372, v441, v438);
																		continue 'l63;
																	} else {
																		v366 = v438;
																		break 'b71;
																	}
																}
															} else {
																v366 = v363;
																break 'b71;
															}
														} else {
															v366 = v363;
															break 'b71;
														}
													}
													if v294 {
														'b87: {
															v444 = ceq_r(v366, splat(4294967295u32 as u32));
															v445 = v444;
															v446 = and_r(v293, v445);
															v447 = (((base_on(&v446, (v196 as u64)) as u64)) as *const u32).read_unaligned();
															v449 = and_r(v444, splat(if ((v447 == 1u32)) { u32::MAX } else { 0 }));
															v450 = v449;
															v451 = and_r(v293, v450);
															v452 = fla(cx.fp as u64 + 800, 80);
															v453 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
															v455 = and_r(v449, ne64(v453, splat64(0u64 as u64)));
															v456 = v455;
															v457 = and_r(v293, v456);
															v458 = fla(cx.fp as u64 + 808, 80);
															v459 = ld_u32(((cx.fp as u64 + 808)) as *const u8, iota(0), 80);
															v462 = and_r(v455, cne_r(v459, splat(2u32 as u32)));
															v463 = and_r(v293, v462);
															v464 = any(&v463);
															if v464 {
																v467 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
																v469 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v473 = ie48652b40c73f82e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v463, v467, splat(((((v469.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v475 = v473;
																v477 = ne64(v475, splat64(0u64 as u64));
																v478 = and_r(v463, v477);
																v479 = any(&v478);
																if v479 {
																	'b96: {
																		v492 = fla(cx.fp as u64 + 7168, 8);
																		v493 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v478, splat64(a0 as u64), 0u32);
																		v494 = fla(cx.fp as u64 + 7424, 8);
																		v495 = (l64(v475)[first(&v478)] as u64);
																		v497 = eq64(v475, splat64(v495 as u64));
																		v498 = bic_r(v478, v497);
																		v499 = any(&v498);
																		if v499 {
																			i24caeff77b0647e3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v478, v475, v493);
																			v503 = fla(cx.fp as u64 + 10752, 8);
																			cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v478, 8);
																			break 'b96;
																		} else {
																			i0468cfcad524d949(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v478, v495, v493);
																			v507 = fla(cx.fp as u64 + 10752, 8);
																			cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v478, 8);
																			break 'b96;
																		}
																	}
																	cpy(at((cx.fp as u64 + 7168), iota(0), 8), at((cx.fp as u64 + 7424), iota(0), 8), &v478, 8);
																	v511 = fla(cx.fp as u64 + 7172, 8);
																	v512 = ld_u32(((cx.fp as u64 + 7172)) as *const u8, iota(0), 8);
																	v513 = ld_u32(((cx.fp as u64 + 7168)) as *const u8, iota(0), 8);
																	v515 = bsl_r(v478, sub_r(v512, v513), v366);
																	v482 = v515;
																	break 'b87;
																} else {
																	v482 = v366;
																	break 'b87;
																}
															} else {
																v482 = v366;
																break 'b87;
															}
														}
														cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v293, 80);
														v484 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v485 = v484;
														v486 = bic_r(v293, v485);
														v487 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
														v489 = lda_u32(add64(v487, splat64(36u64 as u64)), v486);
														v490 = bsl_r(v486, v489, splat(0u32 as u32));
														(v517, v518, v519) = (v293, splat(0u32 as u32), v482);
														'l94: loop {
															'b103: {
																v520 = any(&v517);
																if v520 {
																	v530 = clt_r(v518, v490);
																	v533 = and_r(v530, ceq_r(v519, splat(4294967295u32 as u32)));
																	v534 = and_r(v517, v533);
																	v535 = any(&v534);
																	if v535 {
																		v538 = (words2(v518)[first(&v534)] as u32);
																		v539 = ib8659f7e7c6c2fee(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v534, v44, v538);
																		v541 = lda_u32(add64(v539, splat64(4u64 as u64)), v534);
																		v542 = ceq_r(v541, splat(0u32 as u32));
																		v543 = v542;
																		v544 = and_r(v534, v543);
																		v546 = lda_u32(add64(v539, splat64(0u64 as u64)), v544);
																		v547 = (((base_on(&v544, (v196 as u64)) as u64)) as *const u32).read_unaligned();
																		v549 = and_r(v542, ceq_r(v546, splat(v547 as u32)));
																		(v552, v553, v554) = (v534, splat(0u32 as u32), v549);
																		'l104: loop {
																			'b109: {
																				v555 = any(&v552);
																				if v555 {
																					v564 = (((v196 as u64)) as *const u32).read_unaligned();
																					v567 = and_r(clt_r(v553, splat(v564 as u32)), v554);
																					v568 = and_r(v552, v567);
																					v569 = any(&v568);
																					if v569 {
																						v572 = add64(v539, splat64(8u64 as u64));
																						v576 = lda_u16(add64(v572, cat_w(mul_r(splat(2u32 as u32), v553), R([vdupq_n_u32(0); 2]))), v568);
																						v577 = v576;
																						v579 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v586 = bsl_r(v568, ceq_r(v577, and_r((lo::<2, 4>(shrv64(splat64(v579 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v553), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v554);
																						if v569 {
																							v590 = bsl_r(v568, add_r(v553, splat(1u32 as u32)), v553);
																							(v552, v553, v554) = (v568, v590, v586);
																							continue 'l104;
																						} else {
																							v557 = v586;
																							break 'b109;
																						}
																					} else {
																						v557 = v554;
																						break 'b109;
																					}
																				} else {
																					v557 = v554;
																					break 'b109;
																				}
																			}
																			'b116: {
																				v559 = ceq_r(v557, R([vdupq_n_u32(0); 2]));
																				v560 = and_r(v534, v559);
																				v561 = bic_r(v534, v560);
																				v562 = any(&v561);
																				if v562 {
																					'b119: {
																						if v562 {
																							v611 = (((v196 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v611)) {
																								(v597, v598) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l122: loop {
																									v599 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																									v600 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v561, splat64(a0 as u64), v598);
																									v602 = ie813978ce3be84b1(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v561, v599, 0u32, v597, v600);
																									if v562 {
																										v617 = v598.wrapping_add(1u32);
																										if v562 {
																											v620 = (((v196 as u64)) as *const u32).read_unaligned();
																											if ((v617 < v620)) {
																												(v597, v598) = (v602, v617);
																												continue 'l122;
																											} else {
																												v604 = v602;
																												break 'b119;
																											}
																										} else {
																											v604 = v602;
																											break 'b119;
																										}
																									} else {
																										v604 = v602;
																										break 'b119;
																									}
																								}
																							} else {
																								v604 = splat64(2611923443488327891u64 as u64);
																								break 'b119;
																							}
																						} else {
																							v604 = splat64(2611923443488327891u64 as u64);
																							break 'b119;
																						}
																					}
																					v605 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																					v606 = (words2(v518)[first(&v561)] as u32);
																					v607 = i60f67929296d798f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v561, v605, 0u32, v606, v604);
																					v609 = bsl_r(v561, (lo::<2, 4>(v607)), v519);
																					v595 = v609;
																					break 'b116;
																				} else {
																					v595 = v519;
																					break 'b116;
																				}
																			}
																			if v535 {
																				v627 = bsl_r(v534, add_r(v518, splat(1u32 as u32)), v518);
																				(v517, v518, v519) = (v534, v627, v595);
																				continue 'l94;
																			} else {
																				v522 = v595;
																				break 'b103;
																			}
																		}
																	} else {
																		v522 = v519;
																		break 'b103;
																	}
																} else {
																	v522 = v519;
																	break 'b103;
																}
															}
															v524 = ceq_r(v522, splat(4294967295u32 as u32));
															v525 = bic_r(v293, v524);
															v528 = bsl_r(v293, add_r(v292, bsl_r(v525, v522, v65)), v292);
															(v33, v34, v35) = (v40, v68, v528);
															continue 'l1;
														}
													} else {
														(v33, v34, v35) = (v40, v68, v292);
														continue 'l1;
													}
												}
											} else {
												(v33, v34, v35) = (v40, v68, v292);
												continue 'l1;
											}
										}
									} else {
										(v33, v34, v35) = (v40, v68, v222);
										continue 'l1;
									}
								}
							} else {
								(v33, v34, v35) = (v40, v68, v222);
								continue 'l1;
							}
						} else {
							(v33, v34, v35) = (v40, v68, v90);
							continue 'l1;
						}
					} else {
						(v33, v34, v35) = (v40, v68, v90);
						continue 'l1;
					}
				} else {
					(v33, v34, v35) = (v40, v68, v35);
					continue 'l1;
				}
			} else {
				return v35;
			}
		} else {
			return v35;
		}
	}
}

