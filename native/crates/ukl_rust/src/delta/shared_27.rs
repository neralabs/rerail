//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `anti_rows_anti`'s chunk of every lane.
pub(super) unsafe fn i5766655baa838c99(cx: Cx) {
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
	i4cc8784806b32aaf(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `wv_xfits`, called.
pub(super) unsafe extern "C" fn i5782e6e42e6e10ce(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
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
							v59 = ib23f79fe0f1bf9c4(cx, fp.wrapping_add(11264), v54[0], v54[1], a0, v22, a2[0], a2[1], a3[0], a3[1], a4, v25);
							v60 = add_r(v48, splat(4u32 as u32));
							v63 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v54, v60), 1);
							v66 = { let c0: R<2> = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)); i182adfb23e169c59(cx, fp.wrapping_add(11264), v54[0], v54[1], a0, v22, a2[0], a2[1], a3[0], a3[1], a4, c0[0], c0[1]) };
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
								v78 = i481110c2119fd917(cx, fp.wrapping_add(11264), v55[0], v55[1], a0, a1[0], a1[1], v25);
								v79 = v78;
								v80 = and_r(v55, v79);
								v81 = any(&v80);
								if v81 {
									v89 = ib23f79fe0f1bf9c4(cx, fp.wrapping_add(11264), v80[0], v80[1], a0, v22, a2[0], a2[1], a3[0], a3[1], a4, v25);
									v90 = i2c7f0da1b9c345a2(cx, fp.wrapping_add(11264), v80[0], v80[1], a0, a1[0], a1[1], v25);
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

/// `state_first`, called.
pub(super) unsafe extern "C" fn i579a3130aa6cd1a1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	v0 = k;
	v6 = fla((fp as u64).wrapping_add(6400), 368);
	v7 = fla((fp as u64).wrapping_add(37120), 368);
	v8 = (fp as u64).wrapping_add(48896);
	i297acb71bf87cbcb(cx, fp.wrapping_add(72704), v0[0], v0[1], a0, a1);
	v10 = (fp as u64).wrapping_add(90624);
	core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 368);
	cpy(at((fp as u64).wrapping_add(37120), iota(0), 368), [(v8 as u64); 8], &v0, 368);
	v13 = fla((fp as u64).wrapping_add(37424), 368);
	stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(37424)).wrapping_add(j as u64 * 368)) as *mut u8);
	v15 = fla((fp as u64).wrapping_add(37400), 368);
	stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(37400)).wrapping_add(j as u64 * 368)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(37384), 368);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(37384)).wrapping_add(j as u64 * 368)) as *mut u8);
	v20 = fla((fp as u64).wrapping_add(60928), 368);
	cpyb((fp as u64).wrapping_add(60928), (fp as u64).wrapping_add(37120), &v0, 368);
	v22 = fla((fp as u64).wrapping_add(18176), 368);
	cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(60928), &v0, 368);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18176), &v0, 368);
	v25 = ieda31b435d16d95e(cx, fp.wrapping_add(30720), v0[0], v0[1], v6[0], v6[1], v6[2], v6[3]);
	return v25;
}

