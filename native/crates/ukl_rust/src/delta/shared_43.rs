//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_join_count_items`'s chunk of every lane.
pub(super) unsafe fn ib9c9ad06acb9d5b0(cx: Cx) {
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
	i04a3609859de445b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `state_has`, called.
pub(super) unsafe fn ib9ec8ba091fa1d28(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(13568), 352);
	v7 = fla((cx.fp as u64).wrapping_add(24832), 352);
	i5dc15f3a55212f5b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, a0, splat(a1 as u32), a2, a3);
	v9 = fla((cx.fp as u64).wrapping_add(66048), 352);
	cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(66048), &v0, 352);
	cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(24832), &v0, 352);
	v12 = i5013d53410cd66ac(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, v6);
	return cne_r(v12, splat(4294967295u32 as u32));
}

/// `replace_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn iba507039a29a09c8(cx: Cx) {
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
	i4d1e0362e75e750f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `scan_gather`, called.
pub(super) unsafe fn iba74208267ef5049(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>, a4: u32, a5: u64, a6: R<2>, a7: u32, a8: u64) -> u64 {
	let mut v2: R<2>;
	let mut v13: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v27: u64;
	let mut v28: u32;
	let mut v35: u32;
	let mut v37: bool;
	let mut v58: bool;
	let mut v61: bool;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v54: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v97: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: u32;
	let mut v113: u32;
	let mut v110: u32;
	let mut v121: u32;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v139: u32;
	let mut v141: bool;
	let mut v143: bool;
	let mut v146: bool;
	let mut v149: bool;
	'b3: {
		v2 = k;
		v13 = 0u32;
		v18 = ceq_r(a6, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v27 = a8.wrapping_add(0u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		if v20 {
			(((v27 as u64)) as *mut u32).write_unaligned((words2(a3)[last(&v19)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v37 = (0u32 < a7);
		if v37 {
			v58 = (v28 < v35);
			v61 = v58;
			break 'b9;
		} else {
			v61 = v37;
			break 'b9;
		}
	}
	'b13: {
		if v61 {
			(v39, v40, v41, v42, v43) = (v28, splat(v13 as u32), 0u32, splat(v13 as u32), splat(v13 as u32));
			'l12: loop {
				'b16: {
					v44 = add_r(splat(v39 as u32), a6);
					v45 = clt_r(v44, a3);
					v46 = v45;
					v47 = and_r(v2, v46);
					v48 = any(&v47);
					if v48 {
						v65 = i0d7c037d2865e04b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v47, a0, a1, a2, v44);
						v66 = bsl_r(v47, v65, v45);
						v69 = v66;
						break 'b16;
					} else {
						v69 = v45;
						break 'b16;
					}
				}
				'b19: {
					v70 = fla((cx.fp as u64).wrapping_add(3584), 8);
					v71 = v69;
					v72 = and_r(v2, v71);
					v73 = bic_r(v2, v71);
					v75 = bsl_r(v73, splat(0u32 as u32), bsl_r(v72, splat(1u32 as u32), v40));
					v76 = fla((cx.fp as u64).wrapping_add(3840), 8);
					i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v75, a6, a7, a8);
					v78 = fla((cx.fp as u64).wrapping_add(8192), 8);
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(8192), &v2, 8);
					cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(3840), &v2, 8);
					v81 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v85 = and_r(v69, clt_r(add_r(splat(v41 as u32), v81), splat(a7 as u32)));
					v86 = and_r(v2, v85);
					v87 = any(&v86);
					if v87 {
						v89 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v90 = add_r(splat(v41 as u32), v89);
						{ let i = words2(v90); stj_u32(v86, v44, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v97 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v101 = and_r(v69, cge_r(add_r(splat(v41 as u32), v97), splat(a7 as u32)));
					v102 = and_r(v2, v101);
					v103 = bic_r(v2, v101);
					v105 = bsl_r(v103, splat(4294967295u32 as u32), bsl_r(v102, v44, v42));
					v106 = i09e28a0238e744e1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v105, a6, a7, a8);
					if ((v106 != 4294967295u32)) {
						v113 = v106;
						break 'b22;
					} else {
						v110 = v39.wrapping_add(a7);
						if ((v110 < v35)) {
							v113 = v110;
							break 'b22;
						} else {
							v113 = v35;
							break 'b22;
						}
					}
				}
				'b27: {
					if v20 {
						(((v27 as u64)) as *mut u32).write_unaligned(v113);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v121 = (((v27 as u64)) as *const u32).read_unaligned();
					v123 = fla((cx.fp as u64).wrapping_add(3588), 8);
					v124 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v127 = clt_r(add_r(splat(v41 as u32), v124), splat(a7 as u32));
					v128 = and_r(v2, v127);
					v129 = bic_r(v2, v127);
					v130 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v133 = bsl_r(v129, splat(a7 as u32), bsl_r(v128, add_r(splat(v41 as u32), v130), v43));
					if v20 {
						(((v27 as u64)) as *mut u32).write_unaligned((words2(v133)[last(&v19)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v139 = (((v27 as u64)) as *const u32).read_unaligned();
				v141 = any(&v2);
				if v141 {
					'b35: {
						v143 = (v139 < a7);
						if v143 {
							v146 = (v121 < v35);
							v149 = v146;
							break 'b35;
						} else {
							v149 = v143;
							break 'b35;
						}
					}
					if v149 {
						(v39, v40, v41, v42, v43) = (v121, v75, v139, v105, v133);
						continue 'l12;
					} else {
						(v50, v51) = (v121, v139);
						break 'b13;
					}
				} else {
					(v50, v51) = (v121, v139);
					break 'b13;
				}
			}
		} else {
			(v50, v51) = (v28, 0u32);
			break 'b13;
		}
	}
	v54 = ((v50 as u64)).wrapping_shl(32u64 as u32);
	return ((v54 | ((v51 as u64))));
}

/// `sk_page_remove`, called.
pub(super) unsafe fn ibaba9790513dbf5e(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v4: R<2>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: R<4>;
	let mut v19: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: u64;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: u64;
	let mut v73: u64;
	v4 = k;
	v16 = a0.wrapping_add(24u64);
	v17 = (((v16 as u64)) as *const i64).read_unaligned();
	v18 = sub64(a1, splat64(v17 as u64));
	v19 = (((v16 as u64)) as *const i64).read_unaligned();
	v20 = ge64s(a1, splat64(v19 as u64));
	v22 = and_r(v20, ge64s(v18, splat64((0i64 as i64) as u64)));
	v25 = and_r(v22, lt64s(v18, splat64((4096i64 as i64) as u64)));
	v26 = bic_r(v4, v25);
	v28 = bsl_r(v26, splat(4294967295u32 as u32), (lo::<2, 4>(v18)));
	v30 = ceq_r(v28, splat(4294967295u32 as u32));
	v31 = and_r(v4, v30);
	v32 = bic_r(v4, v31);
	v33 = any(&v32);
	if v33 {
		v35 = a0.wrapping_add(2384u64);
		v38 = add64(splat64(v35 as u64), mul64(cat_w(v28, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v39 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v32, v28), 4);
		v40 = cat_w(v39, R([vdupq_n_u32(0); 2]));
		v42 = lt64(splat64(a2 as u64), v40);
		v43 = bic_r(v32, v42);
		v44 = bsl_w(v43, v40, splat64(a2 as u64));
		v46 = eq64(v44, splat64(0u64 as u64));
		v47 = and_r(v32, v46);
		v48 = orr_r(v31, v47);
		v49 = bic_r(v32, v48);
		v50 = any(&v49);
		if v50 {
			v53 = a0.wrapping_add(40u64);
			v55 = mul64(mul64(splat64(2u64 as u64), v40), v44);
			v57 = sub64(v55, mul64(v44, v44));
			v58 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v53 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v58 as u64), v57))[last(&v49)] as u64));
			v61 = lo::<2, 4>(v44);
			v62 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
			{ let i = words2(v28); stj_u32(v49, sub_r(v62, v61), |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
			v67 = ceq_r(v65, splat(0u32 as u32));
			v68 = and_r(v49, v67);
			v69 = any(&v68);
			if v69 {
				v72 = a0.wrapping_add(32u64);
				v73 = (((v72 as u64)) as *const u64).read_unaligned();
				(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_sub(1u64));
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

/// `seq_val`, called.
pub(super) unsafe fn ibacf77f13f0bc3a0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: i64;
	let mut v14: i64;
	let mut v15: i64;
	let mut v18: i64;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u32).read_unaligned();
		v9 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v10 = i3c45112edb21646e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		if ((v7 == 0u32)) {
			v14 = i6725806367002ef0(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2, ((v9 >= 3u32)));
			v15 = ie425826b66c95d99(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v9, v10, v14);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v10;
			break 'b3;
		}
	}
	return v18;
}

/// `wave_semi_scan_items_inner`, called.
pub(super) unsafe fn ibaea170ca5424533(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `semi_group`, called.
pub(super) unsafe fn ibaebd5e9561d02b3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<2>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<2>;
	let mut v19: u32;
	let mut v31: i32;
	let mut v32: i64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v55: u64;
	let mut v59: u64;
	let mut v63: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: bool;
	let mut v70: bool;
	let mut v73: bool;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v74: bool;
	let mut v81: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v86: bool;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v124: bool;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v133: i32;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v178: bool;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v196: u32;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v182: u32;
	let mut v183: u32;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v170: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v238: u64;
	let mut v214: R<2>;
	let mut v218: R<2>;
	let mut v216: R<2>;
	let mut v249: u32;
	let mut v252: u32;
	let mut v243: u32;
	let mut v244: R<4>;
	let mut v246: u32;
	let mut v262: R<2>;
	let mut v263: u32;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v235: R<2>;
	let mut v254: u64;
	let mut v272: bool;
	let mut v226: u32;
	let mut v228: u32;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v256: u32;
	let mut v259: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v421: R<2>;
	let mut v422: u32;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<4>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v431: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v433: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v444: R<4>;
	let mut v446: R<4>;
	let mut v448: u32;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v455: u32;
	let mut v456: bool;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v435: u32;
	let mut v436: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v478: u32;
	let mut v480: u32;
	let mut v481: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v487: R<2>;
	let mut v307: R<2>;
	let mut v308: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<4>;
	let mut v317: R<4>;
	let mut v320: R<4>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<4>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<4>;
	let mut v341: R<4>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v497: R<2>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v359: R<4>;
	let mut v342: bool;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<4>;
	let mut v505: R<4>;
	let mut v508: R<4>;
	let mut v509: R<2>;
	let mut v510: R<4>;
	let mut v514: R<4>;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v523: R<4>;
	let mut v344: u32;
	let mut v345: R<4>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v364: u64;
	let mut v365: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v393: u32;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v397: R<4>;
	let mut v399: R<4>;
	let mut v400: R<4>;
	let mut v402: R<2>;
	let mut v408: R<4>;
	let mut v528: R<2>;
	let mut v530: R<2>;
	let mut v533: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<4>;
	let mut v353: R<4>;
	let mut v355: R<4>;
	let mut v356: R<4>;
	let mut v409: R<4>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v413: R<4>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v380: u32;
	let mut v418: u32;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<4>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v555: u64;
	let mut v556: R<2>;
	let mut v383: u32;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: bool;
	let mut v571: u32;
	let mut v573: u32;
	let mut v574: R<4>;
	let mut v578: R<4>;
	let mut v592: R<4>;
	let mut v596: R<4>;
	let mut v594: R<4>;
	let mut v579: R<4>;
	let mut v580: R<2>;
	let mut v582: R<2>;
	let mut v583: R<4>;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v587: R<4>;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: u64;
	let mut v603: R<2>;
	let mut v605: u32;
	'b5: {
		v3 = k;
		v19 = 0u32;
		v31 = 0i32;
		v32 = 0i64;
		v35 = 0u64;
		v36 = (cx.fp as u64).wrapping_add(7936);
		v37 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v37 as u64) as *mut u8, 0, 8);
		v39 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v37 as u64)) as *mut u32).write_unaligned(((v39 as u32)));
		v42 = (cx.fp as u64).wrapping_add(19204);
		v44 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v42 as u64)) as *mut u32).write_unaligned(((v44 as u32)));
		v47 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v37 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		v49 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v47 as u64) as *const u8, (v49 as u64) as *mut u8, 8);
		core::ptr::copy((v49 as u64) as *const u8, (v36 as u64) as *mut u8, 8);
		v52 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v37 as u64) as *mut u8, 0, 8);
		v55 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v37 as u64)) as *mut u32).write_unaligned(((v55 as u32)));
		v59 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v42 as u64)) as *mut u32).write_unaligned(((v59 as u32)));
		core::ptr::copy((v37 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		v63 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 8);
		core::ptr::copy((v63 as u64) as *const u8, (v52 as u64) as *mut u8, 8);
		v66 = (cx.fp as u64).wrapping_add(7940);
		v67 = (((v66 as u64)) as *const u32).read_unaligned();
		v68 = (v67 != 4294967295u32);
		if v68 {
			v70 = (!a2);
			if v70 {
				v73 = v70;
				break 'b5;
			} else {
				v77 = (cx.fp as u64).wrapping_add(8452);
				v78 = (((v77 as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 4294967295u32);
				v73 = v79;
				break 'b5;
			}
		} else {
			v73 = v68;
			break 'b5;
		}
	}
	'b8: {
		v74 = (a5 != 0u64);
		if v74 {
			v81 = (cx.fp as u64).wrapping_add(8452);
			v82 = (((v81 as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 4294967295u32);
			v86 = v83;
			break 'b8;
		} else {
			v86 = v74;
			break 'b8;
		}
	}
	'b11: {
		v87 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v88 = fla((cx.fp as u64).wrapping_add(10240), 24);
		i61947af697d6fcf0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v36);
		v90 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v93 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v94 = fla((cx.fp as u64).wrapping_add(11776), 24);
		i61947af697d6fcf0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v52);
		cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(11776), &v3, 24);
		if v73 {
			v99 = fla((cx.fp as u64).wrapping_add(9488), 24);
			v100 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
			v103 = v100;
			break 'b11;
		} else {
			v103 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v86 {
				v107 = splat(if v86 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v73 {
					v117 = fla((cx.fp as u64).wrapping_add(9492), 24);
					v118 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
					v119 = ceq_r(v118, R([vdupq_n_u32(0); 2]));
					v107 = v119;
					break 'b16;
				} else {
					v107 = splat(if v73 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v107 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v108 = v107;
		v109 = and_r(v3, v108);
		v110 = bic_r(v3, v108);
		v111 = fla((cx.fp as u64).wrapping_add(11024), 24);
		v112 = ld_u32(((cx.fp as u64).wrapping_add(11024)) as *const u8, iota(0), 24);
		v113 = bsl_r(v110, splat(0u32 as u32), v112);
		if v73 {
			v124 = a2;
			break 'b21;
		} else {
			v124 = v73;
			break 'b21;
		}
	}
	'b24: {
		if v124 {
			v126 = fla((cx.fp as u64).wrapping_add(9492), 24);
			v127 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v128 = ceq_r(v127, R([vdupq_n_u32(0); 2]));
			v131 = v128;
			break 'b24;
		} else {
			v131 = splat(if v124 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v133 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v134 = (v133 as u32);
	(v136, v137, v138, v139) = (v3, a6, splat(v19 as u32), splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v140 = any(&v136);
			if v140 {
				v143 = clt_r(v137, v103);
				v144 = and_r(v136, v143);
				v145 = any(&v144);
				if v145 {
					'b35: {
						v148 = i6c02ea54708752e3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v144, splat64(a0 as u64), v87, v137);
						v149 = cne_r(v148, splat(4294967295u32 as u32));
						v150 = v149;
						v151 = and_r(v144, v150);
						v152 = any(&v151);
						if v152 {
							v155 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v156 = i1ef07091c0934709(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v151, a0, a1, a2, v148, v155);
							v158 = bsl_r(v151, cne_r(v156, splat((0i64 as i32) as u32)), v149);
							v161 = v158;
							break 'b35;
						} else {
							v161 = v149;
							break 'b35;
						}
					}
					v162 = v161;
					v163 = and_r(v144, v162);
					v164 = bic_r(v144, v162);
					v166 = bsl_r(v164, splat(0u32 as u32), bsl_r(v163, splat(1u32 as u32), v138));
					v168 = bsl_r(v144, add_r(v139, v166), v139);
					if v145 {
						v170 = add_r(v137, splat(a7 as u32));
						(v136, v137, v138, v139) = (v144, v170, v166, v168);
						continue 'l25;
					} else {
						(v173, v174, v175, v176, v177) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v168);
						break 'b30;
					}
				} else {
					(v173, v174, v175, v176, v177) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v139);
					break 'b30;
				}
			} else {
				(v173, v174, v175, v176, v177) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v139);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v178 = any(&v173);
				if v178 {
					v190 = clt_r(v174, v113);
					v191 = and_r(v173, v190);
					v192 = any(&v191);
					if v192 {
						'b47: {
							v196 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v197 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v198 = id13517578828975e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v191, splat64(a0 as u64), v93, splat64(v52 as u64), v196, v174, v197);
							v202 = ceq_r(v198, splat((0i64 as i32) as u32));
							v203 = and_r(v191, v202);
							v204 = bic_r(v191, v203);
							v205 = any(&v204);
							if v205 {
								'b51: {
									if v86 {
										v214 = bsl_r(v204, splat(1u32 as u32), v175);
										v218 = v214;
										break 'b51;
									} else {
										v216 = bsl_r(v204, splat(0u32 as u32), v175);
										v218 = v216;
										break 'b51;
									}
								}
								v220 = bsl_r(v204, add_r(v176, v218), v176);
								v221 = v131;
								v222 = and_r(v204, v221);
								v223 = any(&v222);
								if v223 {
									v226 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v228 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v229 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v230 = idad32d202c344f15(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v222, a0, v36, v226, v228, v229, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v134);
									v232 = bsl_r(v222, add_r(v177, v230), v177);
									(v210, v211, v212) = (v218, v220, v232);
									break 'b47;
								} else {
									(v210, v211, v212) = (v218, v220, v177);
									break 'b47;
								}
							} else {
								(v210, v211, v212) = (v175, v176, v177);
								break 'b47;
							}
						}
						if v192 {
							v235 = add_r(v174, splat(a7 as u32));
							(v173, v174, v175, v176, v177) = (v191, v235, v210, v211, v212);
							continue 'l30;
						} else {
							(v180, v181) = (v212, v211);
							break 'b38;
						}
					} else {
						(v180, v181) = (v177, v176);
						break 'b38;
					}
				} else {
					(v180, v181) = (v177, v176);
					break 'b38;
				}
			}
			'b50: {
				v182 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v180, a6, a7, a8);
				v183 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v181, a6, a7, a8);
				v185 = ceq_r(a6, splat(0u32 as u32));
				v186 = and_r(v3, v185);
				v187 = any(&v186);
				if v187 {
					'b54: {
						v238 = a9.wrapping_add(0u64);
						if v73 {
							v249 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v186, a3, v182);
							v252 = v249;
							break 'b54;
						} else {
							v252 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v238 as u64)) as *mut u32).write_unaligned(v252);
						v254 = a9.wrapping_add(4u64);
						if v86 {
							v256 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v186, a5, v183);
							v259 = v256;
							break 'b62;
						} else {
							v259 = 4294967295u32;
							break 'b62;
						}
					}
					(((v254 as u64)) as *mut u32).write_unaligned(v259);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v243 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v244 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v246 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v3, splat(v246 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v262, v263, v264, v265, v266, v267, v268, v269, v270, v271) = (v3, 0u32, splat(v19 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v32 as u64), splat(0u32 as u32), splat64(v32 as u64));
			'l55: loop {
				'b65: {
					v272 = any(&v262);
					if v272 {
						v275 = clt_r(splat(v263 as u32), v103);
						v276 = and_r(v262, v275);
						v277 = any(&v276);
						if v277 {
							'b70: {
								v280 = add_r(splat(v263 as u32), a6);
								v281 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let i = words2(iota(0)); stj_u32(v276, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v284 = clt_r(v280, v103);
								v285 = and_r(v276, v284);
								v286 = bic_r(v276, v284);
								v287 = any(&v285);
								if v287 {
									v290 = i6c02ea54708752e3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v285, splat64(a0 as u64), v87, v280);
									v291 = bsl_r(v285, v290, v264);
									v294 = v291;
									break 'b70;
								} else {
									v294 = v264;
									break 'b70;
								}
							}
							'b78: {
								v295 = bsl_r(v286, splat(4294967295u32 as u32), v294);
								v297 = cne_r(v295, splat(4294967295u32 as u32));
								v298 = and_r(v276, v297);
								v299 = bic_r(v276, v297);
								v300 = any(&v298);
								if v300 {
									v302 = i1ef07091c0934709(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v298, a0, a1, a2, v295, v281);
									v303 = bsl_r(v298, v302, v265);
									v306 = v303;
									break 'b78;
								} else {
									v306 = v265;
									break 'b78;
								}
							}
							'b86: {
								v307 = bsl_r(v299, splat((0i64 as i32) as u32), v306);
								v308 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v309 = cne_r(v307, splat((0i64 as i32) as u32));
								v310 = v309;
								v311 = and_r(v276, v310);
								v312 = bic_r(v276, v310);
								v314 = bsl_r(v312, splat(0u32 as u32), bsl_r(v311, splat(1u32 as u32), v266));
								v315 = fla((cx.fp as u64).wrapping_add(16896), 8);
								i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v276, v314, a6, a7, a8);
								v317 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v276, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v276, 8);
								v320 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v324 = and_r(v309, ceq_r(v307, splat(v134 as u32)));
								v325 = and_r(v276, v324);
								v326 = bic_r(v276, v324);
								v328 = bsl_r(v326, splat(0u32 as u32), bsl_r(v325, splat(1u32 as u32), v267));
								v329 = fla((cx.fp as u64).wrapping_add(17408), 8);
								i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v276, v328, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v276, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v276, 8);
								v335 = and_r(v309, splat(if ((v243 != 4294967295u32)) { u32::MAX } else { 0 }));
								v336 = and_r(v276, v335);
								v337 = any(&v336);
								if v337 {
									'b90: {
										if v337 {
											v373 = a1.wrapping_add(32u64);
											v374 = (((v373 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v374)) {
												(v344, v345) = (0u32, v269);
												'l95: loop {
													v346 = add_r(splat(v243 as u32), v268);
													v347 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v348 = add_r(v346, v347);
													v349 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
													v350 = i15b0aec17bb431b2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v336, a0, v349, v295);
													v351 = fla((cx.fp as u64).wrapping_add(25344), 80);
													i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v336, a0, v350);
													v353 = fla((cx.fp as u64).wrapping_add(37376), 80);
													cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v336, 80);
													v355 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v336, v351, v295, splat(v344 as u32));
													v356 = bsl_w(v336, v355, v345);
													i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v336, a3, v348, v344, v356);
													if v337 {
														v380 = v344.wrapping_add(1u32);
														if v337 {
															v383 = (((v373 as u64)) as *const u32).read_unaligned();
															if ((v380 < v383)) {
																(v344, v345) = (v380, v356);
																continue 'l95;
															} else {
																v359 = v356;
																break 'b90;
															}
														} else {
															v359 = v356;
															break 'b90;
														}
													} else {
														v359 = v356;
														break 'b90;
													}
												}
											} else {
												v359 = v269;
												break 'b90;
											}
										} else {
											v359 = v269;
											break 'b90;
										}
									}
									v360 = add_r(splat(v243 as u32), v268);
									v361 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v362 = add_r(v360, v361);
									v364 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v365 = mul_r(splat(4u32 as u32), v362);
									{ let i = words2(v365); stj_u32(v336, v307, |j| ((0u64.wrapping_add((v364 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i0b0335eb2a09dad7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v336, a3, v362, v307);
									v341 = v359;
									break 'b86;
								} else {
									v341 = v269;
									break 'b86;
								}
							}
							'b96: {
								v342 = any(&v325);
								if v342 {
									v389 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v390 = add_r(v270, v389);
									v391 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v393 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v394 = i15b0aec17bb431b2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v325, a0, v391, v295);
									v395 = fla((cx.fp as u64).wrapping_add(25344), 80);
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v325, a0, v394);
									v397 = fla((cx.fp as u64).wrapping_add(37376), 80);
									cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v325, 80);
									v399 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v325, v395, v295, splat(v393 as u32));
									v400 = bsl_w(v325, v399, v271);
									v402 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v390));
									{ let i = words2(v402); stj_u64(v325, v400, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v408 = v400;
									break 'b96;
								} else {
									v408 = v271;
									break 'b96;
								}
							}
							v409 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v410 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v412 = bsl_r(v276, add_r(v268, v410), v268);
							v413 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v414 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v416 = bsl_r(v276, add_r(v270, v414), v270);
							if v277 {
								v418 = v263.wrapping_add(a7);
								(v262, v263, v264, v265, v266, v267, v268, v269, v270, v271) = (v276, v418, v295, v307, v314, v328, v412, v341, v416, v408);
								continue 'l55;
							} else {
								(v421, v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v3, 0u32, splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v412, v416);
								break 'b65;
							}
						} else {
							(v421, v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v3, 0u32, splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v268, v270);
							break 'b65;
						}
					} else {
						(v421, v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v3, 0u32, splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v268, v270);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v431 = any(&v421);
						if v431 {
							v439 = clt_r(splat(v422 as u32), v113);
							v440 = and_r(v421, v439);
							v441 = any(&v440);
							if v441 {
								'b79: {
									v444 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words2(iota(0)); stj_u64(v440, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v446 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v448 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v450 = id13517578828975e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, splat64(a0 as u64), v93, splat64(v52 as u64), v448, add_r(splat(v422 as u32), a6), v444);
									{ let i = words2(iota(0)); stj_u32(v440, v450, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v452 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v453 = ceq_r(v452, splat((1i64 as i32) as u32));
									v455 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v456 = (v455 != 0u32);
									v457 = and_r(v453, splat(1));
									v460 = cne_r(v457, splat(((v456 as i32)) as u32));
									v461 = and_r(v440, v460);
									v462 = bic_r(v440, v460);
									v464 = bsl_r(v462, splat((-1i64 as i32) as u32), bsl_r(v461, splat((1i64 as i32) as u32), v423));
									v465 = v464;
									v466 = v131;
									v467 = and_r(v440, v466);
									v468 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v471 = and_r(v131, cne_r(v468, splat((0i64 as i32) as u32)));
									v472 = and_r(v440, v471);
									v473 = bic_r(v440, v471);
									v474 = any(&v472);
									if v474 {
										v478 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v480 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v481 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v483 = i24d328be20a5ad96(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v472, a0, v36, v478, v480, v481, v465, 0u64, 0u32, 0u64, 0u32, v134);
										v484 = bsl_r(v472, v483, v424);
										v487 = v484;
										break 'b79;
									} else {
										v487 = v424;
										break 'b79;
									}
								}
								'b87: {
									v488 = bsl_r(v473, splat(0u32 as u32), v487);
									v489 = v488;
									v490 = fla((cx.fp as u64).wrapping_add(16640), 8);
									if v86 {
										v492 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
										v494 = bsl_r(v440, cne_r(v492, splat((0i64 as i32) as u32)), splat(if v86 { u32::MAX } else { 0 }));
										v497 = v494;
										break 'b87;
									} else {
										v497 = splat(if v86 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v498 = v497;
									v499 = and_r(v440, v498);
									v500 = bic_r(v440, v498);
									v502 = bsl_r(v500, splat(0u32 as u32), bsl_r(v499, splat(1u32 as u32), v425));
									v503 = fla((cx.fp as u64).wrapping_add(16896), 8);
									i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, v502, a6, a7, a8);
									v505 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v440, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v440, 8);
									v508 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v509 = v489;
									v510 = fla((cx.fp as u64).wrapping_add(17408), 8);
									i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, v509, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v440, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v440, 8);
									v514 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v515 = v465;
									v518 = ceq_r(v515, splat(v134 as u32));
									v519 = and_r(v440, v518);
									v520 = bic_r(v440, v518);
									v522 = bsl_r(v520, splat(0u32 as u32), bsl_r(v519, v509, v426));
									v523 = fla((cx.fp as u64).wrapping_add(17920), 8);
									i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, v522, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v440, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v440, 8);
									if v86 {
										v528 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
										v530 = bsl_r(v440, cne_r(v528, splat((0i64 as i32) as u32)), splat(if v86 { u32::MAX } else { 0 }));
										v533 = v530;
										break 'b97;
									} else {
										v533 = splat(if v86 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v534 = v533;
									v535 = and_r(v440, v534);
									v536 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
									v539 = and_r(v533, cne_r(v536, splat(4294967295u32 as u32)));
									v540 = and_r(v440, v539);
									v541 = any(&v540);
									if v541 {
										v543 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
										v544 = add_r(v543, v427);
										v545 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v546 = add_r(v544, v545);
										v547 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v540, a5, v546, 0u32, v547);
										v549 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
										v550 = add_r(v549, v427);
										v551 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v552 = add_r(v550, v551);
										v553 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
										v555 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v556 = mul_r(splat(4u32 as u32), v552);
										{ let i = words2(v556); stj_u32(v540, v553, |j| ((0u64.wrapping_add((v555 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i0b0335eb2a09dad7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v540, a5, v552, v553);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v566 = cne_r(v509, splat(0u32 as u32));
									v567 = and_r(v440, v566);
									v568 = any(&v567);
									if v568 {
										'b114: {
											v571 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v573 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v574 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v243 != 4294967295u32)) {
												v592 = bsl_w(v567, splat64(a3 as u64), v428);
												v596 = v592;
												break 'b114;
											} else {
												v594 = bsl_w(v567, splat64(0u64 as u64), v428);
												v596 = v594;
												break 'b114;
											}
										}
										v597 = add_r(splat(v243 as u32), v429);
										v598 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v599 = add_r(v597, v598);
										v600 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v601 = add_r(v430, v600);
										v602 = (l64(v596)[first(&v567) & 7] as u64);
										v603 = ia391f63e81a16357(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v567, a0, v36, v571, v573, v574, v515, v602, v599, a4, v601, v134);
										v578 = v596;
										break 'b113;
									} else {
										v578 = v428;
										break 'b113;
									}
								}
								v579 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v580 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v582 = bsl_r(v440, add_r(v427, v580), v427);
								v583 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v584 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v586 = bsl_r(v440, add_r(v429, v584), v429);
								v587 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v588 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v590 = bsl_r(v440, add_r(v430, v588), v430);
								if v441 {
									v605 = v422.wrapping_add(a7);
									(v421, v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v440, v605, v464, v488, v502, v522, v582, v578, v586, v590);
									continue 'l65;
								} else {
									v433 = v590;
									break 'b73;
								}
							} else {
								v433 = v430;
								break 'b73;
							}
						} else {
							v433 = v430;
							break 'b73;
						}
					}
					v435 = (words2(v433)[first(&v3) & 7] as u32);
					v436 = i9160f37aafa5cfdf(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v435, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `consolidate_xpasses_more`, called.
pub(super) unsafe fn ibb3af2f4affbb7d1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v7: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v52: bool;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v63: bool;
	let mut v55: u32;
	let mut v57: u64;
	let mut v58: u32;
	let mut v61: bool;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v94: bool;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v92: bool;
	'b3: {
		v7 = k;
		v16 = (cx.fp as u64).wrapping_add(7424);
		v17 = (cx.fp as u64).wrapping_add(14080);
		if820f6151bd697bf(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, a1, a2, true);
		v19 = (cx.fp as u64).wrapping_add(59392);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 208);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 208);
		v22 = (cx.fp as u64).wrapping_add(20736);
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, v24);
		v26 = (cx.fp as u64).wrapping_add(7628);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		v28 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v25, v27);
		v30 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v30 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		core::ptr::copy((v28 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		v33 = (((v23 as u64)) as *const u32).read_unaligned();
		v34 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, v33);
		v35 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v22 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v39 != 0u32)) {
			v52 = false;
			break 'b3;
		} else {
			'b6: {
				v43 = (((v22 as u64)) as *const u64).read_unaligned();
				core::ptr::copy((v22 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
				v45 = (((v35 as u64)) as *const u64).read_unaligned();
				v47 = (((v45.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v48 = v43.wrapping_add(24u64);
				v49 = (((v48 as u64)) as *const u32).read_unaligned();
				if ((v49 >= v47)) {
					v63 = false;
					break 'b6;
				} else {
					v55 = 16u32.wrapping_mul(v49);
					(((v48 as u64)) as *mut u32).write_unaligned(v55);
					v57 = v43.wrapping_add(28u64);
					v58 = (((v57 as u64)) as *const u32).read_unaligned();
					(((v57 as u64)) as *mut u32).write_unaligned(((v58 ^ 1u32)));
					v61 = (v55 < v47);
					v63 = v61;
					break 'b6;
				}
			}
			'b9: {
				v64 = (((v22 as u64)) as *const u64).read_unaligned();
				v65 = (cx.fp as u64).wrapping_add(25600);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v16);
				v67 = (cx.fp as u64).wrapping_add(55296);
				core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 216);
				v69 = (((v65 as u64)) as *const u32).read_unaligned();
				v70 = (cx.fp as u64).wrapping_add(32512);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v16);
				core::ptr::copy((v67 as u64) as *const u8, (v70 as u64) as *mut u8, 216);
				v74 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v75 = v69.wrapping_add(v74);
				core::ptr::copy((v22 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
				v77 = (((v35 as u64)) as *const u64).read_unaligned();
				v79 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v80 = v75.wrapping_mul(v79);
				v81 = v64.wrapping_add(32u64);
				v82 = (((v81 as u64)) as *const u32).read_unaligned();
				if ((v82 >= v80)) {
					v94 = false;
					break 'b9;
				} else {
					v86 = 16u32.wrapping_mul(v82);
					(((v81 as u64)) as *mut u32).write_unaligned(v86);
					v88 = v64.wrapping_add(36u64);
					v89 = (((v88 as u64)) as *const u32).read_unaligned();
					(((v88 as u64)) as *mut u32).write_unaligned(((v89 ^ 1u32)));
					v92 = (v86 < v80);
					v94 = v92;
					break 'b9;
				}
			}
			if v63 {
				v52 = v63;
				break 'b3;
			} else {
				v52 = v94;
				break 'b3;
			}
		}
	}
	return v52;
}

