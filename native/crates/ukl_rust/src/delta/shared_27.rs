//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `change_rows_clear_items_inner`, called.
pub(super) unsafe extern "C" fn i5c33e5b5c97ab150(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
								v143 = i1361261afdf69633(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `pl_kf`, called.
pub(super) unsafe extern "C" fn i5c5d17f57dfcdcd7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v0: R<2>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	v0 = k;
	v24 = fla((fp as u64).wrapping_add(8192), 216);
	cpy(at((fp as u64).wrapping_add(8192), iota(0), 216), l64(a0), &v0, 176);
	v26 = lda_u64(a1, v0);
	v28 = eq64(v26, splat64(18446744073709551615u64 as u64));
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, (lo::<2, 4>(v26)), splat(4294967295u32 as u32));
	v33 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v35 = eq64(v33, splat64(18446744073709551615u64 as u64));
	v36 = bic_r(v0, v35);
	v38 = bsl_r(v36, (lo::<2, 4>(v33)), splat(4294967295u32 as u32));
	v40 = lda_u64(add64(a1, splat64(16u64 as u64)), v0);
	v42 = eq64(v40, splat64(18446744073709551615u64 as u64));
	v43 = bic_r(v0, v42);
	v45 = bsl_r(v43, (lo::<2, 4>(v40)), splat(4294967295u32 as u32));
	v47 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
	v49 = eq64(v47, splat64(18446744073709551615u64 as u64));
	v50 = bic_r(v0, v49);
	v52 = bsl_r(v50, (lo::<2, 4>(v47)), splat(4294967295u32 as u32));
	v54 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
	v56 = eq64(v54, splat64(18446744073709551615u64 as u64));
	v57 = bic_r(v0, v56);
	v59 = bsl_r(v57, (lo::<2, 4>(v54)), splat(4294967295u32 as u32));
	v61 = lda_u64(add64(a1, splat64(40u64 as u64)), v0);
	v63 = eq64(v61, splat64(18446744073709551615u64 as u64));
	v64 = bic_r(v0, v63);
	v66 = bsl_r(v64, (lo::<2, 4>(v61)), splat(4294967295u32 as u32));
	v68 = lda_u64(add64(a1, splat64(48u64 as u64)), v0);
	v70 = eq64(v68, splat64(18446744073709551615u64 as u64));
	v71 = bic_r(v0, v70);
	v73 = bsl_r(v71, (lo::<2, 4>(v68)), splat(4294967295u32 as u32));
	v75 = lda_u64(add64(a1, splat64(56u64 as u64)), v0);
	v77 = eq64(v75, splat64(18446744073709551615u64 as u64));
	v78 = bic_r(v0, v77);
	v80 = bsl_r(v78, (lo::<2, 4>(v75)), splat(4294967295u32 as u32));
	v82 = lda_u64(add64(a1, splat64(64u64 as u64)), v0);
	v84 = eq64(v82, splat64(18446744073709551615u64 as u64));
	v85 = bic_r(v0, v84);
	v87 = bsl_r(v85, (lo::<2, 4>(v82)), splat(4294967295u32 as u32));
	v88 = fla((fp as u64).wrapping_add(15360), 216);
	v89 = add64(splat64(a2 as u64), v88);
	v90 = add64(v89, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 216), at((fp as u64).wrapping_add(8192).wrapping_add(0u64), iota(0), 216), &v0, 176);
	stj_u32(v0, v31, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v38, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(180u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v45, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v52, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(188u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v59, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v66, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(196u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v73, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v80, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v87, |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	return ;
}

/// `ic_lower_bound`, called.
pub(super) unsafe extern "C" fn i5ccaaa5c58b8baba(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v1);
			(v20, v21, v22) = (v1, splat(0u32 as u32), v14);
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v26 = clt_r(v21, v22);
					v27 = and_r(v20, v26);
					v28 = any(&v27);
					if v28 {
						v32 = R(core::array::from_fn(|r| vshlq_u32(add_r(v21, v22).0[r], vdupq_n_s32(-1))));
						v33 = iab69d4b15b0481b4(cx, fp.wrapping_add(2048), v27[0], v27[1], a0[0], a0[1], a0[2], a0[3], v32[0], v32[1]);
						v35 = lt64s(v33, a1);
						v36 = and_r(v27, v35);
						v37 = bic_r(v27, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v21);
						v40 = bsl_r(v37, v32, v22);
						(v20, v21, v22) = (v27, v39, v40);
						continue 'l3;
					} else {
						v18 = v21;
						break 'b4;
					}
				} else {
					v18 = v21;
					break 'b4;
				}
			}
		} else {
			v16 = i3eb5577a4b4422d4(cx, fp.wrapping_add(0), v1[0], v1[1], v7, a1[0], a1[1], a1[2], a1[3]);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `clif_f17_end`, called.
pub(super) unsafe extern "C" fn i5ce2e81bf90fe3cf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v9: u32;
	let mut v14: u32;
	let mut v19: u32;
	let mut v24: u32;
	'b3: {
		v0 = k;
		v8 = i86de7c62a1e19df2(cx, fp.wrapping_add(2048), v0[0], v0[1], a0, a1, a2, a3);
		v9 = i134f4cd6aabe3c8f(cx, fp.wrapping_add(2048), v0[0], v0[1], a0, a1, a2, a3);
		if ((v9 < v8)) {
			v14 = v8;
			break 'b3;
		} else {
			v14 = v9;
			break 'b3;
		}
	}
	'b6: {
		v19 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 < v19)) {
			v24 = v14;
			break 'b6;
		} else {
			v24 = v19;
			break 'b6;
		}
	}
	return v24;
}