/// `packed_col`, called.
pub(super) unsafe extern "C" fn i57b0c8c4a34f60d0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v29: R<4>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32_o(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = i71b77df53d5e168a(cx, fp.wrapping_add(0), v3[0], v3[1], v8, a1[0], a1[1]);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `wave_gate_lowest`'s chunk of every lane.
pub(super) unsafe fn i57ef762322238453(cx: Cx) {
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
	i1c0ebf0a5912ae51(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `phase_bloom_open`, called.
pub(super) unsafe extern "C" fn i57f701d7fd67bf4f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v77: u32;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v17 = add64(a0, splat64(184u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = i0a29032f14c1f890(cx, fp.wrapping_add(24576), v0[0], v0[1], v18[0], v18[1], v18[2], v18[3]);
	(v21, v22, v23) = (v0, 0u32, v7);
	'l1: loop {
		v24 = any(&v21);
		if v24 {
			v27 = clt_r(splat(v22 as u32), v19);
			v28 = and_r(v21, v27);
			v29 = any(&v28);
			if v29 {
				v33 = lda_u32(add64(a2, splat64(220u64 as u64)), v28);
				v36 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(mul_r(v33, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v39, v40) = (v28, splat(1u32 as u32));
				'l6: loop {
					'b11: {
						v41 = any(&v39);
						if v41 {
							v56 = clt_r(v40, v36);
							v57 = and_r(v39, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, mul_r(v40, splat(2u32 as u32)), v40);
								(v39, v40) = (v57, v62);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b14: {
						v43 = ib470aa57809f3971(cx, fp.wrapping_add(24576), v28[0], v28[1], a3, 1u32, 64u32, 64u32);
						v45 = { let c0: R<2> = mul_r(splat(8u32 as u32), v40); iad3f71c3309a29f6(cx, fp.wrapping_add(24576), v28[0], v28[1], a3, 1u32, c0[0], c0[1], 64u32) };
						v46 = ceq_r(v43, splat(4294967295u32 as u32));
						v49 = orr_r(v46, ceq_r(v45, splat(4294967295u32 as u32)));
						v50 = and_r(v28, v49);
						v51 = orr_r(v23, v50);
						v52 = bic_r(v28, v51);
						v53 = any(&v52);
						if v53 {
							i85c58283cec5dc46(cx, fp.wrapping_add(24576), v52[0], v52[1], a1, v43[0], v43[1], v45[0], v45[1], v40[0], v40[1], 8u32);
							v66 = lda_u64(v17, v52);
							v67 = { let c0: R<2> = splat(v22 as u32); i412eecac046176e0(cx, fp.wrapping_add(24576), v52[0], v52[1], v66[0], v66[1], v66[2], v66[3], c0[0], c0[1]) };
							v69 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v67));
							v71 = add64(splat64(a1 as u64), cat_w(v69, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v69); stj_u64(v52, cat_w(v43, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					if v53 {
						v77 = v22.wrapping_add(1u32);
						(v21, v22, v23) = (v52, v77, v51);
						continue 'l1;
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

/// `wv_present`, called.
pub(super) unsafe extern "C" fn i583ff798694e1ab6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v3: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: bool;
	let mut v52: bool;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: u32;
	let mut v84: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v104: u64;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v112: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v166: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	'b3: {
		v3 = k;
		v29 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v47 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v44), 1);
		v48 = sub_r(v47, splat(1u32 as u32));
		v49 = i8ffcca4202ea5a11(cx, fp.wrapping_add(14848), v3[0], v3[1], a0, a1, a3[0], a3[1], a5[0], a5[1], a6[0], a6[1], v48[0], v48[1]);
		v50 = (v29 == 4u32);
		if v50 {
			v52 = (v31 == 1u32);
			v55 = v52;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		if v55 {
			v58 = lt64s(splat64(((v33 as i64)) as u64), v49);
			v61 = v58;
			break 'b6;
		} else {
			v61 = splat(if v55 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b11: {
		v62 = v61;
		v63 = and_r(v3, v62);
		v64 = bic_r(v3, v63);
		v65 = any(&v64);
		if v65 {
			'b12: {
				if v50 {
					v71 = (v31 == 1u32);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v50;
					break 'b12;
				}
			}
			'b15: {
				if v74 {
					v77 = eq64(v49, splat64(((v33 as i64)) as u64));
					v80 = v77;
					break 'b15;
				} else {
					v80 = splat(if v74 { u32::MAX } else { 0 });
					break 'b15;
				}
			}
			(v82, v83) = (v64, 0u32);
			'l16: loop {
				'b21: {
					v84 = any(&v82);
					if v84 {
						v97 = clt_r(splat(v83 as u32), v48);
						v98 = and_r(v82, v97);
						v99 = any(&v98);
						if v99 {
							v102 = fla((fp as u64).wrapping_add(9728), 128);
							v104 = ((v83 as u64)).wrapping_mul(8u64);
							v105 = add64(v102, splat64(v104 as u64));
							v106 = i0c3d46d60ed08ed0(cx, fp.wrapping_add(14848), v98[0], v98[1], a0, a1, a3[0], a3[1], a5[0], a5[1], a6[0], a6[1], v83);
							stj_u64(v98, v106, |j| (((fp as u64).wrapping_add(9728).wrapping_add((v104 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
							v108 = bic_r(v98, v63);
							v109 = any(&v108);
							if v109 {
								v112 = v83.wrapping_add(1u32);
								(v82, v83) = (v108, v112);
								continue 'l16;
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v86 = fla((fp as u64).wrapping_add(9728), 128);
				v87 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a2 as u64); ie881c69fe50419e3(cx, fp.wrapping_add(14848), v64[0], v64[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], a4[0], a4[1], v86[0], v86[1], v86[2], v86[3], v48[0], v48[1]) };
				v89 = ceq_r(v87, splat(0u32 as u32));
				v90 = and_r(v64, v89);
				v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v92 = orr_r(v63, v90);
				v93 = bic_r(v64, v92);
				v94 = any(&v93);
				if v94 {
					v117 = cne_r(and_r(v87, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v118 = and_r(v93, v117);
					v120 = bsl_r(v118, ceq_r(v80, R([vdupq_n_u32(0); 2])), v91);
					v121 = orr_r(v92, v118);
					v122 = bic_r(v93, v121);
					v123 = any(&v122);
					if v123 {
						'b30: {
							v127 = sub_r(and_r(v87, splat(268435455u32 as u32)), splat(1u32 as u32));
							v128 = a7;
							v129 = and_r(v122, v128);
							v130 = any(&v129);
							if v130 {
								v134 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v137 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v129, v134), 1);
								v139 = bsl_r(v129, cge_r(v127, v137), a7);
								v142 = v139;
								break 'b30;
							} else {
								v142 = a7;
								break 'b30;
							}
						}
						'b33: {
							v143 = v142;
							v144 = and_r(v122, v143);
							v145 = any(&v144);
							if v145 {
								v149 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v152 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v144, v149), 1);
								v154 = bsl_r(v144, clt_r(v127, v152), v142);
								v157 = v154;
								break 'b33;
							} else {
								v157 = v142;
								break 'b33;
							}
						}
						'b38: {
							v158 = v157;
							v159 = and_r(v122, v158);
							v160 = any(&v159);
							if v160 {
								'b39: {
									v162 = (v29 == 2u32);
									if v162 {
										v169 = bsl_r(v159, splat(if ((v31 == 1u32)) { u32::MAX } else { 0 }), splat(if v162 { u32::MAX } else { 0 }));
										v172 = v169;
										break 'b39;
									} else {
										v172 = splat(if v162 { u32::MAX } else { 0 });
										break 'b39;
									}
								}
								'b42: {
									v174 = and_r(v172, splat(if ((v37 != 0u32)) { u32::MAX } else { 0 }));
									v175 = v174;
									v176 = bic_r(v159, v175);
									v177 = any(&v176);
									if v177 {
										v179 = add_r(splat(v40 as u32), a4);
										v183 = ldg_u32_o((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v176, v179), 4);
										v184 = i5a732ed55de22a90(cx, fp.wrapping_add(23040), v176[0], v176[1], a0, v183[0], v183[1]);
										v186 = lda_u64_o(add64(v184, splat64(600u64 as u64)), v176);
										v192 = lda_u32_o(add64(v184, add64(v186, cat_w(mul_r(splat(4u32 as u32), v127), R([vdupq_n_u32(0); 2])))), v176);
										v194 = bsl_r(v176, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v192.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v174);
										v197 = v194;
										break 'b42;
									} else {
										v197 = v174;
										break 'b42;
									}
								}
								v198 = bsl_r(v159, v197, v157);
								v165 = v198;
								break 'b38;
							} else {
								v165 = v157;
								break 'b38;
							}
						}
						v166 = bsl_r(v122, v165, v120);
						v69 = v166;
						break 'b11;
					} else {
						v69 = v120;
						break 'b11;
					}
				} else {
					v69 = v91;
					break 'b11;
				}
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v69;
}

/// `chains_names_inner`, called.
pub(super) unsafe extern "C" fn i58578a2145605550(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v26: R<2>;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v108: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v146: u64;
	let mut v148: u32;
	let mut v150: u64;
	let mut v152: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u64;
	let mut v168: u64;
	let mut v169: u32;
	let mut v173: u64;
	let mut v181: u32;
	let mut v192: u32;
	let mut v184: u32;
	let mut v205: u32;
	let mut v238: u32;
	let mut v201: u64;
	let mut v209: u64;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: u32;
	let mut v239: u64;
	let mut v240: u64;
	let mut v241: u32;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u64;
	let mut v250: u64;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: u64;
	let mut v217: u32;
	let mut v221: u32;
	let mut v219: u32;
	let mut v230: u32;
	let mut v296: u32;
	let mut v222: u64;
	let mut v224: u64;
	let mut v227: u64;
	let mut v228: u32;
	let mut v299: u32;
	let mut v300: u32;
	let mut v304: u64;
	let mut v306: u32;
	let mut v307: u32;
	let mut v309: u32;
	let mut v311: u32;
	let mut v317: u32;
	let mut v319: u32;
	let mut v321: u32;
	let mut v328: u32;
	let mut v333: u32;
	let mut v341: u32;
	v26 = k;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(7936);
	v77 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(24576), v26[0], v26[1]);
	v79 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = i21caf6f2fed31640(cx, fp.wrapping_add(24576), v26[0], v26[1], a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v86 = i7ae4700ab417ae6a(cx, fp.wrapping_add(24576), v26[0], v26[1], v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v96 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v100 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v101 = (v100 != 0u32);
			if v101 {
				v108 = v101;
				break 'b5;
			} else {
				v105 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v106 = (v105 != 0u32);
				v108 = v106;
				break 'b5;
			}
		}
		if v108 {
			return ;
		} else {
			v113 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v118 = (((v97.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v113, splat(v118 as u32));
			v121 = and_r(v26, v120);
			v122 = bic_r(v26, v121);
			v123 = any(&v122);
			if v123 {
				v126 = cne_r(v113, splat(0u32 as u32));
				v127 = and_r(v122, v126);
				v128 = orr_r(v121, v127);
				v129 = bic_r(v122, v128);
				v130 = any(&v129);
				if v130 {
					'b15: {
						v134 = (((v90.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v135 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v129[0], v129[1], v76, v134);
						v137 = (((v90.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v138 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v129[0], v129[1], v76, v137);
						v139 = (fp as u64).wrapping_add(20480);
						v141 = (((v90.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v142 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v129[0], v129[1], v76, v141);
						v143 = (fp as u64).wrapping_add(24832);
						core::ptr::write_bytes((v143 as u64) as *mut u8, 0, 16);
						(((v143 as u64)) as *mut u64).write_unaligned(v142);
						v146 = (fp as u64).wrapping_add(24840);
						v148 = (((v142.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v146 as u64)) as *mut u32).write_unaligned(v148);
						v150 = (fp as u64).wrapping_add(25600);
						core::ptr::copy((v143 as u64) as *const u8, (v150 as u64) as *mut u8, 16);
						v152 = (fp as u64).wrapping_add(20992);
						core::ptr::copy((v150 as u64) as *const u8, (v152 as u64) as *mut u8, 16);
						core::ptr::copy((v152 as u64) as *const u8, (v139 as u64) as *mut u8, 16);
						if v130 {
							v157 = 0u32;
							'l14: loop {
								'b20: {
									v158 = (fp as u64).wrapping_add(21760);
									v160 = (((v138.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
									v162 = v160.wrapping_sub(31u32).wrapping_add(v157);
									v163 = (fp as u64).wrapping_add(22528);
									ibf680e1f47d83d6c(cx, fp.wrapping_add(24576), v129[0], v129[1], v138, v162);
									v165 = (fp as u64).wrapping_add(27136);
									core::ptr::copy((v165 as u64) as *const u8, (v163 as u64) as *mut u8, 24);
									core::ptr::copy((v163 as u64) as *const u8, (v158 as u64) as *mut u8, 24);
									v168 = ie105abb98bb23281(cx, fp.wrapping_add(24576), v129[0], v129[1], v158);
									v169 = i515670dc2730e291(cx, fp.wrapping_add(24576), v129[0], v129[1], v139, v158, v168);
									v173 = v135.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v157)) as u64)));
									if ((v169 == 4294967295u32)) {
										v181 = 0u32;
										break 'b20;
									} else {
										v181 = v169;
										break 'b20;
									}
								}
								(((v173 as u64)) as *mut u32).write_unaligned(v181);
								if v130 {
									v184 = v157.wrapping_add(1u32);
									if v130 {
										if ((v184 < 31u32)) {
											v157 = v184;
											continue 'l14;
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
						} else {
							break 'b15;
						}
					}
					'b22: {
						if v130 {
							v192 = 0u32;
							'l21: loop {
								'b33: {
									if ((v192 != 0u32)) {
										if ((v192 != 111u32)) {
											'b44: {
												v201 = (fp as u64).wrapping_add(22016);
												if ((v192 < 111u32)) {
													v217 = v192.wrapping_sub(1u32);
													v221 = v217;
													break 'b44;
												} else {
													v219 = v192.wrapping_sub(2u32);
													v221 = v219;
													break 'b44;
												}
											}
											v222 = (fp as u64).wrapping_add(22784);
											ibf680e1f47d83d6c(cx, fp.wrapping_add(24576), v129[0], v129[1], v138, v221);
											v224 = (fp as u64).wrapping_add(27136);
											core::ptr::copy((v224 as u64) as *const u8, (v222 as u64) as *mut u8, 24);
											core::ptr::copy((v222 as u64) as *const u8, (v201 as u64) as *mut u8, 24);
											v227 = ie105abb98bb23281(cx, fp.wrapping_add(24576), v129[0], v129[1], v201);
											v228 = i515670dc2730e291(cx, fp.wrapping_add(24576), v129[0], v129[1], v139, v201, v227);
											v205 = v228;
											break 'b33;
										} else {
											v205 = 4294967295u32;
											break 'b33;
										}
									} else {
										v205 = 4294967295u32;
										break 'b33;
									}
								}
								v209 = v135.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(v192)) as u64)));
								v211 = splat(if ((v205 == 4294967295u32)) { u32::MAX } else { 0 });
								v212 = bic_r(v129, v211);
								v214 = (words2(bsl_r(v212, splat(v205 as u32), splat(0u32 as u32)))[first(&v129) & 7] as u32);
								(((v209 as u64)) as *mut u32).write_unaligned(v214);
								if v130 {
									v230 = v192.wrapping_add(1u32);
									if v130 {
										if ((v230 < 156u32)) {
											v192 = v230;
											continue 'l21;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							}
						} else {
							break 'b22;
						}
					}
					'b35: {
						if v130 {
							v238 = 0u32;
							'l34: loop {
								'b47: {
									v239 = (fp as u64).wrapping_add(21760);
									v240 = v138.wrapping_add(332u64);
									v241 = (((v240 as u64)) as *const u32).read_unaligned();
									v244 = v241.wrapping_sub(31u32).wrapping_sub(99u32).wrapping_add(v238);
									v245 = (fp as u64).wrapping_add(22528);
									ibf680e1f47d83d6c(cx, fp.wrapping_add(24576), v129[0], v129[1], v138, v244);
									v247 = (fp as u64).wrapping_add(27136);
									core::ptr::copy((v247 as u64) as *const u8, (v245 as u64) as *mut u8, 24);
									core::ptr::copy((v245 as u64) as *const u8, (v239 as u64) as *mut u8, 24);
									v250 = ie105abb98bb23281(cx, fp.wrapping_add(24576), v129[0], v129[1], v239);
									v251 = i515670dc2730e291(cx, fp.wrapping_add(24576), v129[0], v129[1], v139, v239, v250);
									v253 = 1200u32.wrapping_add(16u32.wrapping_mul(v238));
									v255 = v135.wrapping_add(((v253 as u64)));
									if ((v251 == 4294967295u32)) {
										v296 = 0u32;
										break 'b47;
									} else {
										v296 = v251;
										break 'b47;
									}
								}
								'b53: {
									(((v255 as u64)) as *mut u32).write_unaligned(v296);
									if v130 {
										v299 = 0u32;
										'l52: loop {
											v300 = v253.wrapping_add(4u32);
											v304 = v135.wrapping_add(((v300.wrapping_add(4u32.wrapping_mul(v299)) as u64)));
											v306 = (((v138.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
											v307 = (((v240 as u64)) as *const u32).read_unaligned();
											v309 = 336u32.wrapping_add(4u32.wrapping_mul(v306));
											v311 = v309.wrapping_add(4u32.wrapping_mul(v307));
											v317 = (((v138.wrapping_add(((v309.wrapping_add(4u32.wrapping_mul(v307.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
											v319 = v311.wrapping_add(v317).wrapping_add(3u32);
											v321 = (v319 & ((!3u32)));
											v328 = (((v138.wrapping_add(((v321.wrapping_add(4u32.wrapping_mul(3u32.wrapping_mul(v238).wrapping_add(v299))) as u64))) as u64)) as *const u32).read_unaligned();
											(((v304 as u64)) as *mut u32).write_unaligned(v328);
											if v130 {
												v333 = v299.wrapping_add(1u32);
												if v130 {
													if ((v333 < 3u32)) {
														v299 = v333;
														continue 'l52;
													} else {
														break 'b53;
													}
												} else {
													break 'b53;
												}
											} else {
												break 'b53;
											}
										}
									} else {
										break 'b53;
									}
								}
								if v130 {
									v341 = v238.wrapping_add(1u32);
									if v130 {
										if ((v341 < 99u32)) {
											v238 = v341;
											continue 'l34;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								} else {
									break 'b35;
								}
							}
						} else {
							break 'b35;
						}
					}
					(((v135.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v135.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned(0u32);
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

/// `wv_index`, called.
pub(super) unsafe extern "C" fn i585a37f2c4e78c97(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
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
	v14 = ic3b5cf9c009dbba3(cx, fp.wrapping_add(3072), v1[0], v1[1], v11, v12, v13, a1[0], a1[1]);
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
							v38 = ia14286194344fb85(cx, fp.wrapping_add(2048), v34[0], v34[1], a0, v17[0], v17[1]);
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
						v47 = i230c92e817b44367(cx, fp.wrapping_add(2048), v34[0], v34[1], a0, a1[0], a1[1], v17[0], v17[1]);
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

/// `wv_of_stratum`, called.
pub(super) unsafe extern "C" fn i585ac31fa14be685(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<2>;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `rr_view`, called.
pub(super) unsafe extern "C" fn i585fcf5480fbea2b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v24: R<2>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u32;
	let mut v68: bool;
	let mut v95: u32;
	let mut v70: u32;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v200: R<2>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v198: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v211: R<4>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v217: R<4>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v227: u32;
	let mut v235: u32;
	let mut v239: R<4>;
	let mut v244: R<2>;
	let mut v247: R<4>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v257: u32;
	v24 = k;
	v38 = 0u32;
	v49 = (l64(a0)[first(&v24) & 7] as u64);
	v51 = eq64(a0, splat64(v49 as u64));
	v52 = bic_r(v24, v51);
	v53 = (l64(a2)[first(&v24) & 7] as u64);
	v55 = eq64(a2, splat64(v53 as u64));
	v56 = bic_r(v24, v55);
	v57 = orr_r(v52, v56);
	v58 = any(&v57);
	if v58 {
		v63 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v63 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
				v68 = any(&v24);
				if v68 {
					v95 = v63.wrapping_add(1u32);
					if v68 {
						if ((v95 < 34u32)) {
							v63 = v95;
							continue 'l3;
						} else {
							v70 = v95;
							break 'b8;
						}
					} else {
						v70 = v95;
						break 'b8;
					}
				} else {
					v70 = v63;
					break 'b8;
				}
			}
			'b13: {
				v71 = add64(a2, splat64(4u64 as u64));
				v73 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
				sta_u32(v71, v24, v73);
				sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
				sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
				v79 = add64(a2, splat64(92u64 as u64));
				v81 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
				sta_u32(v79, v24, v81);
				v83 = add64(a2, splat64(100u64 as u64));
				v85 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
				sta_u32(v83, v24, add_r(v85, splat(1u32 as u32)));
				v89 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
				v90 = ceq_r(v89, splat(1414548820u32 as u32));
				v91 = v90;
				v92 = and_r(v24, v91);
				v93 = any(&v92);
				if v93 {
					v104 = lda_u32(add64(a0, splat64(4u64 as u64)), v92);
					v106 = bsl_r(v92, ceq_r(v104, splat(927092801u32 as u32)), v90);
					v109 = v106;
					break 'b13;
				} else {
					v109 = v90;
					break 'b13;
				}
			}
			'b16: {
				v110 = v109;
				v111 = and_r(v24, v110);
				v112 = bic_r(v24, v110);
				v113 = any(&v111);
				if v113 {
					v115 = add64(a0, splat64(60u64 as u64));
					v116 = lda_u32(v115, v111);
					v117 = ceq_r(v116, splat(1u32 as u32));
					sta_u32(add64(a2, splat64(12u64 as u64)), v111, splat(17u32 as u32));
					v120 = add64(a2, splat64(20u64 as u64));
					v122 = lda_u32(add64(a0, splat64(32u64 as u64)), v111);
					sta_u32(v120, v111, v122);
					v124 = add64(a2, splat64(24u64 as u64));
					v126 = lda_u32(add64(a0, splat64(36u64 as u64)), v111);
					sta_u32(v124, v111, v126);
					v128 = add64(a2, splat64(28u64 as u64));
					v130 = lda_u32(add64(a0, splat64(56u64 as u64)), v111);
					sta_u32(v128, v111, v130);
					v132 = add64(a2, splat64(32u64 as u64));
					v133 = lda_u32(v115, v111);
					sta_u32(v132, v111, v133);
					v135 = add64(a2, splat64(36u64 as u64));
					v137 = lda_u32(add64(a0, splat64(64u64 as u64)), v111);
					sta_u32(v135, v111, v137);
					v139 = add64(a2, splat64(40u64 as u64));
					v140 = v117;
					v141 = bic_r(v111, v140);
					sta_u32(v139, v111, bsl_r(v141, splat(15u32 as u32), splat(12u32 as u32)));
					v144 = add64(a2, splat64(44u64 as u64));
					sta_u32(v144, v111, bsl_r(v141, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
					v147 = add64(a2, splat64(96u64 as u64));
					v149 = lda_u32(add64(a0, splat64(40u64 as u64)), v111);
					sta_u32(v147, v111, v149);
					v152 = lda_u32(add64(a0, splat64(48u64 as u64)), v111);
					v153 = bsl_r(v111, v152, splat(v70 as u32));
					v156 = v153;
					break 'b16;
				} else {
					v156 = splat(v70 as u32);
					break 'b16;
				}
			}
			'b21: {
				v157 = any(&v112);
				if v157 {
					'b23: {
						v160 = lda_u8(add64(a0, splat64(36u64 as u64)), v112);
						v161 = v160;
						v163 = lda_u8(add64(a0, splat64(37u64 as u64)), v112);
						v164 = v163;
						v166 = lda_u8(add64(a0, splat64(38u64 as u64)), v112);
						v167 = v166;
						v169 = orr_r(v161, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v164.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
						v171 = orr_r(v169, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v167.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v173 = lda_u8(add64(a0, splat64(10u64 as u64)), v112);
						v176 = orr_r(v171, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v173.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
						if v157 {
							(v188, v189) = (0u32, v176);
							'l22: loop {
								v193 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v188) as u64)) as u64)), v112);
								v194 = v193;
								v196 = 16u32.wrapping_add(4u32.wrapping_mul(v188));
								v198 = orr_r(v189, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((v196 as u32) % 32) as i32))))));
								if v157 {
									v227 = v188.wrapping_add(1u32);
									if v157 {
										if ((v227 < 4u32)) {
											(v188, v189) = (v227, v198);
											continue 'l22;
										} else {
											v200 = v198;
											break 'b23;
										}
									} else {
										v200 = v198;
										break 'b23;
									}
								} else {
									v200 = v198;
									break 'b23;
								}
							}
						} else {
							v200 = v176;
							break 'b23;
						}
					}
					'b34: {
						sta_u32(add64(a2, splat64(12u64 as u64)), v112, splat(16u32 as u32));
						sta_u32(add64(a2, splat64(16u64 as u64)), v112, v200);
						v205 = add64(a2, splat64(20u64 as u64));
						v207 = lda_u32(add64(a0, splat64(44u64 as u64)), v112);
						sta_u32(v205, v112, v207);
						sta_u32(add64(a2, splat64(24u64 as u64)), v112, splat(1u32 as u32));
						v211 = add64(a2, splat64(28u64 as u64));
						v212 = add_r(splat(1u32 as u32), v161);
						sta_u32(v211, v112, v212);
						v214 = add64(a2, splat64(32u64 as u64));
						v215 = add_r(v212, v164);
						sta_u32(v214, v112, v215);
						v217 = add64(a2, splat64(36u64 as u64));
						sta_u32(v217, v112, add_r(v215, v167));
						v220 = add64(a2, splat64(40u64 as u64));
						v222 = lda_u32(add64(a0, splat64(40u64 as u64)), v112);
						sta_u32(v220, v112, v222);
						if v157 {
							v235 = 0u32;
							'l33: loop {
								v239 = add64(a2, splat64((((11u32.wrapping_add(v235) as u64)).wrapping_mul(4u64)) as u64));
								v244 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v235)) as u64)) as u64)), v112);
								sta_u32(v239, v112, v244);
								if v157 {
									v257 = v235.wrapping_add(1u32);
									if v157 {
										if ((v257 < 8u32)) {
											v235 = v257;
											continue 'l33;
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
						} else {
							break 'b34;
						}
					}
					v247 = add64(a2, splat64(96u64 as u64));
					v249 = lda_u32(add64(a0, splat64(80u64 as u64)), v112);
					sta_u32(v247, v112, v249);
					v252 = lda_u32(add64(a0, splat64(84u64 as u64)), v112);
					v253 = bsl_r(v112, v252, v156);
					v179 = v253;
					break 'b21;
				} else {
					v179 = v156;
					break 'b21;
				}
			}
			'b30: {
				v180 = add64(a2, splat64(120u64 as u64));
				v183 = lt64(cat_w(v179, R([vdupq_n_u32(0); 2])), a1);
				v184 = and_r(v24, v183);
				v185 = bic_r(v24, v183);
				v186 = any(&v184);
				if v186 {
					v267 = mul_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v179, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
					v270 = v267;
					break 'b30;
				} else {
					v270 = splat(v38 as u32);
					break 'b30;
				}
			}
			sta_u32(v180, v24, bsl_r(v185, splat(0u32 as u32), v270));
			return ;
		}
	} else {
		i22c0f9e27b90a8d2(cx, fp.wrapping_add(0), v24[0], v24[1], v49, a1[0], a1[1], a1[2], a1[3], v53);
		return ;
	}
}

/// `k0_walk`, called.
pub(super) unsafe extern "C" fn i588d219f88f73bec(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v177: R<4>;
	let mut v679: u64;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v300: bool;
	let mut v676: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v327: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v387: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v420: R<4>;
	let mut v422: R<4>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v610: R<4>;
	let mut v611: R<4>;
	let mut v612: i64;
	let mut v614: R<4>;
	let mut v615: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v619: R<2>;
	let mut v620: u32;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: bool;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v473: bool;
	let mut v629: u32;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v630: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v488: i64;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: bool;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v593: R<4>;
	let mut v594: R<4>;
	let mut v595: i64;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v532: R<4>;
	let mut v533: R<4>;
	let mut v534: i64;
	let mut v536: R<4>;
	let mut v537: R<4>;
	let mut v646: R<4>;
	let mut v647: i64;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v541: R<2>;
	let mut v542: u32;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v660: R<2>;
	let mut v661: bool;
	let mut v663: u32;
	let mut v551: u32;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v568: R<4>;
	let mut v569: i64;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v585: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v53 = i2a9c7b9de0fdf2ee(cx, fp.wrapping_add(6144), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
		v54 = v53;
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = i75f2f44b6e6c0fb6(cx, fp.wrapping_add(6144), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3]);
			(v61, v62) = (v55, v58);
			break 'b3;
		} else {
			(v61, v62) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v63 = bic_r(v1, v61);
		v64 = any(&v63);
		if v64 {
			'b9: {
				v66 = ic231d6186f88113f(cx, fp.wrapping_add(7168), v63[0], v63[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
				v69 = cne_r(and_r(v66, splat(65535u32 as u32)), splat(21u32 as u32));
				v70 = and_r(v63, v69);
				v71 = any(&v70);
				if v71 {
					sta_u32(a3, v70, a2);
					v77 = bsl_r(v70, splat(4u32 as u32), v62);
					v78 = orr_r(v61, v70);
					(v81, v82) = (v78, v77);
					break 'b9;
				} else {
					(v81, v82) = (v61, v62);
					break 'b9;
				}
			}
			v83 = bic_r(v63, v81);
			v84 = any(&v83);
			if v84 {
				v86 = add64(a0, splat64(8u64 as u64));
				v87 = lda_u64(v86, v83);
				v88 = add64(a0, splat64(40u64 as u64));
				v89 = lda_u64(v86, v83);
				v90 = i5db9f4b6995eecd3(cx, fp.wrapping_add(7168), v83[0], v83[1], v87[0], v87[1], v87[2], v87[3], v88[0], v88[1], v88[2], v88[3], v89[0], v89[1], v89[2], v89[3], a2[0], a2[1]);
				(v93, v94, v95, v96) = (v83, v90, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v97 = any(&v93);
						if v97 {
							v107 = cne_r(v94, splat(4294967295u32 as u32));
							v108 = and_r(v93, v107);
							v109 = any(&v108);
							if v109 {
								v112 = ic231d6186f88113f(cx, fp.wrapping_add(7168), v108[0], v108[1], a0[0], a0[1], a0[2], a0[3], v94[0], v94[1]);
								v117 = ceq_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v112, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v118 = and_r(v108, v117);
								v120 = ceq_r(v95, splat(0u32 as u32));
								v121 = bic_r(v118, v120);
								v123 = bsl_r(v118, bsl_r(v121, v96, v94), v96);
								v125 = bsl_r(v118, add_r(v95, splat(1u32 as u32)), v95);
								v126 = bic_r(v108, v81);
								v127 = any(&v126);
								if v127 {
									v130 = i601cae7fbd43a14d(cx, fp.wrapping_add(6144), v126[0], v126[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v94[0], v94[1]);
									(v93, v94, v95, v96) = (v126, v130, v125, v123);
									continue 'l12;
								} else {
									(v99, v100) = (v125, v123);
									break 'b17;
								}
							} else {
								(v99, v100) = (v95, v96);
								break 'b17;
							}
						} else {
							(v99, v100) = (v95, v96);
							break 'b17;
						}
					}
					'b22: {
						v102 = cne_r(v99, splat(1u32 as u32));
						v103 = and_r(v83, v102);
						v104 = any(&v103);
						if v104 {
							sta_u32(a3, v103, a2);
							v134 = bsl_r(v103, splat(5u32 as u32), v82);
							v135 = orr_r(v81, v103);
							(v138, v139) = (v135, v134);
							break 'b22;
						} else {
							(v138, v139) = (v81, v82);
							break 'b22;
						}
					}
					v140 = bic_r(v83, v138);
					v141 = any(&v140);
					if v141 {
						'b27: {
							v143 = ib174144173c515d7(cx, fp.wrapping_add(6144), v140[0], v140[1], a0[0], a0[1], a0[2], a0[3], v100[0], v100[1], 29u32);
							v145 = cne_r(v143, splat(4294967295u32 as u32));
							v146 = and_r(v140, v145);
							v147 = any(&v146);
							if v147 {
								sta_u32(a3, v146, v100);
								v151 = bsl_r(v146, splat(6u32 as u32), v139);
								v152 = orr_r(v138, v146);
								(v155, v156) = (v152, v151);
								break 'b27;
							} else {
								(v155, v156) = (v138, v139);
								break 'b27;
							}
						}
						v157 = bic_r(v140, v155);
						v158 = any(&v157);
						if v158 {
							'b32: {
								v160 = ib174144173c515d7(cx, fp.wrapping_add(6144), v157[0], v157[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], 28u32);
								v162 = cne_r(v160, splat(4294967295u32 as u32));
								v163 = and_r(v157, v162);
								v164 = any(&v163);
								if v164 {
									sta_u32(a3, v163, a2);
									v168 = bsl_r(v163, splat(7u32 as u32), v156);
									v169 = orr_r(v155, v163);
									(v172, v173) = (v169, v168);
									break 'b32;
								} else {
									(v172, v173) = (v155, v156);
									break 'b32;
								}
							}
							v174 = bic_r(v157, v172);
							v175 = any(&v174);
							if v175 {
								v177 = fla((fp as u64).wrapping_add(1792), 4);
								v679 = (fp as u64).wrapping_add(1792);
								v178 = id73f88cb703fd83e(cx, fp.wrapping_add(6144), v174[0], v174[1], a0[0], a0[1], a0[2], a0[3], v100[0], v100[1], v679, a3[0], a3[1], a3[2], a3[3]);
								v180 = cne_r(v178, splat(4294967295u32 as u32));
								v181 = and_r(v174, v180);
								v182 = bsl_r(v181, v178, v173);
								v183 = orr_r(v172, v181);
								v184 = bic_r(v174, v183);
								v185 = any(&v184);
								if v185 {
									'b39: {
										v188 = add64(a0, splat64(176u64 as u64));
										v189 = lda_u64(v188, v184);
										v190 = cat_w(a2, R([vdupq_n_u32(0); 2]));
										v191 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
										{ let c0: R<4> = splat64((0i64 as i64) as u64); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); i851b5987356bf41d(cx, fp.wrapping_add(6144), v184[0], v184[1], a1[0], a1[1], a1[2], a1[3], 0u32, v189[0], v189[1], v189[2], v189[3], v190[0], v190[1], v190[2], v190[3], v191[0], v191[1], v191[2], v191[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
										v193 = ib174144173c515d7(cx, fp.wrapping_add(6144), v184[0], v184[1], a0[0], a0[1], a0[2], a0[3], v100[0], v100[1], 30u32);
										v195 = cne_r(v193, splat(4294967295u32 as u32));
										v196 = and_r(v184, v195);
										v197 = any(&v196);
										if v197 {
											v200 = { let c0: R<2> = splat((-1i64 as i32) as u32); id9e40f57cf7b57c2(cx, fp.wrapping_add(6144), v196[0], v196[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], c0[0], c0[1], v193[0], v193[1], a3[0], a3[1], a3[2], a3[3]) };
											v202 = cne_r(v200, splat(4294967295u32 as u32));
											v203 = and_r(v196, v202);
											v204 = bsl_r(v203, v200, v182);
											v205 = orr_r(v183, v203);
											(v208, v209) = (v205, v204);
											break 'b39;
										} else {
											(v208, v209) = (v183, v182);
											break 'b39;
										}
									}
									v210 = bic_r(v184, v208);
									v211 = any(&v210);
									if v211 {
										v213 = ib174144173c515d7(cx, fp.wrapping_add(6144), v210[0], v210[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], 27u32);
										v215 = ceq_r(v213, splat(4294967295u32 as u32));
										v216 = and_r(v210, v215);
										v217 = bsl_r(v216, splat(4294967295u32 as u32), v209);
										v218 = orr_r(v208, v216);
										v219 = bic_r(v210, v218);
										v220 = any(&v219);
										if v220 {
											'b46: {
												v223 = ic231d6186f88113f(cx, fp.wrapping_add(7168), v219[0], v219[1], a0[0], a0[1], a0[2], a0[3], v213[0], v213[1]);
												v226 = cne_r(and_r(v223, splat(65535u32 as u32)), splat(23u32 as u32));
												v227 = and_r(v219, v226);
												v228 = any(&v227);
												if v228 {
													sta_u32(a3, v227, v213);
													v232 = bsl_r(v227, splat(8u32 as u32), v217);
													v233 = orr_r(v218, v227);
													(v236, v237) = (v233, v232);
													break 'b46;
												} else {
													(v236, v237) = (v218, v217);
													break 'b46;
												}
											}
											v238 = bic_r(v219, v236);
											v239 = any(&v238);
											if v239 {
												v241 = lda_u64(v86, v238);
												v242 = lda_u64(v86, v238);
												v243 = i5db9f4b6995eecd3(cx, fp.wrapping_add(7168), v238[0], v238[1], v241[0], v241[1], v241[2], v241[3], v88[0], v88[1], v88[2], v88[3], v242[0], v242[1], v242[2], v242[3], v213[0], v213[1]);
												(v246, v247, v248, v249, v250) = (v238, v243, v236, splat((0i64 as i32) as u32), v237);
												'l49: loop {
													'b54: {
														v251 = any(&v246);
														if v251 {
															v259 = cne_r(v247, splat(4294967295u32 as u32));
															v260 = and_r(v246, v259);
															v261 = any(&v260);
															if v261 {
																'b59: {
																	v264 = i0ca36d1de0bd4156(cx, fp.wrapping_add(6144), v260[0], v260[1], a0[0], a0[1], a0[2], a0[3], v247[0], v247[1]);
																	v266 = ceq_r(v264, R([vdupq_n_u32(0); 2]));
																	v267 = and_r(v260, v266);
																	v268 = bic_r(v260, v267);
																	v269 = bic_r(v268, v248);
																	v270 = any(&v269);
																	if v270 {
																		'b60: {
																			v273 = ic231d6186f88113f(cx, fp.wrapping_add(7168), v269[0], v269[1], a0[0], a0[1], a0[2], a0[3], v247[0], v247[1]);
																			v274 = and_r(v273, splat(65535u32 as u32));
																			v276 = ceq_r(v274, splat(25u32 as u32));
																			v277 = and_r(v269, v276);
																			v278 = bic_r(v269, v276);
																			v279 = any(&v277);
																			if v279 {
																				v289 = lda_u64(add64(a0, splat64(184u64 as u64)), v277);
																				v290 = ibb4433bdbbb96cff(cx, fp.wrapping_add(6144), v277[0], v277[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v249[0], v249[1], v289[0], v289[1], v289[2], v289[3], v247[0], v247[1], a3[0], a3[1], a3[2], a3[3]);
																				v292 = cne_r(v290, splat(4294967295u32 as u32));
																				v293 = and_r(v277, v292);
																				v294 = bsl_r(v293, v290, v250);
																				v295 = orr_r(v248, v293);
																				(v298, v299) = (v294, v295);
																				break 'b60;
																			} else {
																				(v298, v299) = (v250, v248);
																				break 'b60;
																			}
																		}
																		'b67: {
																			v300 = any(&v278);
																			if v300 {
																				'b70: {
																					v303 = ceq_r(v274, splat(26u32 as u32));
																					v304 = and_r(v278, v303);
																					v305 = bic_r(v278, v303);
																					v306 = any(&v304);
																					if v306 {
																						'b71: {
																							v318 = ib174144173c515d7(cx, fp.wrapping_add(6144), v304[0], v304[1], a0[0], a0[1], a0[2], a0[3], v247[0], v247[1], 33u32);
																							v320 = ceq_r(v318, splat(4294967295u32 as u32));
																							v321 = and_r(v304, v320);
																							v322 = any(&v321);
																							if v322 {
																								sta_u32(a3, v321, v247);
																								v330 = bsl_r(v321, splat(9u32 as u32), v298);
																								v331 = orr_r(v299, v321);
																								(v334, v335) = (v331, v330);
																								break 'b71;
																							} else {
																								(v334, v335) = (v299, v298);
																								break 'b71;
																							}
																						}
																						v336 = bic_r(v304, v267);
																						v337 = bic_r(v336, v334);
																						v338 = any(&v337);
																						if v338 {
																							'b83: {
																								v340 = ic231d6186f88113f(cx, fp.wrapping_add(7168), v337[0], v337[1], a0[0], a0[1], a0[2], a0[3], v318[0], v318[1]);
																								v343 = cne_r(and_r(v340, splat(65535u32 as u32)), splat(25u32 as u32));
																								v344 = and_r(v337, v343);
																								v345 = any(&v344);
																								if v345 {
																									sta_u32(a3, v344, v318);
																									v349 = bsl_r(v344, splat(10u32 as u32), v335);
																									v350 = orr_r(v334, v344);
																									(v353, v354) = (v350, v349);
																									break 'b83;
																								} else {
																									(v353, v354) = (v334, v335);
																									break 'b83;
																								}
																							}
																							v355 = bic_r(v337, v267);
																							v356 = bic_r(v355, v353);
																							v357 = any(&v356);
																							if v357 {
																								v360 = lda_u64(add64(a0, splat64(192u64 as u64)), v356);
																								v361 = ibb4433bdbbb96cff(cx, fp.wrapping_add(6144), v356[0], v356[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v249[0], v249[1], v360[0], v360[1], v360[2], v360[3], v318[0], v318[1], a3[0], a3[1], a3[2], a3[3]);
																								v363 = cne_r(v361, splat(4294967295u32 as u32));
																								v364 = and_r(v356, v363);
																								v365 = bsl_r(v364, v361, v354);
																								v366 = orr_r(v353, v364);
																								(v325, v326) = (v365, v366);
																								break 'b70;
																							} else {
																								(v325, v326) = (v354, v353);
																								break 'b70;
																							}
																						} else {
																							(v325, v326) = (v335, v334);
																							break 'b70;
																						}
																					} else {
																						(v325, v326) = (v298, v299);
																						break 'b70;
																					}
																				}
																				v327 = any(&v305);
																				if v327 {
																					'b82: {
																						v370 = ceq_r(v274, splat(27u32 as u32));
																						v371 = and_r(v305, v370);
																						v372 = bic_r(v305, v370);
																						v373 = any(&v371);
																						if v373 {
																							'b84: {
																								v376 = ib174144173c515d7(cx, fp.wrapping_add(6144), v371[0], v371[1], a0[0], a0[1], a0[2], a0[3], v247[0], v247[1], 35u32);
																								v378 = ceq_r(v376, splat(4294967295u32 as u32));
																								v379 = and_r(v371, v378);
																								v380 = any(&v379);
																								if v380 {
																									sta_u32(a3, v379, v247);
																									v390 = bsl_r(v379, splat(11u32 as u32), v325);
																									v391 = orr_r(v326, v379);
																									(v394, v395) = (v391, v390);
																									break 'b84;
																								} else {
																									(v394, v395) = (v326, v325);
																									break 'b84;
																								}
																							}
																							v396 = bic_r(v371, v267);
																							v397 = bic_r(v396, v394);
																							v398 = any(&v397);
																							if v398 {
																								'b93: {
																									v400 = ib174144173c515d7(cx, fp.wrapping_add(6144), v397[0], v397[1], a0[0], a0[1], a0[2], a0[3], v247[0], v247[1], 36u32);
																									v402 = ceq_r(v400, splat(4294967295u32 as u32));
																									v403 = bic_r(v397, v402);
																									v404 = any(&v403);
																									if v404 {
																										v407 = ic231d6186f88113f(cx, fp.wrapping_add(7168), v403[0], v403[1], a0[0], a0[1], a0[2], a0[3], v400[0], v400[1]);
																										v409 = bsl_r(v403, and_r(v407, splat(65535u32 as u32)), splat(0u32 as u32));
																										v412 = v409;
																										break 'b93;
																									} else {
																										v412 = splat(0u32 as u32);
																										break 'b93;
																									}
																								}
																								'b96: {
																									v413 = ceq_r(v412, splat(31u32 as u32));
																									v415 = orr_r(v413, ceq_r(v412, splat(32u32 as u32)));
																									v416 = v415;
																									v417 = and_r(v397, v416);
																									v418 = any(&v417);
																									if v418 {
																										v420 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(6144), v417[0], v417[1], a0[0], a0[1], a0[2], a0[3], v376[0], v376[1]);
																										v422 = lda_u64(add64(a0, splat64(216u64 as u64)), v417);
																										v424 = bsl_r(v417, eq64(v420, v422), v415);
																										v427 = v424;
																										break 'b96;
																									} else {
																										v427 = v415;
																										break 'b96;
																									}
																								}
																								'b101: {
																									v428 = v427;
																									v429 = and_r(v397, v428);
																									v430 = any(&v429);
																									if v430 {
																										'b102: {
																											v432 = ib174144173c515d7(cx, fp.wrapping_add(6144), v429[0], v429[1], a0[0], a0[1], a0[2], a0[3], v247[0], v247[1], 34u32);
																											v434 = ceq_r(v432, splat(4294967295u32 as u32));
																											v435 = and_r(v429, v434);
																											v436 = any(&v435);
																											if v436 {
																												sta_u32(a3, v435, v247);
																												v448 = bsl_r(v435, splat(12u32 as u32), v395);
																												v449 = orr_r(v394, v435);
																												(v452, v453) = (v449, v448);
																												break 'b102;
																											} else {
																												(v452, v453) = (v394, v395);
																												break 'b102;
																											}
																										}
																										v454 = bic_r(v429, v267);
																										v455 = bic_r(v454, v452);
																										v456 = any(&v455);
																										if v456 {
																											'b114: {
																												v458 = v413;
																												v459 = and_r(v455, v458);
																												v460 = bic_r(v455, v458);
																												v461 = any(&v459);
																												if v461 {
																													'b117: {
																														v464 = ib174144173c515d7(cx, fp.wrapping_add(6144), v459[0], v459[1], a0[0], a0[1], a0[2], a0[3], v400[0], v400[1], 39u32);
																														v466 = ceq_r(v464, splat(4294967295u32 as u32));
																														v467 = and_r(v459, v466);
																														v468 = any(&v467);
																														if v468 {
																															sta_u32(a3, v467, v400);
																															v476 = bsl_r(v467, splat(16u32 as u32), v453);
																															v477 = orr_r(v452, v467);
																															(v480, v481) = (v477, v476);
																															break 'b117;
																														} else {
																															(v480, v481) = (v452, v453);
																															break 'b117;
																														}
																													}
																													v482 = bic_r(v459, v267);
																													v483 = bic_r(v482, v480);
																													v484 = any(&v483);
																													if v484 {
																														v486 = lda_u64(v188, v483);
																														v487 = sx64(v249);
																														v488 = ((-1i64 as i32) as i64);
																														v490 = lda_u64(add64(a0, splat64(208u64 as u64)), v483);
																														v491 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(6144), v483[0], v483[1], a0[0], a0[1], a0[2], a0[3], v464[0], v464[1]);
																														{ let c0: R<4> = splat64(v488 as u64); i851b5987356bf41d(cx, fp.wrapping_add(6144), v483[0], v483[1], a1[0], a1[1], a1[2], a1[3], 1u32, v486[0], v486[1], v486[2], v486[3], v190[0], v190[1], v190[2], v190[3], v487[0], v487[1], v487[2], v487[3], c0[0], c0[1], c0[2], c0[3], v490[0], v490[1], v490[2], v490[3], v491[0], v491[1], v491[2], v491[3]) };
																														v493 = ib174144173c515d7(cx, fp.wrapping_add(6144), v483[0], v483[1], a0[0], a0[1], a0[2], a0[3], v400[0], v400[1], 30u32);
																														v495 = cne_r(v493, splat(4294967295u32 as u32));
																														v496 = and_r(v483, v495);
																														v497 = any(&v496);
																														if v497 {
																															v500 = id9e40f57cf7b57c2(cx, fp.wrapping_add(6144), v496[0], v496[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v249[0], v249[1], v493[0], v493[1], a3[0], a3[1], a3[2], a3[3]);
																															v502 = cne_r(v500, splat(4294967295u32 as u32));
																															v503 = and_r(v496, v502);
																															v504 = bsl_r(v503, v500, v481);
																															v505 = orr_r(v480, v503);
																															(v471, v472) = (v504, v505);
																															break 'b114;
																														} else {
																															(v471, v472) = (v481, v480);
																															break 'b114;
																														}
																													} else {
																														(v471, v472) = (v481, v480);
																														break 'b114;
																													}
																												} else {
																													(v471, v472) = (v453, v452);
																													break 'b114;
																												}
																											}
																											'b125: {
																												v473 = any(&v460);
																												if v473 {
																													'b130: {
																														v508 = ib174144173c515d7(cx, fp.wrapping_add(6144), v460[0], v460[1], a0[0], a0[1], a0[2], a0[3], v400[0], v400[1], 35u32);
																														v510 = ceq_r(v508, splat(4294967295u32 as u32));
																														v511 = and_r(v460, v510);
																														v512 = any(&v511);
																														if v512 {
																															sta_u32(a3, v511, v400);
																															v522 = bsl_r(v511, splat(17u32 as u32), v471);
																															v523 = orr_r(v472, v511);
																															(v526, v527) = (v523, v522);
																															break 'b130;
																														} else {
																															(v526, v527) = (v472, v471);
																															break 'b130;
																														}
																													}
																													v528 = bic_r(v460, v267);
																													v529 = bic_r(v528, v526);
																													v530 = any(&v529);
																													if v530 {
																														v532 = lda_u64(v188, v529);
																														v533 = sx64(v249);
																														v534 = ((-1i64 as i32) as i64);
																														v536 = lda_u64(add64(a0, splat64(208u64 as u64)), v529);
																														v537 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(6144), v529[0], v529[1], a0[0], a0[1], a0[2], a0[3], v508[0], v508[1]);
																														{ let c0: R<4> = splat64(v534 as u64); i851b5987356bf41d(cx, fp.wrapping_add(6144), v529[0], v529[1], a1[0], a1[1], a1[2], a1[3], 1u32, v532[0], v532[1], v532[2], v532[3], v190[0], v190[1], v190[2], v190[3], v533[0], v533[1], v533[2], v533[3], c0[0], c0[1], c0[2], c0[3], v536[0], v536[1], v536[2], v536[3], v537[0], v537[1], v537[2], v537[3]) };
																														if v530 {
																															(v541, v542, v543, v544) = (v529, 0u32, v527, v526);
																															'l141: loop {
																																'b148: {
																																	if ((v542 == 0u32)) {
																																		v551 = 34u32;
																																		break 'b148;
																																	} else {
																																		v551 = 36u32;
																																		break 'b148;
																																	}
																																}
																																'b153: {
																																	v552 = ib174144173c515d7(cx, fp.wrapping_add(6144), v541[0], v541[1], a0[0], a0[1], a0[2], a0[3], v400[0], v400[1], v551);
																																	v554 = ceq_r(v552, splat(4294967295u32 as u32));
																																	v555 = and_r(v541, v554);
																																	v556 = any(&v555);
																																	if v556 {
																																		sta_u32(a3, v555, v400);
																																		v559 = bsl_r(v555, splat(18u32 as u32), v543);
																																		v560 = orr_r(v544, v555);
																																		(v563, v564) = (v560, v559);
																																		break 'b153;
																																	} else {
																																		(v563, v564) = (v544, v543);
																																		break 'b153;
																																	}
																																}
																																'b156: {
																																	v565 = bic_r(v541, v563);
																																	v566 = any(&v565);
																																	if v566 {
																																		v568 = lda_u64(v188, v565);
																																		v569 = (v542 as i64);
																																		{ let c0: R<4> = splat64(v534 as u64); let c1: R<4> = splat64(v569 as u64); let c2: R<4> = cat_w(v552, R([vdupq_n_u32(0); 2])); i851b5987356bf41d(cx, fp.wrapping_add(6144), v565[0], v565[1], a1[0], a1[1], a1[2], a1[3], 2u32, v568[0], v568[1], v568[2], v568[3], v190[0], v190[1], v190[2], v190[3], v533[0], v533[1], v533[2], v533[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
																																		v572 = ic7d5b3f08d8780ef(cx, fp.wrapping_add(6144), v565[0], v565[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v552[0], v552[1], a3[0], a3[1], a3[2], a3[3]);
																																		v574 = cne_r(v572, splat(4294967295u32 as u32));
																																		v575 = and_r(v565, v574);
																																		v576 = bsl_r(v575, v572, v564);
																																		v577 = orr_r(v563, v575);
																																		(v580, v581) = (v577, v576);
																																		break 'b156;
																																	} else {
																																		(v580, v581) = (v563, v564);
																																		break 'b156;
																																	}
																																}
																																v582 = bic_r(v541, v580);
																																v583 = any(&v582);
																																if v583 {
																																	v585 = v542.wrapping_add(1u32);
																																	if v583 {
																																		if ((v585 < 2u32)) {
																																			(v541, v542, v543, v544) = (v582, v585, v581, v580);
																																			continue 'l141;
																																		} else {
																																			(v515, v516) = (v580, v581);
																																			break 'b125;
																																		}
																																	} else {
																																		(v515, v516) = (v580, v581);
																																		break 'b125;
																																	}
																																} else {
																																	(v515, v516) = (v580, v581);
																																	break 'b125;
																																}
																															}
																														} else {
																															(v515, v516) = (v526, v527);
																															break 'b125;
																														}
																													} else {
																														(v515, v516) = (v526, v527);
																														break 'b125;
																													}
																												} else {
																													(v515, v516) = (v472, v471);
																													break 'b125;
																												}
																											}
																											v517 = bic_r(v455, v267);
																											v518 = bic_r(v517, v515);
																											v519 = any(&v518);
																											if v519 {
																												v593 = lda_u64(v188, v518);
																												v594 = sx64(v249);
																												v595 = ((-1i64 as i32) as i64);
																												{ let c0: R<4> = splat64(v595 as u64); let c1: R<4> = splat64(v595 as u64); let c2: R<4> = cat_w(v432, R([vdupq_n_u32(0); 2])); i851b5987356bf41d(cx, fp.wrapping_add(6144), v518[0], v518[1], a1[0], a1[1], a1[2], a1[3], 2u32, v593[0], v593[1], v593[2], v593[3], v190[0], v190[1], v190[2], v190[3], v594[0], v594[1], v594[2], v594[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
																												v598 = ic7d5b3f08d8780ef(cx, fp.wrapping_add(6144), v518[0], v518[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v432[0], v432[1], a3[0], a3[1], a3[2], a3[3]);
																												v600 = cne_r(v598, splat(4294967295u32 as u32));
																												v601 = and_r(v518, v600);
																												v602 = bsl_r(v601, v598, v516);
																												v603 = orr_r(v515, v601);
																												v604 = bic_r(v518, v603);
																												v606 = bsl_r(v604, add_r(v249, splat((1i64 as i32) as u32)), v249);
																												v607 = orr_r(v267, v604);
																												(v439, v440, v441, v442) = (v607, v603, v606, v602);
																												break 'b101;
																											} else {
																												(v439, v440, v441, v442) = (v267, v515, v249, v516);
																												break 'b101;
																											}
																										} else {
																											(v439, v440, v441, v442) = (v267, v452, v249, v453);
																											break 'b101;
																										}
																									} else {
																										(v439, v440, v441, v442) = (v267, v394, v249, v395);
																										break 'b101;
																									}
																								}
																								v443 = bic_r(v397, v439);
																								v444 = bic_r(v443, v440);
																								v445 = any(&v444);
																								if v445 {
																									v610 = lda_u64(v188, v444);
																									v611 = sx64(v441);
																									v612 = ((-1i64 as i32) as i64);
																									v614 = lda_u64(add64(a0, splat64(200u64 as u64)), v444);
																									v615 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(6144), v444[0], v444[1], a0[0], a0[1], a0[2], a0[3], v376[0], v376[1]);
																									{ let c0: R<4> = splat64(v612 as u64); i851b5987356bf41d(cx, fp.wrapping_add(6144), v444[0], v444[1], a1[0], a1[1], a1[2], a1[3], 1u32, v610[0], v610[1], v610[2], v610[3], v190[0], v190[1], v190[2], v190[3], v611[0], v611[1], v611[2], v611[3], c0[0], c0[1], c0[2], c0[3], v614[0], v614[1], v614[2], v614[3], v615[0], v615[1], v615[2], v615[3]) };
																									if v445 {
																										(v619, v620, v621, v622) = (v444, 0u32, v442, v440);
																										'l111: loop {
																											'b120: {
																												if ((v620 == 0u32)) {
																													v629 = 34u32;
																													break 'b120;
																												} else {
																													v629 = 36u32;
																													break 'b120;
																												}
																											}
																											'b133: {
																												v630 = ib174144173c515d7(cx, fp.wrapping_add(6144), v619[0], v619[1], a0[0], a0[1], a0[2], a0[3], v247[0], v247[1], v629);
																												v632 = ceq_r(v630, splat(4294967295u32 as u32));
																												v633 = and_r(v619, v632);
																												v634 = any(&v633);
																												if v634 {
																													sta_u32(a3, v633, v247);
																													v637 = bsl_r(v633, splat(12u32 as u32), v621);
																													v638 = orr_r(v622, v633);
																													(v641, v642) = (v638, v637);
																													break 'b133;
																												} else {
																													(v641, v642) = (v622, v621);
																													break 'b133;
																												}
																											}
																											'b140: {
																												v643 = bic_r(v619, v641);
																												v644 = any(&v643);
																												if v644 {
																													v646 = lda_u64(v188, v643);
																													v647 = (v620 as i64);
																													{ let c0: R<4> = splat64(v612 as u64); let c1: R<4> = splat64(v647 as u64); let c2: R<4> = cat_w(v630, R([vdupq_n_u32(0); 2])); i851b5987356bf41d(cx, fp.wrapping_add(6144), v643[0], v643[1], a1[0], a1[1], a1[2], a1[3], 2u32, v646[0], v646[1], v646[2], v646[3], v190[0], v190[1], v190[2], v190[3], v611[0], v611[1], v611[2], v611[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
																													v650 = ic7d5b3f08d8780ef(cx, fp.wrapping_add(6144), v643[0], v643[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v630[0], v630[1], a3[0], a3[1], a3[2], a3[3]);
																													v652 = cne_r(v650, splat(4294967295u32 as u32));
																													v653 = and_r(v643, v652);
																													v654 = bsl_r(v653, v650, v642);
																													v655 = orr_r(v641, v653);
																													(v658, v659) = (v655, v654);
																													break 'b140;
																												} else {
																													(v658, v659) = (v641, v642);
																													break 'b140;
																												}
																											}
																											v660 = bic_r(v619, v658);
																											v661 = any(&v660);
																											if v661 {
																												v663 = v620.wrapping_add(1u32);
																												if v661 {
																													if ((v663 < 2u32)) {
																														(v619, v620, v621, v622) = (v660, v663, v659, v658);
																														continue 'l111;
																													} else {
																														(v383, v384, v385, v386) = (v439, v659, v658, v441);
																														break 'b82;
																													}
																												} else {
																													(v383, v384, v385, v386) = (v439, v659, v658, v441);
																													break 'b82;
																												}
																											} else {
																												(v383, v384, v385, v386) = (v439, v659, v658, v441);
																												break 'b82;
																											}
																										}
																									} else {
																										(v383, v384, v385, v386) = (v439, v442, v440, v441);
																										break 'b82;
																									}
																								} else {
																									(v383, v384, v385, v386) = (v439, v442, v440, v441);
																									break 'b82;
																								}
																							} else {
																								(v383, v384, v385, v386) = (v267, v395, v394, v249);
																								break 'b82;
																							}
																						} else {
																							(v383, v384, v385, v386) = (v267, v325, v326, v249);
																							break 'b82;
																						}
																					}
																					v387 = any(&v372);
																					if v387 {
																						sta_u32(a3, v372, v247);
																						v672 = bsl_r(v372, splat(13u32 as u32), v384);
																						v673 = orr_r(v385, v372);
																						(v309, v310, v311, v312) = (v383, v673, v386, v672);
																						break 'b67;
																					} else {
																						(v309, v310, v311, v312) = (v383, v385, v386, v384);
																						break 'b67;
																					}
																				} else {
																					(v309, v310, v311, v312) = (v267, v326, v249, v325);
																					break 'b67;
																				}
																			} else {
																				(v309, v310, v311, v312) = (v267, v299, v249, v298);
																				break 'b67;
																			}
																		}
																		v313 = bic_r(v269, v309);
																		v314 = bic_r(v313, v310);
																		v316 = bsl_r(v314, add_r(v311, splat((1i64 as i32) as u32)), v311);
																		(v282, v283, v284) = (v310, v316, v312);
																		break 'b59;
																	} else {
																		(v282, v283, v284) = (v248, v249, v250);
																		break 'b59;
																	}
																}
																v285 = bic_r(v260, v282);
																v286 = any(&v285);
																if v286 {
																	v676 = i601cae7fbd43a14d(cx, fp.wrapping_add(6144), v285[0], v285[1], a0[0], a0[1], a0[2], a0[3], v213[0], v213[1], v247[0], v247[1]);
																	(v246, v247, v248, v249, v250) = (v285, v676, v282, v283, v284);
																	continue 'l49;
																} else {
																	(v253, v254) = (v282, v284);
																	break 'b54;
																}
															} else {
																(v253, v254) = (v248, v250);
																break 'b54;
															}
														} else {
															(v253, v254) = (v248, v250);
															break 'b54;
														}
													}
													v255 = bic_r(v238, v253);
													v256 = bsl_r(v255, splat(4294967295u32 as u32), v254);
													v74 = v256;
													break 'b8;
												}
											} else {
												v74 = v237;
												break 'b8;
											}
										} else {
											v74 = v217;
											break 'b8;
										}
									} else {
										v74 = v209;
										break 'b8;
									}
								} else {
									v74 = v182;
									break 'b8;
								}
							} else {
								v74 = v173;
								break 'b8;
							}
						} else {
							v74 = v156;
							break 'b8;
						}
					} else {
						v74 = v139;
						break 'b8;
					}
				}
			} else {
				v74 = v82;
				break 'b8;
			}
		} else {
			v74 = v62;
			break 'b8;
		}
	}
	return v74;
}

/// `clif_f16_end_stated`, called.
#[inline]
pub(super) unsafe extern "C" fn i588e9520acaeba39(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: R<4>;
	v0 = k;
	v6 = icbddc31d696761ca(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
	v7 = iedfa80a5cc256582(cx, fp.wrapping_add(3072), v0[0], v0[1], a0, a1, a2, 2u32, a3[0], a3[1]);
	return add_r(v6, (lo::<2, 4>(v7)));
}

/// `made_text`, called.
pub(super) unsafe extern "C" fn i58f4bf2e66b44b00(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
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
			v40 = fla((fp as u64).wrapping_add(4608), 24);
			cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(3840), &v26, 24);
			v42 = fla((fp as u64).wrapping_add(1792), 24);
			cpyb((fp as u64).wrapping_add(1792), (fp as u64).wrapping_add(4608), &v26, 24);
			cpy(l64(a3), at((fp as u64).wrapping_add(1792), iota(0), 24), &v26, 24);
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

