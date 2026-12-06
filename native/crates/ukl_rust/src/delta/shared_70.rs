//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `kill_rank`, called.
pub(super) unsafe extern "C" fn id1062abffa704353(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v49: R<4>;
	let mut v50: u64;
	let mut v52: R<4>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	v1 = k;
	v49 = fla((fp as u64).wrapping_add(0), 4);
	v50 = (fp as u64).wrapping_add(0);
	v52 = add64(v49, splat64(a0.wrapping_sub(v50) as u64));
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = i60d932ee486661d8(cx, fp.wrapping_add(2560), v31[0], v31[1], a0, v17[0], v17[1], a2[0], a2[1]);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `merge_stats`'s chunk of every lane.
pub(super) unsafe fn id10ed08e2bfb3edc(cx: Cx) {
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
	i01290d9860daa3ee(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `fx_own`, called.
pub(super) unsafe extern "C" fn id14236360099ae1f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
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
				v27 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
				v28 = cne_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = and_r(v0, v29);
				v31 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-3))));
				v33 = lda_u32_o(add64(a1, splat64(36u64 as u64)), v30);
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
			v41 = ib8974d375d7bb127(cx, fp.wrapping_add(0), v0[0], v0[1], v10, v14, a2[0], a2[1]);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `clif_f16_size`, called.
pub(super) unsafe extern "C" fn id1a837e201567824(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = i301bcdf0e3fea4dc(cx, fp.wrapping_add(3584), v2[0], v2[1], a0, a1, a2, 0u32, a3);
		if ((((v9 & 1u64)) != 0u64)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v15 = (v9.wrapping_shr(1u64 as u32) as u32);
			if ((v15 < 1u32)) {
				v18 = 1u32;
				break 'b3;
			} else {
				v18 = v15;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `clif_rel_get`, called.
pub(super) unsafe extern "C" fn id1be3d092f62a3b3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: u64;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i4ba71533935a250c(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = 0u64;
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i4ba71533935a250c(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `scan_marked`, called.
pub(super) unsafe extern "C" fn id2158744b179fce2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-1))))));
			v23 = and_r(v19, splat(1));
			v25 = add_r(v22, mul_r(splat(4u32 as u32), v23));
			v28 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v25), 1);
			v30 = ceq_r(v23, splat(1u32 as u32));
			v31 = bic_r(v16, v30);
			v32 = ceq_r(v28, splat(4294967295u32 as u32));
			v33 = and_r(v32, splat(1));
			v39 = bsl_r(v16, cne_r(bsl_r(v31, and_r(orr_r(v32, ceq_r(v28, splat(4294967294u32 as u32))), splat(1)), v33), R([vdupq_n_u32(0); 2])), splat(if true { u32::MAX } else { 0 }));
			v42 = v39;
			break 'b3;
		} else {
			v42 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v42;
}