/// `wave_gate_gate_items_inner`, called.
pub(super) unsafe fn ibb50238bb7173670(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_enckeys_items_inner`, called.
pub(super) unsafe fn ibb75eaab78770a30(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i56fed5b403ff1622(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_next_step`, called.
pub(super) unsafe fn ibbe5f240cf6f6871(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: i64;
	let mut v15: bool;
	let mut v17: u32;
	let mut v29: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = false;
		v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v29 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8704), 352);
			v22 = fla((cx.fp as u64).wrapping_add(19968), 352);
			i25201d648b84d360(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, a0, v17, 0u32, a1, 1u32, a2);
			v24 = fla((cx.fp as u64).wrapping_add(62464), 352);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(62464), &v1, 352);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(19968), &v1, 352);
			v27 = i5013d53410cd66ac(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
			(v31, v32, v33, v34, v35, v36, v37, v38) = (v1, v27, splat64(v10 as u64), splat64(v10 as u64), splat(if v15 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v39 = any(&v31);
				if v39 {
					v42 = cne_r(v32, splat(4294967295u32 as u32));
					v43 = and_r(v31, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v47 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v17, v32);
							v48 = fla((cx.fp as u64).wrapping_add(39168), 80);
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v47);
							v50 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v52 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(2u32 as u32));
							v53 = bsl_w(v43, v52, v33);
							v54 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v17, v32);
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v54);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v57 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(3u32 as u32));
							v58 = bsl_w(v43, v57, v34);
							v59 = ceq_r(a3, R([vdupq_n_u32(0); 2]));
							v60 = v59;
							v61 = and_r(v43, v60);
							v62 = any(&v61);
							if v62 {
								v65 = lt64s(a4, v53);
								v66 = eq64(a4, v53);
								v70 = bsl_r(v61, orr_r(v65, and_r(v66, lt64s(a5, v58))), v35);
								v72 = bsl_r(v61, ceq_r(v70, R([vdupq_n_u32(0); 2])), v59);
								(v75, v76) = (v72, v70);
								break 'b11;
							} else {
								(v75, v76) = (v59, v35);
								break 'b11;
							}
						}
						'b16: {
							v77 = v75;
							v78 = and_r(v43, v77);
							v79 = bic_r(v43, v78);
							v80 = any(&v79);
							if v80 {
								'b17: {
									v82 = ceq_r(v36, splat(4294967295u32 as u32));
									v83 = v82;
									v84 = bic_r(v79, v83);
									v85 = any(&v84);
									if v85 {
										v92 = lt64s(v53, v37);
										v93 = eq64(v53, v37);
										v97 = bsl_r(v84, orr_r(v92, and_r(v93, lt64s(v58, v38))), v82);
										v100 = v97;
										break 'b17;
									} else {
										v100 = v82;
										break 'b17;
									}
								}
								v101 = v100;
								v102 = and_r(v79, v101);
								v103 = bsl_r(v102, v32, v36);
								v104 = bsl_w(v102, v53, v37);
								v105 = bsl_w(v102, v58, v38);
								(v88, v89, v90) = (v103, v104, v105);
								break 'b16;
							} else {
								(v88, v89, v90) = (v36, v37, v38);
								break 'b16;
							}
						}
						if v44 {
							v107 = i5013d53410cd66ac(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v43, v21);
							(v31, v32, v33, v34, v35, v36, v37, v38) = (v43, v107, v53, v58, v76, v88, v89, v90);
							continue 'l4;
						} else {
							v29 = v88;
							break 'b3;
						}
					} else {
						v29 = v36;
						break 'b3;
					}
				} else {
					v29 = v36;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `clif_bloom_mask`, called.
pub(super) unsafe fn ibc425b5a4559a6af(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v23: R<4>;
	let mut v30: R<4>;
	let mut v37: R<4>;
	let mut v44: R<4>;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v53: R<4>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = i3dbb92d196fbef5a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `change_rows_header`'s chunk of every lane.
pub(super) unsafe fn ibc97c47f2f236496(cx: Cx) {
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
	icc96a8b6c30f2c32(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `delta_refer`, called.
pub(super) unsafe fn ibca5d2225b8f8e18(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v49: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = 8u32.wrapping_mul(v21);
							v44 = a0.wrapping_add(((72u32.wrapping_add(v41) as u64)));
							v45 = (((v25 as u64)) as *const u32).read_unaligned();
							(((v44 as u64)) as *mut u32).write_unaligned(v45);
							v49 = a0.wrapping_add(((76u32.wrapping_add(v41) as u64)));
							v54 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							(((v49 as u64)) as *mut u32).write_unaligned(v54);
							v56 = v21.wrapping_add(1u32);
							v34 = v56;
							break 'b9;
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v58 = v20.wrapping_add(1u32);
					if v35 {
						if ((v58 < a2)) {
							(v20, v21) = (v58, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_stmts`'s chunk of every lane.
pub(super) unsafe fn ibcac0eb6efefbfe7(cx: Cx) {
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
	i5efd6e6100d93141(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `chains_count_inner`, called.
pub(super) unsafe fn ibcd5edd63b499ad8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v79: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: u64;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v5, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v5, v96);
		v98 = bic_r(v5, v97);
		v99 = any(&v98);
		if v99 {
			v114 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v98, v76, 10u32, cat_w(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), add_r(v79, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
			v116 = ceq_r(v114, R([vdupq_n_u32(0); 2]));
			v117 = and_r(v98, v116);
			v118 = orr_r(v97, v117);
			v119 = bic_r(v98, v118);
			v120 = any(&v119);
			if v120 {
				v123 = (cx.fp as u64).wrapping_add(19968);
				ib62032ab51178294(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, v68);
				v125 = (cx.fp as u64).wrapping_add(41472);
				core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
				v128 = (((v65.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, v128);
				id9e99b98b47054a4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v123, v129, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `state_live`, called.
pub(super) unsafe fn ibcdc482012e72574(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = i8242873395439383(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			i56afcee7f8e640bd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i9054d63225e84729(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, a1, v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `consolidate_sketch_items_n`, called.
pub(super) unsafe fn ibcfeb86fa0d95ec2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v43: u32;
	let mut v36: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v41: u32;
	'b3: {
		v3 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		if820f6151bd697bf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, true);
		v12 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v15 = (cx.fp as u64).wrapping_add(20736);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(7628);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v18, v20);
		v23 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v15 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v43 = 0u32;
			break 'b3;
		} else {
			v36 = (cx.fp as u64).wrapping_add(25600);
			core::ptr::copy((v9 as u64) as *const u8, (v36 as u64) as *mut u8, 208);
			v38 = (cx.fp as u64).wrapping_add(25784);
			v39 = (((v38 as u64)) as *const u64).read_unaligned();
			v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `k0_start`, called.
pub(super) unsafe fn ibd61c29152bd4256(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32) -> R<2> {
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
			v24 = 400u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(a4 as u32))));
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

/// `wave_gate_pick`'s chunk of every lane.
pub(super) unsafe fn ibd6c379e42ef8401(cx: Cx) {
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
	i54f2d012f1cfd329(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_gate_lowest_items_inner`, called.
pub(super) unsafe fn ibdeee2c7e8e1184b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = iaede6246965e1025(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `digest_before`, called.
pub(super) unsafe fn ibdf0b1e5aafe7e63(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<4>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v12 = lda_u64(a0, v1);
		v14 = lda_u32(add64(v12, splat64(0u64 as u64)), v1);
		v16 = ceq_r(a2, v14);
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v17);
			v22 = lda_u32(add64(a1, splat64(12u64 as u64)), v17);
			v30 = lda_u64(add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v14, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 2]))), v17);
			(v33, v34) = (v17, v30);
			break 'b3;
		} else {
			(v33, v34) = (v5, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b6: {
		v35 = bic_r(v1, v33);
		v36 = any(&v35);
		if v36 {
			v38 = lda_u64(a1, v35);
			v40 = lda_u32(add64(a1, splat64(12u64 as u64)), v35);
			v46 = lda_u64(add64(v38, cat_w(add_r(v40, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 2]))), v35);
			v47 = lda_u64(a1, v35);
			v49 = lda_u32(add64(a1, splat64(8u64 as u64)), v35);
			v54 = lda_u64(add64(v47, cat_w(add_r(v49, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v35);
			v56 = bsl_w(v35, add64(v46, v54), v34);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v34;
			break 'b6;
		}
	}
	return v59;
}

/// `merge_place_items_n`, called.
pub(super) unsafe fn ibe29a9a6873b3e47(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v38: u32;
	let mut v35: u64;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		if820f6151bd697bf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v11 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v14 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v35 = (cx.fp as u64).wrapping_add(20748);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `consolidate_place`'s chunk of every lane.
pub(super) unsafe fn ibe5d09c984c919f8(cx: Cx) {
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
	i774f9003cddd1c9c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f17_cell`, called.
pub(super) unsafe fn ibe913b17d0806be2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v19: u32;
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
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v12 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = ibffddd52e206e1a2(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v12 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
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