/// `wv_xval`, called.
pub(super) unsafe extern "C" fn i5ceb92bf386f9518(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: i64;
	let mut v37: i64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v35: i64;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = (((v11.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 2u32)) {
			v20 = (((v11.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = i93943c3d446155c7(cx, fp.wrapping_add(10240), v1[0], v1[1], a0, a1, v20);
			v37 = v21;
			break 'b3;
		} else {
			v26 = (((v11.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = (v26 as u64);
			v31 = (((v11.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (((v27 | (((v31 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `cand_id`, called.
pub(super) unsafe extern "C" fn i5cf0b6c93b937904(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: u64;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v12 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a1, splat64(12u64 as u64));
			v19 = lda_u32(v18, v15);
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v15);
			v24 = clt_r(a2, sub_r(v19, v21));
			v25 = and_r(v15, v24);
			v26 = lda_u32(v20, v25);
			v28 = bsl_r(v25, add_r(v26, a2), a2);
			v29 = orr_r(v14, v25);
			v30 = bic_r(v15, v29);
			v31 = any(&v30);
			if v31 {
				v36 = lda_u32(v18, v30);
				v37 = lda_u32(v20, v30);
				v39 = sub_r(a2, sub_r(v36, v37));
				v41 = lda_u32(add64(a1, splat64(4u64 as u64)), v30);
				(v44, v45, v46, v47, v48, v49) = (v30, v41, splat(v5 as u32), v39, v28, v29);
				'l6: loop {
					'b11: {
						v50 = any(&v44);
						if v50 {
							v55 = lda_u32(a1, v44);
							v56 = cne_r(v45, v55);
							v59 = and_r(v56, cne_r(v45, splat(4294967295u32 as u32)));
							v60 = and_r(v44, v59);
							v61 = any(&v60);
							if v61 {
								'b14: {
									v64 = fla((fp as u64).wrapping_add(6912), 80);
									v65 = (l64(a0)[first(&v60) & 7] as u64);
									v67 = eq64(a0, splat64(v65 as u64));
									v68 = bic_r(v60, v67);
									v69 = any(&v68);
									if v69 {
										v72 = (fp as u64).wrapping_add(6912);
										v73 = (fp as u64).wrapping_add(22016);
										i94a2db6dfe82339a(cx, fp.wrapping_add(13312), v60[0], v60[1], a0[0], a0[1], a0[2], a0[3], v45[0], v45[1], v72.wrapping_sub(v73));
										break 'b14;
									} else {
										v77 = (fp as u64).wrapping_add(6912);
										v78 = (fp as u64).wrapping_add(22016);
										i66cd761a4e455055(cx, fp.wrapping_add(13312), v60[0], v60[1], v65, v45[0], v45[1], v77.wrapping_sub(v78));
										break 'b14;
									}
								}
								'b17: {
									v83 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v84 = bsl_r(v60, v83, v46);
									v85 = ibdef143e38c1715e(cx, fp.wrapping_add(13312), v60[0], v60[1], v64[0], v64[1], v64[2], v64[3]);
									v87 = clt_r(v47, v85);
									v88 = and_r(v60, v87);
									v89 = any(&v88);
									if v89 {
										v91 = i7cc04dcafa37c311(cx, fp.wrapping_add(13312), v88[0], v88[1], a0[0], a0[1], a0[2], a0[3], v64[0], v64[1], v64[2], v64[3], v47[0], v47[1]);
										v92 = lda_u32(v20, v88);
										v94 = clt_r(v91, v92);
										v95 = bic_r(v88, v94);
										v97 = bsl_r(v88, bsl_r(v95, splat(4294967295u32 as u32), v91), v48);
										v98 = orr_r(v49, v88);
										(v101, v102) = (v98, v97);
										break 'b17;
									} else {
										(v101, v102) = (v49, v48);
										break 'b17;
									}
								}
								v103 = bic_r(v60, v101);
								v105 = bsl_r(v103, sub_r(v47, v85), v47);
								v106 = bsl_r(v103, v84, v45);
								(v44, v45, v46, v47, v48, v49) = (v103, v106, v84, v105, v102, v101);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v52 = bic_r(v30, v49);
					v53 = bsl_r(v52, splat(4294967295u32 as u32), v48);
					v34 = v53;
					break 'b5;
				}
			} else {
				v34 = v28;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `consolidate_passes_again_inner`, called.
pub(super) unsafe extern "C" fn i5d06828d58ba88ed(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v93: R<2>;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v110: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: bool;
	let mut v127: u32;
	let mut v146: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u32;
	let mut v143: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v5[0], v5[1], v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7680), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v44)) {
					v65 = 0u32;
					'l8: loop {
						'b13: {
							v71 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v72 = a4.wrapping_add(v71);
							v73 = a5.wrapping_add(v71);
							v77 = v72.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v78 = (((v77 as u64)) as *const u32).read_unaligned();
							v79 = (v78 == 0u32);
							if v79 {
								v93 = splat(if v79 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v90 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 0u32);
									if v91 {
										v104 = splat(if v91 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v102 = bsl_r(v60, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
										v104 = v102;
										break 'b18;
									}
								}
								v105 = bsl_r(v60, v104, splat(if v79 { u32::MAX } else { 0 }));
								v93 = v105;
								break 'b13;
							}
						}
						'b19: {
							v94 = v93;
							v95 = and_r(v60, v94);
							v96 = any(&v95);
							if v96 {
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v95[0], v95[1], v72, 0u32);
								v110 = v95;
								break 'b19;
							} else {
								v110 = v35;
								break 'b19;
							}
						}
						'b24: {
							v111 = bic_r(v60, v110);
							v112 = bic_r(v111, v59);
							v113 = any(&v112);
							if v113 {
								'b25: {
									v118 = a1.wrapping_add((((v65.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v121 = a2.wrapping_add(((v65.wrapping_mul(v49) as u64)));
									v122 = ie1f18b79b466ef1e(cx, fp.wrapping_add(20480), v112[0], v112[1], v50, v118, v121, v72, v73);
									if v122 {
										v127 = 1u32;
										break 'b25;
									} else {
										v127 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v77 as u64)) as *mut u32).write_unaligned(v127);
									if v122 {
										v133 = v72.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v134 = (((v133 as u64)) as *const u32).read_unaligned();
										(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v122 {
										v140 = i1f8f73223fe13edb(cx, fp.wrapping_add(20480), v112[0], v112[1], v50, v118, v121, v72, v73);
										v143 = v140;
										break 'b37;
									} else {
										v143 = 0u32;
										break 'b37;
									}
								}
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v112[0], v112[1], v72, v143);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v61 {
							v146 = v65.wrapping_add(1u32);
							if v61 {
								if ((v146 < v44)) {
									v65 = v146;
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v61 {
			i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `merge_header_items`'s chunk of every lane.
pub(super) unsafe fn i5d0e6a9c9615e455(cx: Cx) {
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
	i4770f77e4d7d64a8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `rl_col`, called.
pub(super) unsafe extern "C" fn i5d2fa4280fb0cc1e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
			v25 = cne_r(v23, splat(1u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v29 = ceq_r(a2, splat(0u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a2, splat(1u32 as u32));
			v33 = bic_r(v30, v32);
			v36 = bsl_r(v27, bsl_r(v30, bsl_r(v33, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
			v40 = v36;
			break 'b3;
		} else {
			v38 = i006b6e91f672e4f0(cx, fp.wrapping_add(0), v0[0], v0[1], v11, a1[0], a1[1], a2[0], a2[1]);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `delta_batch_out`'s chunk of every lane.
pub(super) unsafe fn i5dab3d95e4cb7fc4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ife23eb89faa2d4cf(cx, fp.wrapping_add(1536), v1[0], v1[1], v40[0], v40[1]);
	return;
}

/// `room_add`, called.
pub(super) unsafe extern "C" fn i5dcb9fc5ec335453(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: R<4>;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: u64;
	let mut v70: u64;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: u32;
	v0 = k;
	v65 = fla((fp as u64).wrapping_add(0), 4);
	v66 = (fp as u64).wrapping_add(0);
	v67 = a2.wrapping_sub(v66);
	v68 = add64(v65, splat64(v67 as u64));
	v12 = (fp as u64).wrapping_add(2560);
	core::ptr::write_bytes((v12 as u64) as *mut u8, 0, 16);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v15 = (fp as u64).wrapping_add(2564);
	(((v15 as u64)) as *mut u32).write_unaligned(0u32);
	v17 = (fp as u64).wrapping_add(2568);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (fp as u64).wrapping_add(2572);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = ifcc284df5d35c633(cx, fp.wrapping_add(3584), v0[0], v0[1], a0, a1[0], a1[1], 0u32, v12);
	v23 = ceq_r(v21, splat(4294967295u32 as u32));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add_r(v21, splat(24u32 as u32));
		v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v28), 1);
		(v34, v35) = (v25, 0u32);
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v38 = clt_r(splat(v35 as u32), v31);
				v41 = and_r(v38, splat(if ((v35 < 9u32)) { u32::MAX } else { 0 }));
				v42 = and_r(v34, v41);
				v43 = any(&v42);
				if v43 {
					v47 = ((v35 as u64)).wrapping_mul(4u64);
					v70 = v47.wrapping_shl(5u64 as u32);
					v48 = add64(v68, splat64(v70 as u64));
					v49 = add_r(v21, splat(32u32 as u32));
					v50 = 4u32.wrapping_mul(v35);
					v51 = add_r(v49, splat(v50 as u32));
					v54 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v51), 1);
					v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
					{ let v = add_r(v55, v54); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v58 = bic_r(v42, v24);
					v59 = any(&v58);
					if v59 {
						v62 = v35.wrapping_add(1u32);
						(v34, v35) = (v58, v62);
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

/// `fx_wants`, called.
pub(super) unsafe extern "C" fn i5dcbc90011bfcb4e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 2]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `claim`, called.
pub(super) unsafe extern "C" fn i5e02f9c66f8b2199(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v10);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = id7eb99bc5f9c8526(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v18, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let a = [(v14 as u64); 8]; let xs = words2(splat(v17 as u32)); let ys = words2(splat(v24.wrapping_add(a2) as u32)); let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v35 = (words2(v34)[first(&v1) & 7] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v18, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v18, v35, v19);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v38, v40);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

/// `bloom_word_at`, called.
pub(super) unsafe extern "C" fn i5e30de4db991793a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v10 = { let c0: R<2> = bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])); i63afc867738b5961(cx, fp.wrapping_add(2048), v2[0], v2[1], a1, c0[0], c0[1]) };
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<2, 4>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<2, 4>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
}

/// `consolidate_encplan_items_inner`, called.
pub(super) unsafe extern "C" fn i5f2118efcf5c9edf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
								v143 = i5b28ac952cb1fbe2(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `wv_put`, called.
pub(super) unsafe extern "C" fn i5f6287f5ee350f73(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v34, 1, v2, mul_r(v44, a4));
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v80, 1, v51, a6);
		return ;
	} else {
		return ;
	}
}

/// `sk_register`, called.
pub(super) unsafe extern "C" fn i5f81e13174595c68(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u8 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: u8;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: u8;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v31, v32);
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
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `k0_pass_keep_items`'s chunk of every lane.
pub(super) unsafe fn i5fa56acb590679ae(cx: Cx) {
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
	i7150aba8caad7d55(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_proposed`, called.
pub(super) unsafe extern "C" fn i5fb0c6f98620fefe(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1]);
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: u64;
	let mut v88: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v157: R<4>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v151: u64;
	let mut v155: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v165: u64;
	let mut v166: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v182: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v184: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v185: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: u64;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: u64;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: u64;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: u64;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: u64;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v266: u64;
	let mut v267: u64;
	let mut v271: u64;
	let mut v272: u64;
	let mut v281: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	'b5: {
		v2 = k;
		v22 = 0u32;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a4)[first(&v2) & 7] as u64);
		v30 = eq64(a4, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v2);
				v37 = add64(a0, splat64(176u64 as u64));
				v38 = lda_u64(v37, v2);
				v42 = lda_u32_o(add64(v38, cat_w(add_r(a3, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v43 = id283bf94ed8b0df3(cx, fp.wrapping_add(63488), v2[0], v2[1], v36[0], v36[1], v36[2], v36[3], v42[0], v42[1]);
				v44 = lda_u64(v37, v2);
				v48 = lda_u32_o(add64(v44, cat_w(add_r(a3, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v50 = and_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v51 = lda_u64(v37, v2);
				v52 = lda_u64(v35, v2);
				v53 = add64(a0, splat64(192u64 as u64));
				v54 = lda_u64(v53, v2);
				v55 = add64(a0, splat64(200u64 as u64));
				v56 = lda_u64(v37, v2);
				v58 = cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]));
				v60 = lda_u32_o(add64(v56, v58), v2);
				v61 = (l64(v51)[first(&v2) & 7] as u64);
				v63 = eq64(v51, splat64(v61 as u64));
				v64 = bic_r(v2, v63);
				v65 = orr_r(v27, v64);
				v66 = (l64(v52)[first(&v2) & 7] as u64);
				v68 = eq64(v52, splat64(v66 as u64));
				v69 = bic_r(v2, v68);
				v70 = orr_r(v65, v69);
				v71 = (l64(v54)[first(&v2) & 7] as u64);
				v73 = eq64(v54, splat64(v71 as u64));
				v74 = bic_r(v2, v73);
				v75 = orr_r(v70, v74);
				v76 = (l64(v55)[first(&v2) & 7] as u64);
				v78 = eq64(v55, splat64(v76 as u64));
				v79 = bic_r(v2, v78);
				v80 = orr_r(v75, v79);
				v81 = any(&v80);
				if v81 {
					v87 = (fp as u64).wrapping_add(11008);
					v88 = (fp as u64).wrapping_add(82432);
					{ let c0: R<2> = splat(4294967295u32 as u32); let c1: R<2> = splat(0u32 as u32); let c2: R<2> = splat(0u32 as u32); let c3: R<2> = splat(0u32 as u32); let c4: R<2> = splat(4294967295u32 as u32); id4a77e0eef2e5490(cx, fp.wrapping_add(63488), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], v51[0], v51[1], v51[2], v51[3], v52[0], v52[1], v52[2], v52[3], v54[0], v54[1], v54[2], v54[3], v55[0], v55[1], v55[2], v55[3], v60[0], v60[1], c0[0], c0[1], c1[0], c1[1], c2[0], c2[1], c3[0], c3[1], c4[0], c4[1], v87.wrapping_sub(v88)) };
					break 'b6;
				} else {
					v92 = (fp as u64).wrapping_add(11008);
					v93 = (fp as u64).wrapping_add(82432);
					i4e4f93f1cc6cfe81(cx, fp.wrapping_add(63488), v2[0], v2[1], v24, v61, v66, v71, v76, v60[0], v60[1], 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v92.wrapping_sub(v93));
					break 'b6;
				}
			}
			v97 = fla((fp as u64).wrapping_add(11008), 280);
			v98 = lda_u64(v53, v2);
			v99 = lda_u64(v53, v2);
			v101 = lda_u32_o(add64(v99, splat64(324u64 as u64)), v2);
			v108 = lda_u32_o(add64(v98, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v101, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v110 = i879f1464a1caa720(cx, fp.wrapping_add(63488), v2[0], v2[1], v97[0], v97[1], v97[2], v97[3], a1[0], a1[1], v43[0], v43[1], v50[0], v50[1], v108[0], v108[1]);
			v112 = ceq_r(v110, splat(4294967295u32 as u32));
			v113 = and_r(v2, v112);
			v114 = bic_r(v2, v113);
			v115 = any(&v114);
			if v115 {
				v117 = ceq_r(v50, splat(4u32 as u32));
				v118 = lda_u64(v35, v114);
				v125 = lda_u32_o(add64(v118, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v114);
				v126 = ceq_r(v125, splat(4294967295u32 as u32));
				v128 = and_r(v117, v126);
				v129 = and_r(v114, v128);
				v130 = orr_r(v113, v129);
				v131 = bic_r(v114, v130);
				v132 = any(&v131);
				if v132 {
					'b15: {
						v135 = v117;
						v136 = and_r(v131, v135);
						v137 = bic_r(v131, v135);
						v138 = any(&v136);
						if v138 {
							v141 = v126;
							v142 = bic_r(v136, v141);
							v143 = any(&v142);
							if v143 {
								'b19: {
									v157 = fla((fp as u64).wrapping_add(69376), 80);
									v158 = (l64(a0)[first(&v142) & 7] as u64);
									v160 = eq64(a0, splat64(v158 as u64));
									v161 = bic_r(v142, v160);
									v162 = any(&v161);
									if v162 {
										v165 = (fp as u64).wrapping_add(69376);
										v166 = (fp as u64).wrapping_add(81408);
										i94a2db6dfe82339a(cx, fp.wrapping_add(72704), v142[0], v142[1], a0[0], a0[1], a0[2], a0[3], v125[0], v125[1], v165.wrapping_sub(v166));
										break 'b19;
									} else {
										v170 = (fp as u64).wrapping_add(69376);
										v171 = (fp as u64).wrapping_add(81408);
										i66cd761a4e455055(cx, fp.wrapping_add(72704), v142[0], v142[1], v158, v125[0], v125[1], v170.wrapping_sub(v171));
										break 'b19;
									}
								}
								v176 = ld_u32(((fp as u64).wrapping_add(69376).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v177 = bsl_r(v142, v176, splat(0u32 as u32));
								v146 = v177;
								break 'b15;
							} else {
								v146 = splat(0u32 as u32);
								break 'b15;
							}
						} else {
							v146 = splat(v22 as u32);
							break 'b15;
						}
					}
					v147 = bsl_r(v137, splat(0u32 as u32), v146);
					v148 = fla((fp as u64).wrapping_add(29952), 368);
					v149 = fla((fp as u64).wrapping_add(41728), 368);
					v150 = (fp as u64).wrapping_add(41728);
					v151 = (fp as u64).wrapping_add(98304);
					i9738a3f7d0fca1ab(cx, fp.wrapping_add(63488), v131[0], v131[1], v97[0], v97[1], v97[2], v97[3], a1[0], a1[1], a3[0], a3[1], v43[0], v43[1], v110[0], v110[1], v150.wrapping_sub(v151));
					cpyb((fp as u64).wrapping_add(29952), (fp as u64).wrapping_add(41728), &v131, 368);
					v155 = i691e8341fed40b62(cx, fp.wrapping_add(63488), v131[0], v131[1], v148[0], v148[1], v148[2], v148[3]);
					(v179, v180, v181) = (v131, v155, splat(0u32 as u32));
					'l18: loop {
						'b24: {
							v182 = any(&v179);
							if v182 {
								v188 = cne_r(v180, splat(4294967295u32 as u32));
								v189 = and_r(v179, v188);
								v190 = any(&v189);
								if v190 {
									'b29: {
										v193 = and_r(v189, v135);
										v194 = any(&v193);
										if v194 {
											'b30: {
												v197 = cge_r(v180, v147);
												v198 = v197;
												v199 = bic_r(v193, v198);
												v200 = any(&v199);
												if v200 {
													v210 = i224aeec1c8a1da69(cx, fp.wrapping_add(63488), v199[0], v199[1], a0[0], a0[1], a0[2], a0[3], v125[0], v125[1], v180[0], v180[1]);
													v212 = bsl_r(v199, ceq_r(v210, R([vdupq_n_u32(0); 2])), v197);
													v215 = v212;
													break 'b30;
												} else {
													v215 = v197;
													break 'b30;
												}
											}
											v216 = bsl_r(v193, v215, v117);
											v203 = v216;
											break 'b29;
										} else {
											v203 = v117;
											break 'b29;
										}
									}
									'b35: {
										v204 = v203;
										v205 = and_r(v189, v204);
										v206 = bic_r(v189, v205);
										v207 = bic_r(v206, v130);
										v208 = any(&v207);
										if v208 {
											v218 = id2199850a532331d(cx, fp.wrapping_add(63488), v207[0], v207[1], v97[0], v97[1], v97[2], v97[3], a1[0], a1[1], a3[0], a3[1], v43[0], v43[1], v110[0], v110[1], v180[0], v180[1]);
											v220 = ceq_r(v218, R([vdupq_n_u32(0); 2]));
											v221 = and_r(v207, v220);
											v222 = orr_r(v205, v221);
											v223 = bic_r(v207, v222);
											v224 = bic_r(v223, v130);
											v225 = any(&v224);
											if v225 {
												'b40: {
													v232 = lda_u64(v37, v224);
													v233 = lda_u64(v35, v224);
													v234 = lda_u64(v53, v224);
													v235 = lda_u64(v37, v224);
													v237 = lda_u32(add64(v235, v58), v224);
													v238 = fla((fp as u64).wrapping_add(53760), 280);
													v239 = (l64(a0)[first(&v224) & 7] as u64);
													v241 = eq64(a0, splat64(v239 as u64));
													v242 = bic_r(v224, v241);
													v243 = (l64(v232)[first(&v224) & 7] as u64);
													v245 = eq64(v232, splat64(v243 as u64));
													v246 = bic_r(v224, v245);
													v247 = orr_r(v242, v246);
													v248 = (l64(v233)[first(&v224) & 7] as u64);
													v250 = eq64(v233, splat64(v248 as u64));
													v251 = bic_r(v224, v250);
													v252 = orr_r(v247, v251);
													v253 = (l64(v234)[first(&v224) & 7] as u64);
													v255 = eq64(v234, splat64(v253 as u64));
													v256 = bic_r(v224, v255);
													v257 = orr_r(v252, v256);
													v258 = (l64(v55)[first(&v224) & 7] as u64);
													v260 = eq64(v55, splat64(v258 as u64));
													v261 = bic_r(v224, v260);
													v262 = orr_r(v257, v261);
													v263 = any(&v262);
													if v263 {
														v266 = (fp as u64).wrapping_add(53760);
														v267 = (fp as u64).wrapping_add(82432);
														{ let c0: R<2> = splat(4294967295u32 as u32); id4a77e0eef2e5490(cx, fp.wrapping_add(63488), v224[0], v224[1], a0[0], a0[1], a0[2], a0[3], v232[0], v232[1], v232[2], v232[3], v233[0], v233[1], v233[2], v233[3], v234[0], v234[1], v234[2], v234[3], v55[0], v55[1], v55[2], v55[3], c0[0], c0[1], a3[0], a3[1], v43[0], v43[1], v110[0], v110[1], v180[0], v180[1], v237[0], v237[1], v266.wrapping_sub(v267)) };
														break 'b40;
													} else {
														v271 = (fp as u64).wrapping_add(53760);
														v272 = (fp as u64).wrapping_add(82432);
														{ let c0: R<2> = splat(4294967295u32 as u32); i316f1022f8ddad75(cx, fp.wrapping_add(63488), v224[0], v224[1], v239, v243, v248, v253, v258, c0[0], c0[1], a3[0], a3[1], v43[0], v43[1], v110[0], v110[1], v180[0], v180[1], v237[0], v237[1], v271.wrapping_sub(v272)) };
														break 'b40;
													}
												}
												v277 = { let c0: R<2> = add_r(a5, v181); ifec1a7248fe3f158(cx, fp.wrapping_add(63488), v224[0], v224[1], v238[0], v238[1], v238[2], v238[3], a1[0], a1[1], a2[0], a2[1], false, a4[0], a4[1], a4[2], a4[3], c0[0], c0[1]) };
												v279 = bsl_r(v224, add_r(v181, v277), v181);
												v228 = v279;
												break 'b35;
											} else {
												v228 = v181;
												break 'b35;
											}
										} else {
											v228 = v181;
											break 'b35;
										}
									}
									v229 = bic_r(v189, v130);
									v230 = any(&v229);
									if v230 {
										v281 = i691e8341fed40b62(cx, fp.wrapping_add(63488), v229[0], v229[1], v148[0], v148[1], v148[2], v148[3]);
										(v179, v180, v181) = (v229, v281, v228);
										continue 'l18;
									} else {
										v184 = v228;
										break 'b24;
									}
								} else {
									v184 = v181;
									break 'b24;
								}
							} else {
								v184 = v181;
								break 'b24;
							}
						}
						v185 = bsl_r(v131, v184, splat(0u32 as u32));
						v85 = v185;
						break 'b5;
					}
				} else {
					v85 = splat(0u32 as u32);
					break 'b5;
				}
			} else {
				v85 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v83 = i994175b4b8f4d29d(cx, fp.wrapping_add(0), v2[0], v2[1], v24, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], v28, a5[0], a5[1]);
			v85 = v83;
			break 'b5;
		}
	}
	return v85;
}

/// `order_fences_items_inner`, called.
pub(super) unsafe extern "C" fn i5fd10a2a36bec7a0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v41: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v70: u64;
	let mut v72: u64;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v126: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v128: R<2>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v139: R<2>;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v155: u32;
	let mut v157: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: bool;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v174: u32;
	let mut v170: u32;
	let mut v176: u32;
	v6 = k;
	v41 = false;
	v46 = 0u32;
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7680);
	v55 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7680), 176);
	v59 = (l64(v58)[first(&v6) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v62 = cne_r(a27, splat(0u32 as u32));
	v63 = and_r(v6, v62);
	v64 = bic_r(v6, v63);
	v65 = any(&v64);
	if v65 {
		'b7: {
			if ((v47 == 0u32)) {
				v70 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v54 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
				v72 = i8de33ad058794304(cx, fp.wrapping_add(27136), v64[0], v64[1], v70);
				if ((v72 != 0u64)) {
					(((v72.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v65 {
				if ((0u32 < v49)) {
					(v85, v86, v87) = (0u32, splat(v46 as u32), splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v126 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v122 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v124 = bsl_r(v64, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v126 = v124;
										break 'b19;
									}
								}
								v128 = bsl_r(v64, ceq_r(v126, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								v115 = v128;
								break 'b18;
							} else {
								v115 = splat(if v101 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v116 = v115;
							v117 = and_r(v64, v116);
							v118 = any(&v117);
							if v118 {
								v133 = v94.wrapping_add((((160u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
								v134 = (((v133 as u64)) as *const u32).read_unaligned();
								(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v139 = bic_r(v64, v116);
							if v118 {
								v144 = a1.wrapping_add((((v85.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
								v147 = a2.wrapping_add(((v85.wrapping_mul(v53) as u64)));
								v148 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v54 as u64) as *const u8, (v148 as u64) as *mut u8, 176);
								v150 = (fp as u64).wrapping_add(32512);
								v151 = (fp as u64).wrapping_add(52224);
								i8370bbd65e280493(cx, fp.wrapping_add(37888), v117[0], v117[1], v148, v144, v147, v150.wrapping_sub(v151));
								v155 = (((v150.wrapping_add(112u64) as u64)) as *const u32).read_unaligned();
								v157 = ((((v150.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
								v158 = bsl_r(v117, splat(v155 as u32), v86);
								v159 = bsl_r(v117, splat(if v157 { u32::MAX } else { 0 }), v87);
								v161 = (((v144.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v162 = ifb64803d849ff25c(cx, fp.wrapping_add(37888), v117[0], v117[1], v148, v161);
								v163 = v157;
								if v163 {
									(v166, v167, v168) = (0u32, v158, v159);
									break 'b27;
								} else {
									v174 = v155;
									(v166, v167, v168) = (v174, v158, v159);
									break 'b27;
								}
							} else {
								(v166, v167, v168) = (v46, v86, v87);
								break 'b27;
							}
						}
						v170 = (words2(bsl_r(v139, splat(0u32 as u32), splat(v166 as u32)))[first(&v64) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v64[0], v64[1], v94, v170);
						if v65 {
							v176 = v85.wrapping_add(1u32);
							if v65 {
								if ((v176 < v49)) {
									(v85, v86, v87) = (v176, v167, v168);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v64[0], v64[1]);
		return ;
	} else {
		return ;
	}
}

/// `k0_regex`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i5fdf6c2530047851(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a7_2: uint32x4_t, a7_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1, a7_2, a7_3]);
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v17: u32;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v88: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v113: R<2>;
	let mut v114: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v206: R<2>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: u64;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v236: u64;
	let mut v237: u64;
	let mut v241: u64;
	let mut v242: u64;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v309: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v262: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v302: i64;
	let mut v304: R<4>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v295: R<2>;
	'b5: {
		v2 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v30 = (l64(a0)[first(&v2) & 7] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = (l64(a1)[first(&v2) & 7] as u64);
		v36 = eq64(a1, splat64(v34 as u64));
		v37 = bic_r(v2, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a7)[first(&v2) & 7] as u64);
		v41 = eq64(a7, splat64(v39 as u64));
		v42 = bic_r(v2, v41);
		v43 = orr_r(v38, v42);
		v44 = any(&v43);
		if v44 {
			'b7: {
				v46 = i07893af8a51f01f5(cx, fp.wrapping_add(6656), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], 30u32);
				v48 = cne_r(v46, splat(4294967295u32 as u32));
				v49 = and_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					v56 = add64(a0, splat64(8u64 as u64));
					v57 = lda_u64(v56, v49);
					v58 = add64(a0, splat64(40u64 as u64));
					v59 = lda_u64(v56, v49);
					v60 = if748fbbf0d045cec(cx, fp.wrapping_add(7680), v49[0], v49[1], v57[0], v57[1], v57[2], v57[3], v58[0], v58[1], v58[2], v58[3], v59[0], v59[1], v59[2], v59[3], v46[0], v46[1]);
					(v84, v85, v86, v87) = (v49, v60, splat(0u32 as u32), splat(4294967295u32 as u32));
					'l6: loop {
						v88 = any(&v84);
						if v88 {
							v91 = cne_r(v85, splat(4294967295u32 as u32));
							v92 = and_r(v84, v91);
							v93 = any(&v92);
							if v93 {
								v96 = i430695b8b7ce6407(cx, fp.wrapping_add(6656), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], v85[0], v85[1]);
								v97 = v96;
								v98 = and_r(v92, v97);
								v100 = ceq_r(v86, splat(0u32 as u32));
								v101 = and_r(v98, v100);
								v102 = bsl_r(v101, v85, v87);
								v104 = bsl_r(v98, add_r(v86, splat(1u32 as u32)), v86);
								if v93 {
									v107 = i36a47223d6f537ff(cx, fp.wrapping_add(6656), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], v46[0], v46[1], v85[0], v85[1]);
									(v84, v85, v86, v87) = (v92, v107, v104, v102);
									continue 'l6;
								} else {
									(v63, v64) = (v104, v102);
									break 'b7;
								}
							} else {
								(v63, v64) = (v86, v87);
								break 'b7;
							}
						} else {
							(v63, v64) = (v86, v87);
							break 'b7;
						}
					}
				} else {
					(v63, v64) = (splat(0u32 as u32), splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			'b14: {
				v65 = ne64(a5, splat64((0i64 as i64) as u64));
				v66 = v65;
				v67 = and_r(v2, v66);
				v69 = lda_u64(add64(a0, splat64(264u64 as u64)), v67);
				v70 = eq64(a5, v69);
				v71 = v70;
				v72 = bic_r(v67, v71);
				v73 = add64(a0, splat64(256u64 as u64));
				v74 = lda_u64(v73, v72);
				v75 = eq64(a5, v74);
				v80 = and_r(v65, orr_r(v70, and_r(v75, ceq_r(v63, splat(3u32 as u32)))));
				v81 = and_r(v2, v80);
				v82 = any(&v81);
				if v82 {
					sta_u32(a7, v81, a4);
					(v113, v114) = (v81, 19u32);
					break 'b14;
				} else {
					(v113, v114) = (v11, v17);
					break 'b14;
				}
			}
			v115 = bic_r(v2, v113);
			v116 = any(&v115);
			if v116 {
				'b21: {
					v118 = ceq_r(v64, splat(4294967295u32 as u32));
					v119 = v118;
					v120 = bic_r(v115, v119);
					v121 = any(&v120);
					if v121 {
						v124 = fla((fp as u64).wrapping_add(3072), 24);
						v125 = iaaef324989394b6e(cx, fp.wrapping_add(6656), v120[0], v120[1], a0[0], a0[1], a0[2], a0[3], v64[0], v64[1], v124[0], v124[1], v124[2], v124[3]);
						v127 = bsl_r(v120, ceq_r(v125, R([vdupq_n_u32(0); 2])), v118);
						v130 = v127;
						break 'b21;
					} else {
						v130 = v118;
						break 'b21;
					}
				}
				v131 = v130;
				v132 = and_r(v115, v131);
				v133 = bsl_r(v132, splat(4294967295u32 as u32), splat(v114 as u32));
				v134 = orr_r(v113, v132);
				v135 = bic_r(v115, v134);
				v136 = any(&v135);
				if v136 {
					'b26: {
						v138 = and_r(v135, v66);
						v139 = add64(a0, splat64(248u64 as u64));
						v140 = lda_u64(v139, v138);
						v141 = eq64(a5, v140);
						v142 = v141;
						v143 = bic_r(v138, v142);
						v144 = lda_u64(v73, v143);
						v147 = and_r(v65, orr_r(v141, eq64(a5, v144)));
						v148 = v147;
						v149 = and_r(v135, v148);
						v150 = any(&v149);
						if v150 {
							v153 = fla((fp as u64).wrapping_add(3072), 24);
							v154 = i1cc58ad1d130feca(cx, fp.wrapping_add(6656), v149[0], v149[1], v153[0], v153[1], v153[2], v153[3]);
							v155 = bsl_r(v149, v154, v147);
							v158 = v155;
							break 'b26;
						} else {
							v158 = v147;
							break 'b26;
						}
					}
					'b29: {
						v159 = v158;
						v160 = and_r(v135, v159);
						v161 = any(&v160);
						if v161 {
							sta_u32(a7, v160, a4);
							v164 = bsl_r(v160, splat(20u32 as u32), v133);
							v165 = orr_r(v134, v160);
							(v168, v169) = (v165, v164);
							break 'b29;
						} else {
							(v168, v169) = (v134, v133);
							break 'b29;
						}
					}
					v170 = bic_r(v135, v168);
					v171 = any(&v170);
					if v171 {
						v173 = ceq_r(a6, R([vdupq_n_u32(0); 2]));
						v175 = orr_r(v173, eq64(a5, splat64((0i64 as i64) as u64)));
						v176 = v175;
						v177 = bic_r(v170, v176);
						v178 = lda_u64(v139, v177);
						v179 = ne64(a5, v178);
						v180 = v179;
						v181 = and_r(v177, v180);
						v182 = lda_u64(v73, v181);
						v186 = orr_r(v175, and_r(v179, ne64(a5, v182)));
						v187 = and_r(v170, v186);
						v188 = bsl_r(v187, splat(4294967295u32 as u32), v169);
						v189 = orr_r(v168, v187);
						v190 = bic_r(v170, v189);
						v191 = any(&v190);
						if v191 {
							v194 = add64(a0, splat64(8u64 as u64));
							v195 = lda_u64(v194, v190);
							v196 = add64(a0, splat64(40u64 as u64));
							v197 = lda_u64(v194, v190);
							v198 = idab80099754234da(cx, fp.wrapping_add(6656), v190[0], v190[1], v195[0], v195[1], v195[2], v195[3], v196[0], v196[1], v196[2], v196[3], v197[0], v197[1], v197[2], v197[3], a2[0], a2[1]);
							v199 = add_r(a2, splat(1u32 as u32));
							(v202, v203) = (v190, v199);
							'l34: loop {
								'b39: {
									v204 = any(&v202);
									if v204 {
										v209 = clt_r(v203, v198);
										v210 = and_r(v202, v209);
										v211 = any(&v210);
										if v211 {
											'b44: {
												v214 = ief1c5a36befb01a3(cx, fp.wrapping_add(7680), v210[0], v210[1], a0[0], a0[1], a0[2], a0[3], v203[0], v203[1]);
												v217 = cne_r(and_r(v214, splat(65535u32 as u32)), splat(42u32 as u32));
												v218 = and_r(v210, v217);
												v219 = bic_r(v210, v218);
												v220 = bic_r(v219, v189);
												v221 = any(&v220);
												if v221 {
													'b45: {
														v224 = fla((fp as u64).wrapping_add(3072), 24);
														v225 = fla((fp as u64).wrapping_add(4608), 24);
														v226 = (l64(a0)[first(&v220) & 7] as u64);
														v228 = eq64(a0, splat64(v226 as u64));
														v229 = bic_r(v220, v228);
														v230 = any(&v229);
														if v230 {
															v236 = (fp as u64).wrapping_add(4608);
															v237 = (fp as u64).wrapping_add(8192);
															i71afb4d6125be18b(cx, fp.wrapping_add(6656), v220[0], v220[1], a0[0], a0[1], a0[2], a0[3], v203[0], v203[1], v236.wrapping_sub(v237));
															break 'b45;
														} else {
															v241 = (fp as u64).wrapping_add(4608);
															v242 = (fp as u64).wrapping_add(8192);
															i9295e4efa6bc433f(cx, fp.wrapping_add(6656), v220[0], v220[1], v226, v203[0], v203[1], v241.wrapping_sub(v242));
															break 'b45;
														}
													}
													v246 = i430e4c8f23233541(cx, fp.wrapping_add(6656), v220[0], v220[1], v224[0], v224[1], v224[2], v224[3], v225[0], v225[1], v225[2], v225[3]);
													v248 = ceq_r(v246, splat(4294967295u32 as u32));
													v249 = and_r(v220, v248);
													v250 = orr_r(v218, v249);
													v251 = bic_r(v220, v250);
													v252 = bic_r(v251, v189);
													v253 = any(&v252);
													if v253 {
														(v257, v258, v259) = (v252, v199, splat(if false { u32::MAX } else { 0 }));
														'l50: loop {
															'b55: {
																v260 = any(&v257);
																if v260 {
																	v268 = clt_r(v258, v203);
																	v271 = and_r(v268, ceq_r(v259, R([vdupq_n_u32(0); 2])));
																	v272 = and_r(v257, v271);
																	v273 = any(&v272);
																	if v273 {
																		'b60: {
																			v276 = ief1c5a36befb01a3(cx, fp.wrapping_add(7680), v272[0], v272[1], a0[0], a0[1], a0[2], a0[3], v258[0], v258[1]);
																			v278 = ceq_r(and_r(v276, splat(65535u32 as u32)), splat(42u32 as u32));
																			v279 = v278;
																			v280 = and_r(v272, v279);
																			v281 = any(&v280);
																			if v281 {
																				v284 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(6656), v280[0], v280[1], a0[0], a0[1], a0[2], a0[3], v258[0], v258[1]);
																				v285 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(6656), v280[0], v280[1], a0[0], a0[1], a0[2], a0[3], v203[0], v203[1]);
																				v287 = bsl_r(v280, eq64(v284, v285), v278);
																				v290 = v287;
																				break 'b60;
																			} else {
																				v290 = v278;
																				break 'b60;
																			}
																		}
																		v291 = bsl_r(v272, v290, v259);
																		v292 = bic_r(v272, v189);
																		v293 = any(&v292);
																		if v293 {
																			v295 = add_r(v258, splat(1u32 as u32));
																			(v257, v258, v259) = (v292, v295, v291);
																			continue 'l50;
																		} else {
																			v262 = v291;
																			break 'b55;
																		}
																	} else {
																		v262 = v259;
																		break 'b55;
																	}
																} else {
																	v262 = v259;
																	break 'b55;
																}
															}
															v264 = ceq_r(v262, R([vdupq_n_u32(0); 2]));
															v265 = and_r(v252, v264);
															v266 = any(&v265);
															if v266 {
																v299 = lda_u64(add64(a0, splat64(176u64 as u64)), v265);
																v300 = cat_w(a2, R([vdupq_n_u32(0); 2]));
																v301 = sx64(a3);
																v302 = ((-1i64 as i32) as i64);
																v304 = cat_w(add_r(v63, v246), R([vdupq_n_u32(0); 2]));
																{ let c0: R<4> = splat64(v302 as u64); let c1: R<4> = cat_w(v203, R([vdupq_n_u32(0); 2])); i06f3a44df1d1e566(cx, fp.wrapping_add(6656), v265[0], v265[1], a1[0], a1[1], a1[2], a1[3], 2u32, v299[0], v299[1], v299[2], v299[3], v300[0], v300[1], v300[2], v300[3], v301[0], v301[1], v301[2], v301[3], c0[0], c0[1], c0[2], c0[3], v304[0], v304[1], v304[2], v304[3], c1[0], c1[1], c1[2], c1[3]) };
																break 'b44;
															} else {
																break 'b44;
															}
														}
													} else {
														break 'b44;
													}
												} else {
													break 'b44;
												}
											}
											v233 = bic_r(v210, v189);
											v234 = any(&v233);
											if v234 {
												v309 = add_r(v203, splat(1u32 as u32));
												(v202, v203) = (v233, v309);
												continue 'l34;
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								}
								v206 = bsl_r(v190, splat(4294967295u32 as u32), v188);
								v54 = v206;
								break 'b5;
							}
						} else {
							v54 = v188;
							break 'b5;
						}
					} else {
						v54 = v169;
						break 'b5;
					}
				} else {
					v54 = v133;
					break 'b5;
				}
			} else {
				v54 = splat(v114 as u32);
				break 'b5;
			}
		} else {
			v52 = i2fcfbe5564e22045(cx, fp.wrapping_add(0), v2[0], v2[1], v30, v34, a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], v39);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `clif_rel_group`, called.
pub(super) unsafe extern "C" fn i5fefa911096a99d4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u64) -> u64 {
	let k = R([k_0, k_1]);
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

/// `made_text`, called.
pub(super) unsafe extern "C" fn i60083eb5f497cf50(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v3 = k;
		v14 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), a2));
		v15 = add_r(v14, splat(8u32 as u32));
		v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v15), 1);
		v19 = add_r(v14, splat(12u32 as u32));
		v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v19), 1);
		v24 = ceq_r(v18, splat(4294967295u32 as u32));
		v25 = and_r(v3, v24);
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = add_r(splat(328u32 as u32), v18);
			v30 = add_r(v29, v22);
			v31 = fla((fp as u64).wrapping_add(3840), 24);
			zrob((fp as u64).wrapping_add(3840), &v26, 24);
			stj_u64(v26, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(3840)).wrapping_add(j as u64 * 24)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(3848), 24);
			stj_u32(v26, v29, |j| (((fp as u64).wrapping_add(3848)).wrapping_add(j as u64 * 24)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(3852), 24);
			stj_u32(v26, v30, |j| (((fp as u64).wrapping_add(3852)).wrapping_add(j as u64 * 24)) as *mut u8);
			v38 = fla((fp as u64).wrapping_add(3856), 24);
			stj_u8(v26, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(3856)).wrapping_add(j as u64 * 24)) as *mut u8);
			v40 = fla((fp as u64).wrapping_add(4608), 4);
			v42 = fla((fp as u64).wrapping_add(1792), 4);
			cpy(l64(a3), at((fp as u64).wrapping_add(3840), iota(0), 24), &v26, 24);
			v45 = bsl_r(v26, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v45;
			break 'b3;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v48;
}

/// `clif_rows_get`, called.
pub(super) unsafe extern "C" fn i601c36caffca47c0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v39: R<2>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = if5a479f45ff6f6ce(cx, fp.wrapping_add(3072), v36[0], v36[1], a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i608580ecbc8bb0d3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v8: R<2>;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v34: u32;
	let mut v31: u32;
	let mut v37: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v61: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v73: u32;
	let mut v58: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v82: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: bool;
	let mut v83: u32;
	let mut v87: u32;
	'b3: {
		v8 = k;
		v23 = a3.wrapping_shr(3u32 as u32);
		v24 = i0c2e997a3c256d19(cx, fp.wrapping_add(3584), v8[0], v8[1], a0, a1, a2, v23);
		v25 = v23.wrapping_mul(8u32);
		v26 = a3.wrapping_sub(v25);
		if ((v26 == 0u32)) {
			v29 = (v24 as u32);
			v34 = v29;
			break 'b3;
		} else {
			'b8: {
				v31 = i714a28c407b99ab6(cx, fp.wrapping_add(3584), v8[0], v8[1], a0, a1, a2, 1u32);
				if ((v31 == 1u32)) {
					v37 = i9a43700f62befa2c(cx, fp.wrapping_add(3584), v8[0], v8[1], a0, a1, a2, 2u32, v25.wrapping_shr(10u32 as u32));
					v39 = ia8e0026196548ce1(cx, fp.wrapping_add(5632), v8[0], v8[1], a0, v37, ((v25 & 1023u32)), 8u32);
					v40 = (!0u64);
					v44 = v40.wrapping_shr(((7u32.wrapping_sub(v26).wrapping_mul(8u32) as u64)) as u32);
					v46 = (v44 & ((!255u64)));
					v47 = (v39 & v46);
					v48 = (!v47);
					if ((((((((!(((((v48 & 9187201950435737471u64)).wrapping_add(9187201950435737471u64)) | v48)))) & 9259542123273814144u64)) & v46)) == 0u64)) {
						v61 = (v47 & 71777214294589695u64);
						v64 = v61.wrapping_add(((v47.wrapping_shr(8u64 as u32) & 71777214294589695u64)));
						v65 = (v64 & 281470681808895u64);
						v68 = v65.wrapping_add(((v64.wrapping_shr(16u64 as u32) & 281470681808895u64)));
						v69 = (v68 & 4294967295u64);
						v73 = (v24.wrapping_add(v69.wrapping_add(v68.wrapping_shr(32u64 as u32))) as u32);
						v34 = v73;
						break 'b3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b12: {
				v58 = v25.wrapping_add(1u32);
				if ((v58 <= a3)) {
					(v76, v77) = (v58, v24);
					'l11: loop {
						v78 = i4668db2cc258ab20(cx, fp.wrapping_add(3584), v8[0], v8[1], a0, a1, a2, 1u32, v76);
						v79 = v77.wrapping_add(v78);
						v80 = any(&v8);
						if v80 {
							v87 = v76.wrapping_add(1u32);
							if v80 {
								if ((v87 <= a3)) {
									(v76, v77) = (v87, v79);
									continue 'l11;
								} else {
									v82 = v79;
									break 'b12;
								}
							} else {
								v82 = v79;
								break 'b12;
							}
						} else {
							v82 = v79;
							break 'b12;
						}
					}
				} else {
					v82 = v24;
					break 'b12;
				}
			}
			v83 = (v82 as u32);
			v34 = v83;
			break 'b3;
		}
	}
	return v34;
}

/// `wave_join_count_inner`, called.
pub(super) unsafe extern "C" fn i608f76c7a52fef9a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v11: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v97: u64;
	let mut v98: u32;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v106: u32;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<4>;
	let mut v115: u64;
	let mut v119: R<2>;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v162: u32;
	let mut v166: R<2>;
	let mut v168: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(41984);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(25088), v11[0], v11[1], v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(7936), 176);
	v63 = (l64(v62)[first(&v11) & 7] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v11[0], v11[1], a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v11[0], v11[1], v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v97 = v73.wrapping_add(24u64);
			v98 = (((v97 as u64)) as *const u32).read_unaligned();
			v99 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v98);
			v101 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v102 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v101);
			v104 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v106 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v108 = (((v73.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v109 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v108);
			v110 = (fp as u64).wrapping_add(19712);
			v111 = (fp as u64).wrapping_add(28672);
			i03e130c56ffe4eeb(cx, fp.wrapping_add(25088), v11[0], v11[1], v73, v99, v102, 8u32, v104, v106, v109, v110.wrapping_sub(v111));
			v114 = fla((fp as u64).wrapping_add(19712), 56);
			v115 = (l64(v114)[first(&v11) & 7] as u64);
			core::ptr::copy((v115 as u64) as *const u8, (v110 as u64) as *mut u8, 56);
			v119 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v124 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v126 = cge_r(v119, splat(v124 as u32));
			v127 = and_r(v11, v126);
			v128 = bic_r(v11, v127);
			v129 = any(&v128);
			if v129 {
				v132 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v128[0], v128[1], v58, v132);
				v135 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v128[0], v128[1], v58, v135);
				v137 = v73.wrapping_add(20u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v128[0], v128[1], v58, v138);
				v140 = (((v76 as u64)) as *const u32).read_unaligned();
				v141 = { let c0: R<4> = splat64(v133 as u64); i5361d1fdcd9d73cf(cx, fp.wrapping_add(25088), v128[0], v128[1], c0[0], c0[1], c0[2], c0[3], v139, v136, v119[0], v119[1], v140, 2u32) };
				v143 = ceq_r(v141, splat(4294967295u32 as u32));
				v144 = and_r(v128, v143);
				v145 = orr_r(v127, v144);
				v146 = bic_r(v128, v145);
				v147 = any(&v146);
				if v147 {
					v151 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v152 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v146[0], v146[1], v58, v151);
					v154 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v155 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v146[0], v146[1], v58, v154);
					v156 = (((v137 as u64)) as *const u32).read_unaligned();
					v157 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v146[0], v146[1], v58, v156);
					v158 = (((v97 as u64)) as *const u32).read_unaligned();
					v159 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v146[0], v146[1], v58, v158);
					v160 = { let c0: R<4> = splat64(v58 as u64); let c1: R<4> = splat64(v152 as u64); icad7572b57580b15(cx, fp.wrapping_add(25088), v146[0], v146[1], c0[0], c0[1], c0[2], c0[3], v133, c1[0], c1[1], c1[2], c1[3], v155, v157, v159, v110, v136, v119[0], v119[1], v141[0], v141[1], 2u32) };
					v162 = (((v136.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v119), splat(3u32 as u32))));
					v168 = add64(splat64(v136 as u64), cat_w(v166, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v166, 1, v146, orr_r(splat(536870912u32 as u32), v160));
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

/// `kill_less`, called.
pub(super) unsafe extern "C" fn i60d932ee486661d8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v0 = k;
		v55 = fla((fp as u64).wrapping_add(0), 4);
		v56 = (fp as u64).wrapping_add(0);
		v57 = a0.wrapping_sub(v56);
		v58 = add64(v55, splat64(v57 as u64));
		v7 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
		v8 = add64(v58, splat64(256u64 as u64));
		v9 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r))));
		v10 = mul_r(splat(4u32 as u32), a1);
		v14 = lda_u32_o(add64(v7, cat_w(add_r(v9, v10), R([vdupq_n_u32(0); 2]))), v0);
		v15 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
		v16 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r))));
		v17 = mul_r(splat(4u32 as u32), a2);
		v21 = lda_u32_o(add64(v15, cat_w(add_r(v16, v17), R([vdupq_n_u32(0); 2]))), v0);
		v23 = cne_r(v14, v21);
		v24 = and_r(v0, v23);
		v25 = clt_r(v14, v21);
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
			v30 = add64(v58, splat64(384u64 as u64));
			v31 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
			v35 = lda_u32_o(add64(v29, cat_w(add_r(v31, v10), R([vdupq_n_u32(0); 2]))), v26);
			v36 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
			v37 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v57 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
			v41 = lda_u32_o(add64(v36, cat_w(add_r(v37, v17), R([vdupq_n_u32(0); 2]))), v26);
			v43 = cne_r(v35, v41);
			v44 = and_r(v26, v43);
			v46 = bsl_r(v44, clt_r(v35, v41), v25);
			v47 = orr_r(v24, v44);
			v48 = bic_r(v26, v47);
			v50 = bsl_r(v48, clt_r(a1, a2), v46);
			v53 = v50;
			break 'b3;
		} else {
			v53 = v25;
			break 'b3;
		}
	}
	return v53;
}