/// `delta_runs_shape_of`, called.
pub(super) unsafe extern "C" fn id2392b3d14e17849(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `rr_child`, called.
pub(super) unsafe extern "C" fn id23d80b1a9d5d1c8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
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
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ic3b5cf9c009dbba3(cx, fp.wrapping_add(2560), v0[0], v0[1], v12, v13, v14, a1[0], a1[1]);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = ic50c7acb49052b13(cx, fp.wrapping_add(2560), v30[0], v30[1], a0, v18[0], v18[1]);
					v39 = ceq_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = i230c92e817b44367(cx, fp.wrapping_add(1536), v43[0], v43[1], a0, a1[0], a1[1], v18[0], v18[1]);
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

/// `change_rows_header_items_inner`, called.
pub(super) unsafe extern "C" fn id2805bf19e20ca19(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

/// `rl_find`, called.
pub(super) unsafe extern "C" fn id283bf94ed8b0df3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v63: u32;
	'b5: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a1, splat(0u32 as u32));
			v18 = and_r(v1, v17);
			v19 = bic_r(v1, v18);
			v20 = any(&v19);
			if v20 {
				(v28, v29, v30, v31) = (v19, 0u32, splat(4294967295u32 as u32), v18);
				'l6: loop {
					'b11: {
						v32 = any(&v28);
						if v32 {
							v40 = lda_u32(add64(a0, splat64(320u64 as u64)), v28);
							v42 = clt_r(splat(v29 as u32), v40);
							v43 = and_r(v28, v42);
							v44 = any(&v43);
							if v44 {
								v53 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v29).wrapping_add(0u32))) as u64)) as u64)), v43);
								v55 = ceq_r(v53, a1);
								v56 = and_r(v43, v55);
								v57 = bsl_r(v56, splat(v29 as u32), v30);
								v58 = orr_r(v31, v56);
								v59 = bic_r(v43, v58);
								v60 = any(&v59);
								if v60 {
									v63 = v29.wrapping_add(1u32);
									(v28, v29, v30, v31) = (v59, v63, v57, v58);
									continue 'l6;
								} else {
									(v34, v35) = (v58, v57);
									break 'b11;
								}
							} else {
								(v34, v35) = (v31, v30);
								break 'b11;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b11;
						}
					}
					v36 = bic_r(v19, v34);
					v37 = bsl_r(v36, splat(4294967295u32 as u32), v35);
					v24 = v37;
					break 'b5;
				}
			} else {
				v24 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v22 = i05ad92b8f2721b41(cx, fp.wrapping_add(0), v1[0], v1[1], v10, a1[0], a1[1]);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `wave_gate_gate`'s chunk of every lane.
pub(super) unsafe fn id29ec53703d1df4f(cx: Cx) {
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
	i49382b1149f9f1a6(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `clif_rel_group`, called.
pub(super) unsafe extern "C" fn id2c042dcae2647cc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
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
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `change_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn id34e108570e2d136(cx: Cx) {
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
	id2805bf19e20ca19(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_rhead`, called.
pub(super) unsafe extern "C" fn id41b5ec9acbab785(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (fp as u64).wrapping_add(10752);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 56);
				v46 = (fp as u64).wrapping_add(10792);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (fp as u64).wrapping_add(10796);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = i17072d3c1c6b7025(cx, fp.wrapping_add(10752), v40[0], v40[1], v17, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1]);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `wv_run_bucket`, called.
pub(super) unsafe extern "C" fn id420a9eced319ca3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v185: R<4>;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v45: R<2>;
	let mut v50: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v52: R<2>;
	let mut v68: R<2>;
	let mut v69: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v110: bool;
	let mut v99: u32;
	let mut v142: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v112: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v122: R<2>;
	let mut v129: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v170: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v182: u32;
	'b4: {
		v2 = k;
		v185 = fla((fp as u64).wrapping_add(0), 4);
		v186 = (fp as u64).wrapping_add(0);
		v187 = a3.wrapping_sub(v186);
		v188 = add64(v185, splat64(v187 as u64));
		v24 = lda_u64(add64(a0, splat64(216u64 as u64)), v2);
		v26 = lda_u32_o(add64(v24, splat64(360u64 as u64)), v2);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v34 = lda_u64(add64(a0, splat64(224u64 as u64)), v30);
			v35 = add64(a0, splat64(176u64 as u64));
			v36 = lda_u64(v35, v30);
			v37 = i0ef3aa13171e07c3(cx, fp.wrapping_add(12288), v30[0], v30[1], v36[0], v36[1], v36[2], v36[3], a1[0], a1[1]);
			v39 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v26));
			v42 = lda_u32_o(add64(v34, cat_w(v39, R([vdupq_n_u32(0); 2]))), v30);
			(v47, v48, v49) = (v30, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v50 = any(&v47);
					if v50 {
						v60 = clt_r(splat(v48 as u32), v42);
						v63 = and_r(v60, ceq_r(v49, splat(4294967295u32 as u32)));
						v64 = and_r(v47, v63);
						v65 = any(&v64);
						if v65 {
							'b14: {
								v68 = add_r(v39, splat(4u32 as u32));
								v69 = 5u32.wrapping_mul(v48);
								v75 = lda_u32(add64(v34, cat_w(add_r(v68, splat(4u32.wrapping_mul(v69.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 2]))), v64);
								v76 = ceq_r(v75, a2);
								v77 = v76;
								v78 = and_r(v64, v77);
								v79 = any(&v78);
								if v79 {
									v87 = lda_u32(add64(v34, cat_w(add_r(v68, splat(4u32.wrapping_mul(v69.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v78);
									v89 = bsl_r(v78, ceq_r(v87, v37), v76);
									v92 = v89;
									break 'b14;
								} else {
									v92 = v76;
									break 'b14;
								}
							}
							v93 = v92;
							v94 = and_r(v64, v93);
							v95 = bsl_r(v94, splat(v48 as u32), v49);
							v96 = bic_r(v64, v29);
							v97 = any(&v96);
							if v97 {
								v99 = v48.wrapping_add(1u32);
								(v47, v48, v49) = (v96, v99, v95);
								continue 'l3;
							} else {
								v52 = v95;
								break 'b9;
							}
						} else {
							v52 = v49;
							break 'b9;
						}
					} else {
						v52 = v49;
						break 'b9;
					}
				}
				v54 = ceq_r(v52, splat(4294967295u32 as u32));
				v55 = and_r(v30, v54);
				v56 = orr_r(v29, v55);
				v57 = bic_r(v30, v56);
				v58 = any(&v57);
				if v58 {
					v104 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v37.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v107, v108, v109) = (v57, 0u32, v104);
					'l15: loop {
						'b22: {
							v110 = any(&v107);
							if v110 {
								v142 = lda_u64(v35, v107);
								v146 = lda_u32(add64(v142, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
								v148 = clt_r(splat(v108 as u32), v146);
								v149 = and_r(v107, v148);
								v150 = any(&v149);
								if v150 {
									'b25: {
										v156 = cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v37.0[r], vdupq_n_s32(-(((v108 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
										v157 = and_r(v149, v156);
										v158 = any(&v157);
										if v158 {
											v165 = { let c0: R<2> = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v108))) as u32)); i6506dbcb786dcd7d(cx, fp.wrapping_add(12288), v157[0], v157[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1]) };
											v166 = v165;
											v170 = bsl_r(v157, mul_r(eor_r(v109, (lo::<2, 4>(v166))), splat(2246822519u32 as u32)), v109);
											v175 = bsl_r(v157, mul_r(eor_r(v170, (lo::<2, 4>(shr64(v166, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v109);
											v178 = v175;
											break 'b25;
										} else {
											v178 = v109;
											break 'b25;
										}
									}
									v179 = bic_r(v149, v56);
									v180 = any(&v179);
									if v180 {
										v182 = v108.wrapping_add(1u32);
										(v107, v108, v109) = (v179, v182, v178);
										continue 'l15;
									} else {
										v112 = v178;
										break 'b22;
									}
								} else {
									v112 = v109;
									break 'b22;
								}
							} else {
								v112 = v109;
								break 'b22;
							}
						}
						v114 = eor_r(v112, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v115 = add_r(v39, splat(4u32 as u32));
						v116 = mul_r(splat(5u32 as u32), v52);
						v122 = lda_u32_o(add64(v34, cat_w(add_r(v115, mul_r(splat(4u32 as u32), add_r(v116, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v57);
						{ let v = v122; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v187 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v57, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v187 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v129 = lda_u32_o(add64(v34, cat_w(add_r(v115, mul_r(splat(4u32 as u32), add_r(v116, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v57);
						v135 = lda_u32_o(add64(v34, cat_w(add_r(v115, mul_r(splat(4u32 as u32), add_r(v116, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v57);
						v140 = bsl_r(v57, add_r(v129, mul_r(splat(4u32 as u32), and_r(v114, sub_r(v135, splat(1u32 as u32))))), splat(4294967295u32 as u32));
						v45 = v140;
						break 'b4;
					}
				} else {
					v45 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v45 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v45;
}

/// `clif_f17_end_of`, called.
pub(super) unsafe extern "C" fn id45a35fb2f7f0725(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i8599eb3062ef839b(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v22 = i6b198edce0723fe2(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], v21[0], v21[1]);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i59de282018d9dde1(cx, fp.wrapping_add(0), v0[0], v0[1], v5, v9, v14, a3[0], a3[1]);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `wv_doc`, called.
pub(super) unsafe extern "C" fn id46ab2ba3184e9b4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u64, a4: u64) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v31: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v45: u64;
	let mut v51: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v84: u64;
	v1 = k;
	v16 = (fp as u64).wrapping_add(6656);
	v17 = 8u32.wrapping_mul(a2);
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v25 = ie1a04c412fb097b9(cx, fp.wrapping_add(23552), v1[0], v1[1], a0, ((v23 as u32)));
	v31 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v39 = ie1a04c412fb097b9(cx, fp.wrapping_add(23552), v1[0], v1[1], a0, ((v37 as u32)));
	v45 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v51 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v59 = ie1a04c412fb097b9(cx, fp.wrapping_add(23552), v1[0], v1[1], a0, ((v57 as u32)));
	v60 = (fp as u64).wrapping_add(25344);
	(((v60 as u64)) as *mut u64).write_unaligned(v25.wrapping_add(((v31 as u64))));
	v64 = (fp as u64).wrapping_add(25352);
	(((v64 as u64)) as *mut u64).write_unaligned(v39.wrapping_add(((v45 as u64))));
	v68 = (fp as u64).wrapping_add(25360);
	(((v68 as u64)) as *mut u64).write_unaligned(v59);
	v70 = (fp as u64).wrapping_add(25368);
	(((v70 as u64)) as *mut u64).write_unaligned(a3);
	v72 = (fp as u64).wrapping_add(25376);
	(((v72 as u64)) as *mut u64).write_unaligned(0u64);
	v74 = (((v64 as u64)) as *const u64).read_unaligned();
	ife34cebf981b201c(cx, fp.wrapping_add(36864), v1[0], v1[1], v74, v51, v60.wrapping_add(40u64));
	v77 = (fp as u64).wrapping_add(31232);
	core::ptr::copy((v60 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v79 = (fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v16 as u64) as *mut u8, 176);
	v82 = (fp as u64).wrapping_add(6688);
	(((v82 as u64)) as *mut u64).write_unaligned(a4);
	v84 = (fp as u64).wrapping_add(17920);
	core::ptr::copy((v16 as u64) as *const u8, (v84 as u64) as *mut u8, 176);
	return ;
}

/// `enc_raw`, called.
pub(super) unsafe extern "C" fn id52133b6a23a560f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: u32;
	let mut v44: i64;
	let mut v48: i64;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: i64;
	let mut v71: u32;
	let mut v73: i64;
	let mut v83: i64;
	let mut v92: u32;
	let mut v93: i64;
	'b3: {
		v0 = k;
		v20 = (((a1 as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		if ((v20 == 0u32)) {
			v44 = ia4d1afb3664a5458(cx, fp.wrapping_add(13312), v0[0], v0[1], a0, v22.wrapping_add(a2), v24);
			v48 = v44;
			break 'b3;
		} else {
			if ((v20 == 1u32)) {
				v57 = (((v28.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v32.wrapping_add(v26).wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
				v58 = v57.checked_rem(v34).unwrap_or(0);
				v59 = ia67089de23cd3b36(cx, fp.wrapping_add(13312), v0[0], v0[1], v36, v26);
				v60 = ia4d1afb3664a5458(cx, fp.wrapping_add(13312), v0[0], v0[1], a0, v58, v59);
				v48 = v60;
				break 'b3;
			} else {
				if ((v20 == 2u32)) {
					v71 = (((v28.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v32.wrapping_add(v26).wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
					v73 = (v71.checked_rem(v34).unwrap_or(0) as i64);
					v48 = v73;
					break 'b3;
				} else {
					if ((v20 == 3u32)) {
						v83 = (((v28.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v26.wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const i64).read_unaligned();
						v48 = v83;
						break 'b3;
					} else {
						v92 = (((v28.wrapping_add(((v40.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(v34.wrapping_add(1u32)).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
						v93 = (v92 as i64);
						v48 = v93;
						break 'b3;
					}
				}
			}
		}
	}
	return v48;
}

/// `merge_place_items`'s chunk of every lane.
pub(super) unsafe fn id533e280e4a49744(cx: Cx) {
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
	ibfddbc5b198821ab(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `consolidate_segments_items`'s chunk of every lane.
pub(super) unsafe fn id536c65389eac8aa(cx: Cx) {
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
	i1d99fe636bfed0a5(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `k0_index_for`, called.
pub(super) unsafe extern "C" fn id59983f382817166(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `wave_head_count`'s chunk of every lane.
pub(super) unsafe fn id5ae2349f6e73342(cx: Cx) {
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
	i2285f3f764bd9736(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `ic_run_start`, called.
pub(super) unsafe extern "C" fn id5b1fcff769c4248(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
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
				v23 = i729336f92c7873b8(cx, fp.wrapping_add(1536), v7[0], v7[1], a0);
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

/// `sk_atomic_less`, called.
pub(super) unsafe extern "C" fn id5ff5c0f132faba2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v0: R<2>;
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 2]);
	v5 = lda_u32_o(a0, v0);
	(v7, v8, v9) = (v0, v5, v2);
	'l1: loop {
		v10 = any(&v7);
		if v10 {
			v13 = cne_r(v8, splat(0u32 as u32));
			v14 = and_r(v7, v13);
			v15 = any(&v14);
			if v15 {
				v19 = { let a = l64(a0); let xs = words2(v8); let ys = words2(sub_r(v8, splat(1u32 as u32))); let b = bits(&v14); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v21 = ceq_r(v19, v8);
				v22 = and_r(v14, v21);
				v23 = orr_r(v9, v22);
				v24 = bic_r(v14, v23);
				v25 = bsl_r(v24, v19, v8);
				(v7, v8, v9) = (v24, v25, v23);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_next_step`, called.
pub(super) unsafe extern "C" fn id60d3efde5605b31(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v73: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v74: R<2>;
	let mut v93: R<4>;
	let mut v97: R<4>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(180u64 as u64));
			v20 = lda_u32(v19, v2);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v2, v22);
			v24 = bic_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = fla((fp as u64).wrapping_add(8960), 368);
					v32 = lda_u32(v19, v24);
					v33 = fla((fp as u64).wrapping_add(40704), 368);
					v34 = fla((fp as u64).wrapping_add(52480), 368);
					v35 = (l64(a0)[first(&v24) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v24, v37);
					v39 = any(&v38);
					if v39 {
						i9de714c5cdc11f9d(cx, fp.wrapping_add(76288), v24[0], v24[1], a0[0], a0[1], a0[2], a0[3], v32[0], v32[1]);
						v43 = fla((fp as u64).wrapping_add(94208), 368);
						cpyb((fp as u64).wrapping_add(52480), (fp as u64).wrapping_add(94208), &v24, 368);
						break 'b8;
					} else {
						i96dfc4286e812e5a(cx, fp.wrapping_add(76288), v24[0], v24[1], v35, v32[0], v32[1]);
						v47 = fla((fp as u64).wrapping_add(94208), 368);
						cpyb((fp as u64).wrapping_add(52480), (fp as u64).wrapping_add(94208), &v24, 368);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(40704), (fp as u64).wrapping_add(52480), &v24, 368);
				v51 = fla((fp as u64).wrapping_add(41008), 368);
				stj_u32(v24, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(41008)).wrapping_add(j as u64 * 368)) as *mut u8);
				v53 = fla((fp as u64).wrapping_add(40984), 368);
				stj_u64(v24, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40984)).wrapping_add(j as u64 * 368)) as *mut u8);
				v55 = fla((fp as u64).wrapping_add(40968), 368);
				stj_u64(v24, a1, |j| (((fp as u64).wrapping_add(40968)).wrapping_add(j as u64 * 368)) as *mut u8);
				v57 = fla((fp as u64).wrapping_add(40976), 368);
				stj_u64(v24, a2, |j| (((fp as u64).wrapping_add(40976)).wrapping_add(j as u64 * 368)) as *mut u8);
				v59 = fla((fp as u64).wrapping_add(64512), 368);
				cpyb((fp as u64).wrapping_add(64512), (fp as u64).wrapping_add(40704), &v24, 368);
				v61 = fla((fp as u64).wrapping_add(20736), 368);
				cpyb((fp as u64).wrapping_add(20736), (fp as u64).wrapping_add(64512), &v24, 368);
				cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20736), &v24, 368);
				v64 = ieda31b435d16d95e(cx, fp.wrapping_add(33792), v24[0], v24[1], v31[0], v31[1], v31[2], v31[3]);
				(v66, v67, v68, v69, v70) = (v24, v64, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				'l9: loop {
					'b14: {
						v71 = any(&v66);
						if v71 {
							v77 = cne_r(v67, splat(4294967295u32 as u32));
							v78 = and_r(v66, v77);
							v79 = any(&v78);
							if v79 {
								'b17: {
									v82 = lda_u32(v19, v78);
									v83 = ib06a2937320f98ce(cx, fp.wrapping_add(43520), v78[0], v78[1], a0[0], a0[1], a0[2], a0[3], v82[0], v82[1], v67[0], v67[1]);
									v84 = fla((fp as u64).wrapping_add(40192), 80);
									v85 = (l64(a0)[first(&v78) & 7] as u64);
									v87 = eq64(a0, splat64(v85 as u64));
									v88 = bic_r(v78, v87);
									v89 = any(&v88);
									if v89 {
										ib0ec11232fe36986(cx, fp.wrapping_add(43520), v78[0], v78[1], a0[0], a0[1], a0[2], a0[3], v83[0], v83[1]);
										v93 = fla((fp as u64).wrapping_add(52224), 80);
										cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v78, 80);
										break 'b17;
									} else {
										icf939e100a32448a(cx, fp.wrapping_add(43520), v78[0], v78[1], v85, v83[0], v83[1]);
										v97 = fla((fp as u64).wrapping_add(52224), 80);
										cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v78, 80);
										break 'b17;
									}
								}
								'b20: {
									v100 = { let c0: R<2> = splat(2u32 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(43520), v78[0], v78[1], v84[0], v84[1], v84[2], v84[3], v67[0], v67[1], c0[0], c0[1]) };
									v101 = lda_u32(v19, v78);
									v102 = ib06a2937320f98ce(cx, fp.wrapping_add(43520), v78[0], v78[1], a0[0], a0[1], a0[2], a0[3], v101[0], v101[1], v67[0], v67[1]);
									if v89 {
										ib0ec11232fe36986(cx, fp.wrapping_add(43520), v78[0], v78[1], a0[0], a0[1], a0[2], a0[3], v102[0], v102[1]);
										v105 = fla((fp as u64).wrapping_add(52224), 80);
										cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v78, 80);
										break 'b20;
									} else {
										icf939e100a32448a(cx, fp.wrapping_add(43520), v78[0], v78[1], v85, v102[0], v102[1]);
										v109 = fla((fp as u64).wrapping_add(52224), 80);
										cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v78, 80);
										break 'b20;
									}
								}
								'b23: {
									v112 = { let c0: R<2> = splat(3u32 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(43520), v78[0], v78[1], v84[0], v84[1], v84[2], v84[3], v67[0], v67[1], c0[0], c0[1]) };
									v113 = ceq_r(a3, R([vdupq_n_u32(0); 2]));
									v114 = v113;
									v115 = and_r(v78, v114);
									v116 = any(&v115);
									if v116 {
										v118 = lt64s(a4, v100);
										v119 = eq64(a4, v100);
										v124 = bsl_r(v115, ceq_r(orr_r(v118, and_r(v119, lt64s(a5, v112))), R([vdupq_n_u32(0); 2])), v113);
										v127 = v124;
										break 'b23;
									} else {
										v127 = v113;
										break 'b23;
									}
								}
								'b28: {
									v128 = v127;
									v129 = and_r(v78, v128);
									v130 = bic_r(v78, v129);
									v131 = bic_r(v130, v23);
									v132 = any(&v131);
									if v132 {
										'b29: {
											v134 = ceq_r(v68, splat(4294967295u32 as u32));
											v135 = v134;
											v136 = bic_r(v131, v135);
											v137 = any(&v136);
											if v137 {
												v146 = lt64s(v100, v69);
												v147 = eq64(v100, v69);
												v151 = bsl_r(v136, orr_r(v146, and_r(v147, lt64s(v112, v70))), v134);
												v154 = v151;
												break 'b29;
											} else {
												v154 = v134;
												break 'b29;
											}
										}
										v155 = v154;
										v156 = and_r(v131, v155);
										v157 = bsl_r(v156, v67, v68);
										v158 = bsl_w(v156, v100, v69);
										v159 = bsl_w(v156, v112, v70);
										(v140, v141, v142) = (v157, v158, v159);
										break 'b28;
									} else {
										(v140, v141, v142) = (v68, v69, v70);
										break 'b28;
									}
								}
								v143 = bic_r(v78, v23);
								v144 = any(&v143);
								if v144 {
									v161 = ieda31b435d16d95e(cx, fp.wrapping_add(33792), v143[0], v143[1], v31[0], v31[1], v31[2], v31[3]);
									(v66, v67, v68, v69, v70) = (v143, v161, v140, v141, v142);
									continue 'l9;
								} else {
									v73 = v140;
									break 'b14;
								}
							} else {
								v73 = v68;
								break 'b14;
							}
						} else {
							v73 = v68;
							break 'b14;
						}
					}
					v74 = bsl_r(v24, v73, splat(4294967295u32 as u32));
					v29 = v74;
					break 'b5;
				}
			} else {
				v29 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i5dd71bdbfffa5117(cx, fp.wrapping_add(0), v2[0], v2[1], v13, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3]);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `consolidate_passes_items_inner`, called.
pub(super) unsafe extern "C" fn id615b98ee7f9c3e8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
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
								v142 = iefbcec39a14b3c57(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `delta_tab`, called.
pub(super) unsafe extern "C" fn id61a63ee2e419770(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v33: u64;
	v0 = k;
	v25 = (fp as u64).wrapping_add(5632);
	v26 = v25.wrapping_add(8u64);
	v27 = (fp as u64).wrapping_add(11264);
	i0a3fd7402f22a9a1(cx, fp.wrapping_add(22528), v0[0], v0[1]);
	v29 = (fp as u64).wrapping_add(33280);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 168);
	core::ptr::copy((v27 as u64) as *const u8, (v26 as u64) as *mut u8, 168);
	v32 = (fp as u64).wrapping_add(16896);
	v33 = v32.wrapping_add(8u64);
	core::ptr::copy((v26 as u64) as *const u8, (v33 as u64) as *mut u8, 168);
	(((v32.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	return ;
}

/// `unheld_one`, called.
pub(super) unsafe extern "C" fn id625dfc43e4c2df4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v121: R<2>;
	let mut v123: u32;
	let mut v131: u64;
	let mut v124: R<2>;
	let mut v127: R<4>;
	let mut v145: u32;
	'b3: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v21 = i51b96a358c13a205(cx, fp.wrapping_add(18944), v4[0], v4[1], a0, a1, a2[0], a2[1]);
		v22 = cne_r(v21, splat(4294967295u32 as u32));
		v23 = v22;
		v24 = and_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			v27 = fla((fp as u64).wrapping_add(15616), 80);
			icf939e100a32448a(cx, fp.wrapping_add(18944), v24[0], v24[1], a0, v21[0], v21[1]);
			v29 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v24, 80);
			v31 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(a1 as u32); if09c4a24a10b1e3c(cx, fp.wrapping_add(18944), v24[0], v24[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v21[0], v21[1], v27[0], v27[1], v27[2], v27[3], a2[0], a2[1]) };
			v32 = bsl_r(v24, v31, v22);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v22;
			break 'b3;
		}
	}
	'b8: {
		v37 = ceq_r(v35, R([vdupq_n_u32(0); 2]));
		v38 = and_r(v4, v37);
		v39 = bic_r(v4, v38);
		v40 = any(&v39);
		if v40 {
			'b9: {
				v42 = i51b96a358c13a205(cx, fp.wrapping_add(18944), v39[0], v39[1], a0, a1, a2[0], a2[1]);
				v43 = fla((fp as u64).wrapping_add(15616), 80);
				icf939e100a32448a(cx, fp.wrapping_add(18944), v39[0], v39[1], a0, v42[0], v42[1]);
				v45 = fla((fp as u64).wrapping_add(27648), 80);
				cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v39, 80);
				v47 = { let c0: R<2> = splat(a5 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(18944), v39[0], v39[1], v43[0], v43[1], v43[2], v43[3], a2[0], a2[1], c0[0], c0[1]) };
				v49 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v51 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v49 < v51)) {
					(v59, v60, v61, v62, v63, v64) = (v39, splat(0u32 as u32), splat(v49 as u32), splat(0u32 as u32), v38, v13);
					break 'b9;
				} else {
					(v59, v60, v61, v62, v63, v64) = (v39, splat(0u32 as u32), splat(v51 as u32), splat(0u32 as u32), v38, v13);
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v65 = any(&v59);
					if v65 {
						v71 = clt_r(v60, v61);
						v72 = and_r(v59, v71);
						v73 = any(&v72);
						if v73 {
							'b19: {
								v77 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v60, v61).0[r], vdupq_n_s32(-1))));
								v78 = { let c0: R<2> = splat(0u32 as u32); i543c30cebb7cc633(cx, fp.wrapping_add(9216), v72[0], v72[1], a3, v77[0], v77[1], c0[0], c0[1]) };
								v80 = eq64(v78, v47);
								v81 = and_r(v72, v80);
								v82 = any(&v81);
								if v82 {
									v86 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v87 = mul_r(splat(4u32 as u32), v77);
									v92 = ld_u32((0u64.wrapping_add((v86 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v81, v87), 1);
									v94 = R(core::array::from_fn::<_, 2, _>(|r| vcgtq_s32(vreinterpretq_s32_u32(v92.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v95 = and_r(v81, v94);
									v96 = bsl_r(v95, splat(0u32 as u32), v62);
									v97 = orr_r(v63, v95);
									v98 = bic_r(v81, v64);
									v99 = bic_r(v98, v97);
									v100 = orr_r(v64, v99);
									(v103, v104, v105) = (v100, v97, v96);
									break 'b19;
								} else {
									(v103, v104, v105) = (v64, v63, v62);
									break 'b19;
								}
							}
							v106 = bic_r(v72, v103);
							v107 = bic_r(v106, v104);
							v109 = lt64s(v78, v47);
							v110 = and_r(v107, v109);
							v111 = bic_r(v107, v109);
							v113 = bsl_r(v110, add_r(v77, splat(1u32 as u32)), v60);
							v114 = bsl_r(v111, v77, v61);
							(v59, v60, v61, v62, v63, v64) = (v107, v113, v114, v105, v104, v103);
							continue 'l9;
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				v67 = bic_r(v39, v63);
				v68 = any(&v67);
				if v68 {
					'b24: {
						if ((a6 != 0u64)) {
							'b27: {
								if v68 {
									if ((0u32 < a4)) {
										v123 = 0u32;
										'l28: loop {
											v124 = i51b96a358c13a205(cx, fp.wrapping_add(18944), v67[0], v67[1], a0, a1, a2[0], a2[1]);
											icf939e100a32448a(cx, fp.wrapping_add(18944), v67[0], v67[1], a0, v124[0], v124[1]);
											cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v67, 80);
											v127 = { let c0: R<2> = splat(v123 as u32); iab9d6c1d01a90345(cx, fp.wrapping_add(18944), v67[0], v67[1], v43[0], v43[1], v43[2], v43[3], a2[0], a2[1], c0[0], c0[1]) };
											ia07f5a77230c2271(cx, fp.wrapping_add(9216), v67[0], v67[1], a6, a7, v123, v127[0], v127[1], v127[2], v127[3]);
											if v68 {
												v145 = v123.wrapping_add(1u32);
												if v68 {
													if ((v145 < a4)) {
														v123 = v145;
														continue 'l28;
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
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v131 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							(((a6.wrapping_add(((v131.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64))) as u64)) as *mut i32).write_unaligned((-1i64 as i32));
							idf38c984799d146b(cx, fp.wrapping_add(10752), v67[0], v67[1], a6, a7, (-1i64 as i32));
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v121 = bsl_r(v67, splat(1u32 as u32), v62);
					v55 = v121;
					break 'b8;
				} else {
					v55 = v62;
					break 'b8;
				}
			}
		} else {
			v55 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v55;
}

/// `wv_own_set_chain`, called.
pub(super) unsafe extern "C" fn id6568554ac4a2a3f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> bool {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v73: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v79: u32;
	let mut v77: u32;
	let mut v80: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v92: bool;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(244u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v39 = (((v22.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v32.wrapping_mul(v24).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((v26.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v26.wrapping_add(((v41.wrapping_add(4u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
		v50 = (((v26.wrapping_add(((v46.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v51 = i5a7dd0a10ca1badc(cx, fp.wrapping_add(10752), v3[0], v3[1], v26, v39, v50);
		v54 = (((v26.wrapping_add(((v51 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 6u32)) {
			v73 = false;
			break 'b3;
		} else {
			v61 = (((v26.wrapping_add(((v51.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v61 & 16777216u32)) != 0u32)) {
				v73 = false;
				break 'b3;
			} else {
				'b8: {
					v69 = (((v26.wrapping_add(((v51.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v70 = i493c5b8bad199850(cx, fp.wrapping_add(10752), v3[0], v3[1], v28, v69);
					if ((v70 == 4294967295u32)) {
						v79 = 4294967295u32;
						break 'b8;
					} else {
						v77 = i575644dad12e662b(cx, fp.wrapping_add(10752), v3[0], v3[1], v28, a0.wrapping_add(208u64), v70);
						v79 = v77;
						break 'b8;
					}
				}
				v80 = (v79 != 4294967295u32);
				if v80 {
					v83 = v30.wrapping_mul(8u32).wrapping_add(v79);
					v85 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v91 = (((v28.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v83)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					v73 = v92;
					break 'b3;
				} else {
					v73 = v80;
					break 'b3;
				}
			}
		}
	}
	return v73;
}

/// `merge_count_items`'s chunk of every lane.
pub(super) unsafe fn id6b0fac46242298c(cx: Cx) {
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
	i4b2f6b540d1b08c5(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_f17_number`, called.
pub(super) unsafe extern "C" fn id71512b1eef8a608(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v24: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v41: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b4: {
		v1 = k;
		v10 = 0u32;
		v17 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = i8c21009365bc61f4(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, v17, a3[0], a3[1], 1u32);
		v19 = lo::<2, 4>(v18);
		v24 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v26 = clt_r(v19, splat(v24 as u32));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = sub_r(v19, splat(v24 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v38 = add_r(splat(v24 as u32), mul_r(v31, splat(v36 as u32)));
			(v43, v44, v45) = (v28, v28, splat(v10 as u32));
			'l3: loop {
				v46 = any(&v43);
				if v46 {
					v48 = iota(cx.lid0 % 32);
					v49 = (words2(v48)[first(&v43) & 7] as u32);
					v51 = ceq_r(v48, splat(v49 as u32));
					v52 = and_r(v43, v51);
					v53 = (words2(a3)[first(&v52) & 7] as u32);
					v54 = ibdfec9902d14ba94(cx, fp.wrapping_add(2048), v52[0], v52[1], a0, a1, a2, 0u32, v53);
					v55 = bsl_r(v52, splat(v54 as u32), v45);
					v56 = bic_r(v43, v52);
					(v43, v44, v45) = (v56, v52, v55);
					continue 'l3;
				} else {
					v59 = bsl_r(v28, add_r(v38, v45), v19);
					v41 = v59;
					break 'b4;
				}
			}
		} else {
			v41 = v19;
			break 'b4;
		}
	}
	return v41;
}

/// `k0_relation`, called.
pub(super) unsafe extern "C" fn id73f88cb703fd83e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<4>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v31 = fla((fp as u64).wrapping_add(0), 4);
		v32 = (fp as u64).wrapping_add(0);
		v33 = a2.wrapping_sub(v32);
		v34 = add64(v31, splat64(v33 as u64));
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = ib174144173c515d7(cx, fp.wrapping_add(2048), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			sta_u32_o(a3, v13, a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(2048), v21[0], v21[1], a0[0], a0[1], a0[2], a0[3], v10[0], v10[1]);
			{ let v: R<4> = v24; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v21, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v21, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `clif_t_ld`, called.
pub(super) unsafe extern "C" fn id7b3e245c1b726b4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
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
		v12 = { let c0: R<4> = add64(v9, cat_w(a2, R([vdupq_n_u32(0); 2]))); ib168f9092264cb6a(cx, fp.wrapping_add(2048), v2[0], v2[1], a0, c0[0], c0[1], c0[2], c0[3], a3) };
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

/// `reach`, called.
pub(super) unsafe extern "C" fn id7eb99bc5f9c8526(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) -> bool {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words2(splat(v31 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `clif_f16_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn id800ccd59a2b2174(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = id1a837e201567824(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
	v6 = ieef993e4cfce3bd6(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3, v5);
	return v6;
}

/// `ukl_tg_min`, called.
pub(super) unsafe extern "C" fn id81628e8501faabc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v38: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v39: u32;
	let mut v61: R<2>;
	'b3: {
		v0 = k;
		v10 = and_r(a1, splat(7));
		v11 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v12 = a2.checked_div(8u32).unwrap_or(0);
		if ((v12 <= 1u32)) {
			v15 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v23 = v15;
			break 'b3;
		} else {
			'b6: {
				v17 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v19 = ceq_r(v10, splat(0u32 as u32));
				v20 = and_r(v0, v19);
				v21 = any(&v20);
				if v21 {
					stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v11, 4, v20, splat(v17 as u32));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v33, v34, v35) = (v0, v10, splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v36 = any(&v33);
					if v36 {
						v43 = clt_r(v34, splat(v12 as u32));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v50 = add64(splat64(a3 as u64), mul64(cat_w(v34, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v51 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v44, v34), 4);
							v53 = clt_r(v51, v35);
							v54 = and_r(v44, v53);
							v55 = bic_r(v44, v53);
							v56 = ld_u32(base_on(&v54, 0u64.wrapping_add((a3 as u64))), ix_on(v54, v34), 4);
							v58 = bsl_r(v44, bsl_r(v55, v35, v56), v35);
							if v45 {
								v61 = add_r(v34, splat(8u32 as u32));
								(v33, v34, v35) = (v44, v61, v58);
								continue 'l7;
							} else {
								v38 = v58;
								break 'b12;
							}
						} else {
							v38 = v35;
							break 'b12;
						}
					} else {
						v38 = v35;
						break 'b12;
					}
				}
				v39 = { let v = words2(v38); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v23 = v39;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `merge_ranks`'s chunk of every lane.
pub(super) unsafe fn id832a7ef88b5fa60(cx: Cx) {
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
	ied49f5a7176c300a(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

