//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `drop_parts_drop_items_inner`, called.
pub(super) unsafe extern "C" fn id7a9ac66ef50cedc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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

/// `seq_val`, called.
pub(super) unsafe extern "C" fn id7bfc4d2c5c28222(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v14: i64;
	let mut v15: bool;
	let mut v17: bool;
	let mut v20: i64;
	let mut v24: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: i64;
	'b5: {
		v1 = k;
		v9 = (((a1 as u64)) as *const u32).read_unaligned();
		v11 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = i26b6468b7594bb43(cx, fp.wrapping_add(13824), v1[0], v1[1], a0, a1, a2);
		v15 = (v9 == 0u32);
		if v15 {
			'b6: {
				v17 = (v11 >= 3u32);
				if v17 {
					v24 = v15;
					break 'b6;
				} else {
					v24 = v17;
					break 'b6;
				}
			}
			'b9: {
				if v24 {
					v27 = i0cc154116ee27b40(cx, fp.wrapping_add(27648), v1[0], v1[1], a0, v13.wrapping_add(a2), 0u32);
					v30 = v27;
					break 'b9;
				} else {
					v30 = (0i64 as i64);
					break 'b9;
				}
			}
			v31 = i89ec708be67f60d8(cx, fp.wrapping_add(13824), v1[0], v1[1], v11, v14, v30);
			v20 = v31;
			break 'b5;
		} else {
			v20 = v14;
			break 'b5;
		}
	}
	return v20;
}

/// `cache_commit_commit_items`'s chunk of every lane.
pub(super) unsafe fn id7d3aa0be9a1fb3a(cx: Cx) {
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
	i76d5a8609f0e8f0e(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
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

/// `k0_pass_header_inner`, called.
pub(super) unsafe extern "C" fn id833e3b689f823b3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v41: R<2>;
	let mut v93: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v110: u32;
	let mut v114: u64;
	let mut v117: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v135: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v140: R<2>;
	let mut v145: u32;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v280: u32;
	let mut v281: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v293: u64;
	let mut v297: u32;
	let mut v302: u64;
	let mut v303: u32;
	let mut v304: u64;
	let mut v307: u32;
	let mut v308: u64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v315: u32;
	let mut v316: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v335: u32;
	let mut v336: u64;
	let mut v339: u32;
	let mut v340: u64;
	let mut v343: u32;
	let mut v344: u64;
	let mut v347: u32;
	let mut v348: u64;
	let mut v351: u32;
	let mut v352: u64;
	let mut v355: u32;
	let mut v356: u64;
	let mut v359: u32;
	let mut v360: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v379: u32;
	let mut v380: u64;
	let mut v383: u32;
	let mut v384: u64;
	let mut v387: u32;
	let mut v388: u64;
	let mut v391: u32;
	let mut v392: u64;
	let mut v395: u32;
	let mut v396: u64;
	let mut v399: u32;
	let mut v400: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v407: u32;
	let mut v408: u64;
	let mut v411: u32;
	let mut v412: u64;
	let mut v415: u32;
	let mut v416: u64;
	let mut v419: u32;
	let mut v420: u64;
	let mut v423: u32;
	let mut v424: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v431: u32;
	let mut v432: u64;
	let mut v433: u32;
	let mut v434: u64;
	let mut v436: u64;
	let mut v440: u32;
	let mut v445: u64;
	let mut v446: u32;
	let mut v447: u64;
	let mut v450: u32;
	let mut v451: u64;
	let mut v454: u32;
	let mut v455: u64;
	let mut v458: u32;
	let mut v459: u64;
	let mut v462: u32;
	let mut v463: u64;
	let mut v466: u32;
	let mut v467: u64;
	let mut v470: u32;
	let mut v471: u64;
	let mut v474: u32;
	let mut v475: u64;
	let mut v478: u32;
	let mut v479: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v486: u32;
	let mut v487: u64;
	let mut v490: u32;
	let mut v491: u64;
	let mut v494: u32;
	let mut v495: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v502: u32;
	let mut v503: u64;
	let mut v506: u32;
	let mut v507: u64;
	let mut v510: u32;
	let mut v511: u64;
	let mut v514: u32;
	let mut v515: u64;
	let mut v518: u32;
	let mut v519: u64;
	let mut v522: u32;
	let mut v523: u64;
	let mut v526: u32;
	let mut v527: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v534: u32;
	let mut v535: u64;
	let mut v538: u32;
	let mut v539: u64;
	let mut v542: u32;
	let mut v543: u64;
	let mut v546: u32;
	let mut v547: u64;
	let mut v550: u32;
	let mut v551: u64;
	let mut v554: u32;
	let mut v555: u64;
	let mut v558: u32;
	let mut v559: u64;
	let mut v562: u32;
	let mut v563: u64;
	let mut v566: u32;
	let mut v567: u64;
	let mut v570: u32;
	let mut v571: u64;
	let mut v574: u32;
	let mut v575: u64;
	let mut v576: u32;
	let mut v577: u64;
	let mut v579: u64;
	let mut v583: u32;
	let mut v588: u64;
	let mut v589: u32;
	let mut v590: u64;
	let mut v593: u32;
	let mut v594: u64;
	let mut v597: u32;
	let mut v598: u64;
	let mut v601: u32;
	let mut v602: u64;
	let mut v605: u32;
	let mut v606: u64;
	let mut v609: u32;
	let mut v610: u64;
	let mut v613: u32;
	let mut v614: u64;
	let mut v617: u32;
	let mut v618: u64;
	let mut v621: u32;
	let mut v622: u64;
	let mut v625: u32;
	let mut v626: u64;
	let mut v629: u32;
	let mut v630: u64;
	let mut v633: u32;
	let mut v634: u64;
	let mut v637: u32;
	let mut v638: u64;
	let mut v641: u32;
	let mut v642: u64;
	let mut v645: u32;
	let mut v646: u64;
	let mut v649: u32;
	let mut v650: u64;
	let mut v653: u32;
	let mut v654: u64;
	let mut v657: u32;
	let mut v658: u64;
	let mut v661: u32;
	let mut v662: u64;
	let mut v665: u32;
	let mut v666: u64;
	let mut v669: u32;
	let mut v670: u64;
	let mut v673: u32;
	let mut v674: u64;
	let mut v677: u32;
	let mut v678: u64;
	let mut v681: u32;
	let mut v682: u64;
	let mut v685: u32;
	let mut v686: u64;
	let mut v689: u32;
	let mut v690: u64;
	let mut v693: u32;
	let mut v694: u64;
	let mut v697: u32;
	let mut v698: u64;
	let mut v701: u32;
	let mut v702: u64;
	let mut v705: u32;
	let mut v706: u64;
	let mut v709: u32;
	let mut v710: u64;
	let mut v713: u32;
	let mut v714: u64;
	let mut v717: u32;
	let mut v718: u64;
	let mut v719: u32;
	let mut v720: u64;
	let mut v722: u64;
	let mut v726: u32;
	let mut v731: u64;
	let mut v732: u32;
	let mut v733: u64;
	let mut v736: u32;
	let mut v737: u64;
	let mut v740: u32;
	let mut v741: u64;
	let mut v744: u32;
	let mut v745: u64;
	let mut v748: u32;
	let mut v749: u64;
	let mut v752: u32;
	let mut v753: u64;
	let mut v756: u32;
	let mut v757: u64;
	let mut v760: u32;
	let mut v761: u64;
	let mut v764: u32;
	let mut v765: u64;
	let mut v768: u32;
	let mut v769: u64;
	let mut v772: u32;
	let mut v773: u64;
	let mut v776: u32;
	let mut v777: u64;
	let mut v780: u32;
	let mut v781: u64;
	let mut v784: u32;
	let mut v785: u64;
	let mut v788: u32;
	let mut v789: u64;
	let mut v792: u32;
	let mut v793: u64;
	let mut v796: u32;
	let mut v797: u64;
	let mut v800: u32;
	let mut v801: u64;
	let mut v804: u32;
	let mut v805: u64;
	let mut v808: u32;
	let mut v809: u64;
	let mut v812: u32;
	let mut v813: u64;
	let mut v816: u32;
	let mut v817: u64;
	let mut v820: u32;
	let mut v821: u64;
	let mut v824: u32;
	let mut v825: u64;
	let mut v828: u32;
	let mut v829: u64;
	let mut v832: u32;
	let mut v833: u64;
	let mut v836: u32;
	let mut v837: u64;
	let mut v840: u32;
	let mut v841: u64;
	let mut v844: u32;
	let mut v845: u64;
	let mut v848: u32;
	let mut v849: u64;
	let mut v852: u32;
	let mut v853: u64;
	let mut v856: u32;
	let mut v857: u64;
	let mut v860: u32;
	let mut v861: u64;
	let mut v862: u32;
	let mut v863: u64;
	let mut v865: u64;
	let mut v869: u32;
	let mut v874: u64;
	let mut v875: u32;
	let mut v876: u64;
	let mut v879: u32;
	let mut v880: u64;
	let mut v883: u32;
	let mut v884: u64;
	let mut v887: u32;
	let mut v888: u64;
	let mut v891: u32;
	let mut v892: u64;
	let mut v895: u32;
	let mut v896: u64;
	let mut v899: u32;
	let mut v900: u64;
	let mut v903: u32;
	let mut v904: u64;
	let mut v907: u32;
	let mut v908: u64;
	let mut v911: u32;
	let mut v912: u64;
	let mut v915: u32;
	let mut v916: u64;
	let mut v919: u32;
	let mut v920: u64;
	let mut v923: u32;
	let mut v924: u64;
	let mut v927: u32;
	let mut v928: u64;
	let mut v931: u32;
	let mut v932: u64;
	let mut v935: u32;
	let mut v936: u64;
	let mut v939: u32;
	let mut v940: u64;
	let mut v943: u32;
	let mut v944: u64;
	let mut v947: u32;
	let mut v948: u64;
	let mut v951: u32;
	let mut v952: u64;
	let mut v955: u32;
	let mut v956: u64;
	let mut v959: u32;
	let mut v960: u64;
	let mut v963: u32;
	let mut v964: u64;
	let mut v967: u32;
	let mut v968: u64;
	let mut v971: u32;
	let mut v972: u64;
	let mut v975: u32;
	let mut v976: u64;
	let mut v979: u32;
	let mut v980: u64;
	let mut v983: u32;
	let mut v984: u64;
	let mut v987: u32;
	let mut v988: u64;
	let mut v991: u32;
	let mut v992: u64;
	let mut v995: u32;
	let mut v996: u64;
	let mut v999: u32;
	let mut v1000: u64;
	let mut v1003: u32;
	let mut v1004: u64;
	let mut v1005: u32;
	let mut v1006: u64;
	let mut v1008: u64;
	let mut v1012: u32;
	let mut v1017: u64;
	let mut v1018: u32;
	let mut v1019: u64;
	let mut v1022: u32;
	let mut v1023: u64;
	let mut v1026: u32;
	let mut v1027: u64;
	let mut v1030: u32;
	let mut v1031: u64;
	let mut v1034: u32;
	let mut v1035: u64;
	let mut v1038: u32;
	let mut v1039: u64;
	let mut v1042: u32;
	let mut v1043: u64;
	let mut v1046: u32;
	let mut v1047: u64;
	let mut v1050: u32;
	let mut v1051: u64;
	let mut v1054: u32;
	let mut v1055: u64;
	let mut v1058: u32;
	let mut v1059: u64;
	let mut v1062: u32;
	let mut v1063: u64;
	let mut v1066: u32;
	let mut v1067: u64;
	let mut v1070: u32;
	let mut v1071: u64;
	let mut v1074: u32;
	let mut v1075: u64;
	let mut v1078: u32;
	let mut v1079: u64;
	let mut v1082: u32;
	let mut v1083: u64;
	let mut v1086: u32;
	let mut v1087: u64;
	let mut v1090: u32;
	let mut v1091: u64;
	let mut v1094: u32;
	let mut v1095: u64;
	let mut v1098: u32;
	let mut v1099: u64;
	let mut v1102: u32;
	let mut v1103: u64;
	let mut v1106: u32;
	let mut v1107: u64;
	let mut v1110: u32;
	let mut v1111: u64;
	let mut v1114: u32;
	let mut v1115: u64;
	let mut v1118: u32;
	let mut v1119: u64;
	let mut v1122: u32;
	let mut v1123: u64;
	let mut v1126: u32;
	let mut v1127: u64;
	let mut v1130: u32;
	let mut v1131: u64;
	let mut v1134: u32;
	let mut v1135: u64;
	let mut v1138: u32;
	let mut v1139: u64;
	let mut v1142: u32;
	let mut v1143: u64;
	let mut v1146: u32;
	let mut v1147: u64;
	let mut v1148: u32;
	let mut v1149: u64;
	let mut v1151: u64;
	let mut v1155: u32;
	let mut v1160: u64;
	let mut v1161: u32;
	let mut v1162: u64;
	let mut v1165: u32;
	let mut v1166: u64;
	let mut v1169: u32;
	let mut v1170: u64;
	let mut v1173: u32;
	let mut v1174: u64;
	let mut v1177: u32;
	let mut v1178: u64;
	let mut v1181: u32;
	let mut v1182: u64;
	let mut v1185: u32;
	let mut v1186: u64;
	let mut v1189: u32;
	let mut v1190: u64;
	let mut v1193: u32;
	let mut v1194: u64;
	let mut v1197: u32;
	let mut v1198: u64;
	let mut v1201: u32;
	let mut v1202: u64;
	let mut v1205: u32;
	let mut v1206: u64;
	let mut v1209: u32;
	let mut v1210: u64;
	let mut v1213: u32;
	let mut v1214: u64;
	let mut v1217: u32;
	let mut v1218: u64;
	let mut v1221: u32;
	let mut v1222: u64;
	let mut v1225: u32;
	let mut v1226: u64;
	let mut v1229: u32;
	let mut v1230: u64;
	let mut v1233: u32;
	let mut v1234: u64;
	let mut v1237: u32;
	let mut v1238: u64;
	let mut v1241: u32;
	let mut v1242: u64;
	let mut v1245: u32;
	let mut v1246: u64;
	let mut v1249: u32;
	let mut v1250: u64;
	let mut v1253: u32;
	let mut v1254: u64;
	let mut v1257: u32;
	let mut v1258: u64;
	let mut v1261: u32;
	let mut v1262: u64;
	let mut v1265: u32;
	let mut v1266: u64;
	let mut v1269: u32;
	let mut v1270: u64;
	let mut v1273: u32;
	let mut v1274: u64;
	let mut v1277: u32;
	let mut v1278: u64;
	let mut v1281: u32;
	let mut v1282: u64;
	let mut v1285: u32;
	let mut v1286: u64;
	let mut v1289: u32;
	let mut v1290: u64;
	let mut v1291: u32;
	let mut v1292: u64;
	let mut v1294: u64;
	let mut v1298: u32;
	let mut v1303: u64;
	let mut v1304: u32;
	let mut v1305: u64;
	let mut v1308: u32;
	let mut v1309: u64;
	let mut v1312: u32;
	let mut v1313: u64;
	let mut v1316: u32;
	let mut v1317: u64;
	let mut v1320: u32;
	let mut v1321: u64;
	let mut v1324: u32;
	let mut v1325: u64;
	let mut v1328: u32;
	let mut v1329: u64;
	let mut v1332: u32;
	let mut v1333: u64;
	let mut v1336: u32;
	let mut v1337: u64;
	let mut v1340: u32;
	let mut v1341: u64;
	let mut v1344: u32;
	let mut v1345: u64;
	let mut v1348: u32;
	let mut v1349: u64;
	let mut v1352: u32;
	let mut v1353: u64;
	let mut v1356: u32;
	let mut v1357: u64;
	let mut v1360: u32;
	let mut v1361: u64;
	let mut v1364: u32;
	let mut v1365: u64;
	let mut v1368: u32;
	let mut v1369: u64;
	let mut v1372: u32;
	let mut v1373: u64;
	let mut v1376: u32;
	let mut v1377: u64;
	let mut v1380: u32;
	let mut v1381: u64;
	let mut v1384: u32;
	let mut v1385: u64;
	let mut v1388: u32;
	let mut v1389: u64;
	let mut v1392: u32;
	let mut v1393: u64;
	let mut v1396: u32;
	let mut v1397: u64;
	let mut v1400: u32;
	let mut v1401: u64;
	let mut v1404: u32;
	let mut v1405: u64;
	let mut v1408: u32;
	let mut v1409: u64;
	let mut v1412: u32;
	let mut v1413: u64;
	let mut v1416: u32;
	let mut v1417: u64;
	let mut v1420: u32;
	let mut v1421: u64;
	let mut v1424: u32;
	let mut v1425: u64;
	let mut v1428: u32;
	let mut v1429: u64;
	let mut v1432: u32;
	let mut v1433: u64;
	let mut v1434: u32;
	let mut v1435: u64;
	let mut v1437: u64;
	v41 = k;
	v93 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3 as u64)) as *const u32).read_unaligned();
	v97 = (fp as u64).wrapping_add(7936);
	v98 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v41[0], v41[1], v97.wrapping_sub(v98));
	v101 = fla((fp as u64).wrapping_add(7936), 176);
	v102 = (l64(v101)[first(&v41) & 7] as u64);
	core::ptr::copy((v102 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	v105 = (((v97.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v106 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v41[0], v41[1], a27);
	if ((v106 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v110 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v41[0], v41[1], v106);
			v114 = a1.wrapping_add((((v106.wrapping_mul(v93) as u64)).wrapping_mul(4u64)));
			v117 = a2.wrapping_add(((v106.wrapping_mul(v95) as u64)));
			v123 = ((v106.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v124 = a4.wrapping_add(v123);
			v125 = a5.wrapping_add(v123);
			v127 = (((v125.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v128 = (v127 != 0u32);
			if v128 {
				v135 = v128;
				break 'b5;
			} else {
				v132 = (((v125.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v133 = (v132 != 0u32);
				v135 = v133;
				break 'b5;
			}
		}
		if v135 {
			return ;
		} else {
			v140 = add_r(splat(a27.wrapping_sub(v110).wrapping_mul(8u32) as u32), a28);
			v145 = (((v124.wrapping_add((((0u32.wrapping_add(v96) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v147 = cge_r(v140, splat(v145 as u32));
			v148 = and_r(v41, v147);
			v149 = bic_r(v41, v148);
			v150 = any(&v149);
			if v150 {
				'b12: {
					v152 = v117.wrapping_add(16u64);
					v153 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v153.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v159 = v114.wrapping_add(16u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v160);
						(((v161.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v164 = (((v159 as u64)) as *const u32).read_unaligned();
						v165 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v164);
						(((v165.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v168 = (((v159 as u64)) as *const u32).read_unaligned();
						v169 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v168);
						(((v169.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v172 = (((v159 as u64)) as *const u32).read_unaligned();
						v173 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v172);
						(((v173.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v176 = (((v159 as u64)) as *const u32).read_unaligned();
						v177 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v176);
						(((v177.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v180 = (((v159 as u64)) as *const u32).read_unaligned();
						v181 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v180);
						(((v181.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v184 = (((v159 as u64)) as *const u32).read_unaligned();
						v185 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v184);
						(((v185.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v188 = (((v159 as u64)) as *const u32).read_unaligned();
						v189 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v188);
						(((v189.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v192 = (((v159 as u64)) as *const u32).read_unaligned();
						v193 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v192);
						(((v193.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v196 = (((v159 as u64)) as *const u32).read_unaligned();
						v197 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v196);
						(((v197.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v200 = (((v159 as u64)) as *const u32).read_unaligned();
						v201 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v200);
						(((v201.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v204 = (((v159 as u64)) as *const u32).read_unaligned();
						v205 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v204);
						(((v205.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v208 = (((v159 as u64)) as *const u32).read_unaligned();
						v209 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v208);
						(((v209.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v212 = (((v159 as u64)) as *const u32).read_unaligned();
						v213 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v212);
						(((v213.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v216 = (((v159 as u64)) as *const u32).read_unaligned();
						v217 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v216);
						(((v217.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v220 = (((v159 as u64)) as *const u32).read_unaligned();
						v221 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v220);
						(((v221.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v224 = (((v159 as u64)) as *const u32).read_unaligned();
						v225 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v224);
						(((v225.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v228 = (((v159 as u64)) as *const u32).read_unaligned();
						v229 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v228);
						(((v229.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v232 = (((v159 as u64)) as *const u32).read_unaligned();
						v233 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v232);
						(((v233.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v236 = (((v159 as u64)) as *const u32).read_unaligned();
						v237 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v236);
						(((v237.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v240 = (((v159 as u64)) as *const u32).read_unaligned();
						v241 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v240);
						(((v241.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v244 = (((v159 as u64)) as *const u32).read_unaligned();
						v245 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v244);
						(((v245.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v248 = (((v159 as u64)) as *const u32).read_unaligned();
						v249 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v248);
						(((v249.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v252 = (((v159 as u64)) as *const u32).read_unaligned();
						v253 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v252);
						(((v253.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v256 = (((v159 as u64)) as *const u32).read_unaligned();
						v257 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v256);
						(((v257.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v260 = (((v159 as u64)) as *const u32).read_unaligned();
						v261 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v260);
						(((v261.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v264 = (((v159 as u64)) as *const u32).read_unaligned();
						v265 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v264);
						(((v265.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v268 = (((v159 as u64)) as *const u32).read_unaligned();
						v269 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v268);
						(((v269.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v272 = (((v159 as u64)) as *const u32).read_unaligned();
						v273 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v272);
						(((v273.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v276 = (((v159 as u64)) as *const u32).read_unaligned();
						v277 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v276);
						(((v277.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v280 = (((v159 as u64)) as *const u32).read_unaligned();
						v281 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v280);
						(((v281.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v284 = (((v159 as u64)) as *const u32).read_unaligned();
						v285 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v284);
						(((v285.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v288 = (((v159 as u64)) as *const u32).read_unaligned();
						v289 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v288);
						v290 = (((v159 as u64)) as *const u32).read_unaligned();
						v291 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v149[0], v149[1], v105, v290);
						v293 = (((v291.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20480), v149[0], v149[1], v289, v293);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v297 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v297.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						v302 = v114.wrapping_add(20u64);
						v303 = (((v302 as u64)) as *const u32).read_unaligned();
						v304 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v303);
						(((v304.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v307 = (((v302 as u64)) as *const u32).read_unaligned();
						v308 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v307);
						(((v308.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v311 = (((v302 as u64)) as *const u32).read_unaligned();
						v312 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v311);
						(((v312.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v315 = (((v302 as u64)) as *const u32).read_unaligned();
						v316 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v315);
						(((v316.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v319 = (((v302 as u64)) as *const u32).read_unaligned();
						v320 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v319);
						(((v320.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v323 = (((v302 as u64)) as *const u32).read_unaligned();
						v324 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v323);
						(((v324.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v327 = (((v302 as u64)) as *const u32).read_unaligned();
						v328 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v327);
						(((v328.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v331 = (((v302 as u64)) as *const u32).read_unaligned();
						v332 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v331);
						(((v332.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v335 = (((v302 as u64)) as *const u32).read_unaligned();
						v336 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v335);
						(((v336.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v339 = (((v302 as u64)) as *const u32).read_unaligned();
						v340 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v339);
						(((v340.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v343 = (((v302 as u64)) as *const u32).read_unaligned();
						v344 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v343);
						(((v344.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v347 = (((v302 as u64)) as *const u32).read_unaligned();
						v348 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v347);
						(((v348.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v351 = (((v302 as u64)) as *const u32).read_unaligned();
						v352 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v351);
						(((v352.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v355 = (((v302 as u64)) as *const u32).read_unaligned();
						v356 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v355);
						(((v356.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v359 = (((v302 as u64)) as *const u32).read_unaligned();
						v360 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v359);
						(((v360.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v363 = (((v302 as u64)) as *const u32).read_unaligned();
						v364 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v363);
						(((v364.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v367 = (((v302 as u64)) as *const u32).read_unaligned();
						v368 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v367);
						(((v368.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v371 = (((v302 as u64)) as *const u32).read_unaligned();
						v372 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v371);
						(((v372.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v375 = (((v302 as u64)) as *const u32).read_unaligned();
						v376 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v375);
						(((v376.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v379 = (((v302 as u64)) as *const u32).read_unaligned();
						v380 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v379);
						(((v380.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v383 = (((v302 as u64)) as *const u32).read_unaligned();
						v384 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v383);
						(((v384.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v387 = (((v302 as u64)) as *const u32).read_unaligned();
						v388 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v387);
						(((v388.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v391 = (((v302 as u64)) as *const u32).read_unaligned();
						v392 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v391);
						(((v392.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v395 = (((v302 as u64)) as *const u32).read_unaligned();
						v396 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v395);
						(((v396.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v399 = (((v302 as u64)) as *const u32).read_unaligned();
						v400 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v399);
						(((v400.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v403 = (((v302 as u64)) as *const u32).read_unaligned();
						v404 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v403);
						(((v404.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v407 = (((v302 as u64)) as *const u32).read_unaligned();
						v408 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v407);
						(((v408.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v411 = (((v302 as u64)) as *const u32).read_unaligned();
						v412 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v411);
						(((v412.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v415 = (((v302 as u64)) as *const u32).read_unaligned();
						v416 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v415);
						(((v416.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v419 = (((v302 as u64)) as *const u32).read_unaligned();
						v420 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v419);
						(((v420.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v423 = (((v302 as u64)) as *const u32).read_unaligned();
						v424 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v423);
						(((v424.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v427 = (((v302 as u64)) as *const u32).read_unaligned();
						v428 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v427);
						(((v428.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v431 = (((v302 as u64)) as *const u32).read_unaligned();
						v432 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v431);
						v433 = (((v302 as u64)) as *const u32).read_unaligned();
						v434 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v149[0], v149[1], v105, v433);
						v436 = (((v434.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20480), v149[0], v149[1], v432, v436);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v440 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v440.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						v445 = v114.wrapping_add(24u64);
						v446 = (((v445 as u64)) as *const u32).read_unaligned();
						v447 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v446);
						(((v447.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v450 = (((v445 as u64)) as *const u32).read_unaligned();
						v451 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v450);
						(((v451.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v454 = (((v445 as u64)) as *const u32).read_unaligned();
						v455 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v454);
						(((v455.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v458 = (((v445 as u64)) as *const u32).read_unaligned();
						v459 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v458);
						(((v459.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v462 = (((v445 as u64)) as *const u32).read_unaligned();
						v463 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v462);
						(((v463.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v466 = (((v445 as u64)) as *const u32).read_unaligned();
						v467 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v466);
						(((v467.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v470 = (((v445 as u64)) as *const u32).read_unaligned();
						v471 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v470);
						(((v471.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v474 = (((v445 as u64)) as *const u32).read_unaligned();
						v475 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v474);
						(((v475.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v478 = (((v445 as u64)) as *const u32).read_unaligned();
						v479 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v478);
						(((v479.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v482 = (((v445 as u64)) as *const u32).read_unaligned();
						v483 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v482);
						(((v483.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v486 = (((v445 as u64)) as *const u32).read_unaligned();
						v487 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v486);
						(((v487.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v490 = (((v445 as u64)) as *const u32).read_unaligned();
						v491 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v490);
						(((v491.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v494 = (((v445 as u64)) as *const u32).read_unaligned();
						v495 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v494);
						(((v495.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v498 = (((v445 as u64)) as *const u32).read_unaligned();
						v499 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v498);
						(((v499.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v502 = (((v445 as u64)) as *const u32).read_unaligned();
						v503 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v502);
						(((v503.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v506 = (((v445 as u64)) as *const u32).read_unaligned();
						v507 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v506);
						(((v507.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v510 = (((v445 as u64)) as *const u32).read_unaligned();
						v511 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v510);
						(((v511.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v514 = (((v445 as u64)) as *const u32).read_unaligned();
						v515 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v514);
						(((v515.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v518 = (((v445 as u64)) as *const u32).read_unaligned();
						v519 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v518);
						(((v519.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v522 = (((v445 as u64)) as *const u32).read_unaligned();
						v523 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v522);
						(((v523.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v526 = (((v445 as u64)) as *const u32).read_unaligned();
						v527 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v526);
						(((v527.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v530 = (((v445 as u64)) as *const u32).read_unaligned();
						v531 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v530);
						(((v531.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v534 = (((v445 as u64)) as *const u32).read_unaligned();
						v535 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v534);
						(((v535.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v538 = (((v445 as u64)) as *const u32).read_unaligned();
						v539 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v538);
						(((v539.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v542 = (((v445 as u64)) as *const u32).read_unaligned();
						v543 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v542);
						(((v543.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v546 = (((v445 as u64)) as *const u32).read_unaligned();
						v547 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v546);
						(((v547.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v550 = (((v445 as u64)) as *const u32).read_unaligned();
						v551 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v550);
						(((v551.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v554 = (((v445 as u64)) as *const u32).read_unaligned();
						v555 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v554);
						(((v555.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v558 = (((v445 as u64)) as *const u32).read_unaligned();
						v559 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v558);
						(((v559.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v562 = (((v445 as u64)) as *const u32).read_unaligned();
						v563 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v562);
						(((v563.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v566 = (((v445 as u64)) as *const u32).read_unaligned();
						v567 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v566);
						(((v567.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v570 = (((v445 as u64)) as *const u32).read_unaligned();
						v571 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v570);
						(((v571.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v574 = (((v445 as u64)) as *const u32).read_unaligned();
						v575 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v574);
						v576 = (((v445 as u64)) as *const u32).read_unaligned();
						v577 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v149[0], v149[1], v105, v576);
						v579 = (((v577.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20480), v149[0], v149[1], v575, v579);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v583 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v583.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						v588 = v114.wrapping_add(28u64);
						v589 = (((v588 as u64)) as *const u32).read_unaligned();
						v590 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v589);
						(((v590.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v593 = (((v588 as u64)) as *const u32).read_unaligned();
						v594 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v593);
						(((v594.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v597 = (((v588 as u64)) as *const u32).read_unaligned();
						v598 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v597);
						(((v598.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v601 = (((v588 as u64)) as *const u32).read_unaligned();
						v602 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v601);
						(((v602.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v605 = (((v588 as u64)) as *const u32).read_unaligned();
						v606 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v605);
						(((v606.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v609 = (((v588 as u64)) as *const u32).read_unaligned();
						v610 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v609);
						(((v610.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v613 = (((v588 as u64)) as *const u32).read_unaligned();
						v614 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v613);
						(((v614.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v617 = (((v588 as u64)) as *const u32).read_unaligned();
						v618 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v617);
						(((v618.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v621 = (((v588 as u64)) as *const u32).read_unaligned();
						v622 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v621);
						(((v622.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v625 = (((v588 as u64)) as *const u32).read_unaligned();
						v626 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v625);
						(((v626.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v629 = (((v588 as u64)) as *const u32).read_unaligned();
						v630 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v629);
						(((v630.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v633 = (((v588 as u64)) as *const u32).read_unaligned();
						v634 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v633);
						(((v634.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v637 = (((v588 as u64)) as *const u32).read_unaligned();
						v638 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v637);
						(((v638.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v641 = (((v588 as u64)) as *const u32).read_unaligned();
						v642 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v641);
						(((v642.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v645 = (((v588 as u64)) as *const u32).read_unaligned();
						v646 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v645);
						(((v646.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v649 = (((v588 as u64)) as *const u32).read_unaligned();
						v650 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v649);
						(((v650.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v653 = (((v588 as u64)) as *const u32).read_unaligned();
						v654 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v653);
						(((v654.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v657 = (((v588 as u64)) as *const u32).read_unaligned();
						v658 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v657);
						(((v658.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v661 = (((v588 as u64)) as *const u32).read_unaligned();
						v662 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v661);
						(((v662.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v665 = (((v588 as u64)) as *const u32).read_unaligned();
						v666 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v665);
						(((v666.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v669 = (((v588 as u64)) as *const u32).read_unaligned();
						v670 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v669);
						(((v670.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v673 = (((v588 as u64)) as *const u32).read_unaligned();
						v674 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v673);
						(((v674.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v677 = (((v588 as u64)) as *const u32).read_unaligned();
						v678 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v677);
						(((v678.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v681 = (((v588 as u64)) as *const u32).read_unaligned();
						v682 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v681);
						(((v682.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v685 = (((v588 as u64)) as *const u32).read_unaligned();
						v686 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v685);
						(((v686.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v689 = (((v588 as u64)) as *const u32).read_unaligned();
						v690 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v689);
						(((v690.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v693 = (((v588 as u64)) as *const u32).read_unaligned();
						v694 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v693);
						(((v694.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v697 = (((v588 as u64)) as *const u32).read_unaligned();
						v698 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v697);
						(((v698.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v701 = (((v588 as u64)) as *const u32).read_unaligned();
						v702 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v701);
						(((v702.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v705 = (((v588 as u64)) as *const u32).read_unaligned();
						v706 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v705);
						(((v706.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v709 = (((v588 as u64)) as *const u32).read_unaligned();
						v710 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v709);
						(((v710.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v713 = (((v588 as u64)) as *const u32).read_unaligned();
						v714 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v713);
						(((v714.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v717 = (((v588 as u64)) as *const u32).read_unaligned();
						v718 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v717);
						v719 = (((v588 as u64)) as *const u32).read_unaligned();
						v720 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v149[0], v149[1], v105, v719);
						v722 = (((v720.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20480), v149[0], v149[1], v718, v722);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v726 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v726.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						v731 = v114.wrapping_add(32u64);
						v732 = (((v731 as u64)) as *const u32).read_unaligned();
						v733 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v732);
						(((v733.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v736 = (((v731 as u64)) as *const u32).read_unaligned();
						v737 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v736);
						(((v737.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v740 = (((v731 as u64)) as *const u32).read_unaligned();
						v741 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v740);
						(((v741.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v744 = (((v731 as u64)) as *const u32).read_unaligned();
						v745 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v744);
						(((v745.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v748 = (((v731 as u64)) as *const u32).read_unaligned();
						v749 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v748);
						(((v749.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v752 = (((v731 as u64)) as *const u32).read_unaligned();
						v753 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v752);
						(((v753.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v756 = (((v731 as u64)) as *const u32).read_unaligned();
						v757 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v756);
						(((v757.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v760 = (((v731 as u64)) as *const u32).read_unaligned();
						v761 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v760);
						(((v761.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v764 = (((v731 as u64)) as *const u32).read_unaligned();
						v765 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v764);
						(((v765.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v768 = (((v731 as u64)) as *const u32).read_unaligned();
						v769 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v768);
						(((v769.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v772 = (((v731 as u64)) as *const u32).read_unaligned();
						v773 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v772);
						(((v773.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v776 = (((v731 as u64)) as *const u32).read_unaligned();
						v777 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v776);
						(((v777.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v780 = (((v731 as u64)) as *const u32).read_unaligned();
						v781 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v780);
						(((v781.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v784 = (((v731 as u64)) as *const u32).read_unaligned();
						v785 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v784);
						(((v785.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v788 = (((v731 as u64)) as *const u32).read_unaligned();
						v789 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v788);
						(((v789.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v792 = (((v731 as u64)) as *const u32).read_unaligned();
						v793 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v792);
						(((v793.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v796 = (((v731 as u64)) as *const u32).read_unaligned();
						v797 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v796);
						(((v797.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v800 = (((v731 as u64)) as *const u32).read_unaligned();
						v801 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v800);
						(((v801.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v804 = (((v731 as u64)) as *const u32).read_unaligned();
						v805 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v804);
						(((v805.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v808 = (((v731 as u64)) as *const u32).read_unaligned();
						v809 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v808);
						(((v809.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v812 = (((v731 as u64)) as *const u32).read_unaligned();
						v813 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v812);
						(((v813.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v816 = (((v731 as u64)) as *const u32).read_unaligned();
						v817 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v816);
						(((v817.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v820 = (((v731 as u64)) as *const u32).read_unaligned();
						v821 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v820);
						(((v821.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v824 = (((v731 as u64)) as *const u32).read_unaligned();
						v825 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v824);
						(((v825.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v828 = (((v731 as u64)) as *const u32).read_unaligned();
						v829 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v828);
						(((v829.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v832 = (((v731 as u64)) as *const u32).read_unaligned();
						v833 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v832);
						(((v833.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v836 = (((v731 as u64)) as *const u32).read_unaligned();
						v837 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v836);
						(((v837.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v840 = (((v731 as u64)) as *const u32).read_unaligned();
						v841 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v840);
						(((v841.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v844 = (((v731 as u64)) as *const u32).read_unaligned();
						v845 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v844);
						(((v845.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v848 = (((v731 as u64)) as *const u32).read_unaligned();
						v849 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v848);
						(((v849.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v852 = (((v731 as u64)) as *const u32).read_unaligned();
						v853 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v852);
						(((v853.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v856 = (((v731 as u64)) as *const u32).read_unaligned();
						v857 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v856);
						(((v857.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v860 = (((v731 as u64)) as *const u32).read_unaligned();
						v861 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v860);
						v862 = (((v731 as u64)) as *const u32).read_unaligned();
						v863 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v149[0], v149[1], v105, v862);
						v865 = (((v863.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20480), v149[0], v149[1], v861, v865);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v869 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v869.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						v874 = v114.wrapping_add(36u64);
						v875 = (((v874 as u64)) as *const u32).read_unaligned();
						v876 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v875);
						(((v876.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v879 = (((v874 as u64)) as *const u32).read_unaligned();
						v880 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v879);
						(((v880.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v883 = (((v874 as u64)) as *const u32).read_unaligned();
						v884 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v883);
						(((v884.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v887 = (((v874 as u64)) as *const u32).read_unaligned();
						v888 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v887);
						(((v888.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v891 = (((v874 as u64)) as *const u32).read_unaligned();
						v892 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v891);
						(((v892.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v895 = (((v874 as u64)) as *const u32).read_unaligned();
						v896 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v895);
						(((v896.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v899 = (((v874 as u64)) as *const u32).read_unaligned();
						v900 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v899);
						(((v900.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v903 = (((v874 as u64)) as *const u32).read_unaligned();
						v904 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v903);
						(((v904.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v907 = (((v874 as u64)) as *const u32).read_unaligned();
						v908 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v907);
						(((v908.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
						v911 = (((v874 as u64)) as *const u32).read_unaligned();
						v912 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v911);
						(((v912.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v915 = (((v874 as u64)) as *const u32).read_unaligned();
						v916 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v915);
						(((v916.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v919 = (((v874 as u64)) as *const u32).read_unaligned();
						v920 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v919);
						(((v920.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v923 = (((v874 as u64)) as *const u32).read_unaligned();
						v924 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v923);
						(((v924.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v927 = (((v874 as u64)) as *const u32).read_unaligned();
						v928 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v927);
						(((v928.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v931 = (((v874 as u64)) as *const u32).read_unaligned();
						v932 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v931);
						(((v932.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v935 = (((v874 as u64)) as *const u32).read_unaligned();
						v936 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v935);
						(((v936.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v939 = (((v874 as u64)) as *const u32).read_unaligned();
						v940 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v939);
						(((v940.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v943 = (((v874 as u64)) as *const u32).read_unaligned();
						v944 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v943);
						(((v944.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v947 = (((v874 as u64)) as *const u32).read_unaligned();
						v948 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v947);
						(((v948.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v951 = (((v874 as u64)) as *const u32).read_unaligned();
						v952 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v951);
						(((v952.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v955 = (((v874 as u64)) as *const u32).read_unaligned();
						v956 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v955);
						(((v956.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v959 = (((v874 as u64)) as *const u32).read_unaligned();
						v960 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v959);
						(((v960.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v963 = (((v874 as u64)) as *const u32).read_unaligned();
						v964 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v963);
						(((v964.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v967 = (((v874 as u64)) as *const u32).read_unaligned();
						v968 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v967);
						(((v968.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v971 = (((v874 as u64)) as *const u32).read_unaligned();
						v972 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v971);
						(((v972.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v975 = (((v874 as u64)) as *const u32).read_unaligned();
						v976 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v975);
						(((v976.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v979 = (((v874 as u64)) as *const u32).read_unaligned();
						v980 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v979);
						(((v980.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v983 = (((v874 as u64)) as *const u32).read_unaligned();
						v984 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v983);
						(((v984.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v987 = (((v874 as u64)) as *const u32).read_unaligned();
						v988 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v987);
						(((v988.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v991 = (((v874 as u64)) as *const u32).read_unaligned();
						v992 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v991);
						(((v992.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v995 = (((v874 as u64)) as *const u32).read_unaligned();
						v996 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v995);
						(((v996.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v999 = (((v874 as u64)) as *const u32).read_unaligned();
						v1000 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v999);
						(((v1000.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1003 = (((v874 as u64)) as *const u32).read_unaligned();
						v1004 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1003);
						v1005 = (((v874 as u64)) as *const u32).read_unaligned();
						v1006 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v149[0], v149[1], v105, v1005);
						v1008 = (((v1006.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20480), v149[0], v149[1], v1004, v1008);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1012 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v1012.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						v1017 = v114.wrapping_add(40u64);
						v1018 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1019 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1018);
						(((v1019.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1022 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1023 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1022);
						(((v1023.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1026 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1027 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1026);
						(((v1027.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1030 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1031 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1030);
						(((v1031.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1034 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1035 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1034);
						(((v1035.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1038 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1039 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1038);
						(((v1039.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1042 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1043 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1042);
						(((v1043.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1046 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1047 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1046);
						(((v1047.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1050 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1051 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1050);
						(((v1051.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1054 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1055 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1054);
						(((v1055.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1058 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1059 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1058);
						(((v1059.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1062 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1063 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1062);
						(((v1063.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1066 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1067 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1066);
						(((v1067.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1070 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1071 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1070);
						(((v1071.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1074 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1075 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1074);
						(((v1075.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1078 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1079 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1078);
						(((v1079.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1082 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1083 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1082);
						(((v1083.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1086 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1087 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1086);
						(((v1087.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1090 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1091 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1090);
						(((v1091.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1094 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1095 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1094);
						(((v1095.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1098 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1099 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1098);
						(((v1099.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1102 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1103 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1102);
						(((v1103.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1106 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1107 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1106);
						(((v1107.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1110 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1111 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1110);
						(((v1111.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1114 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1115 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1114);
						(((v1115.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1118 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1119 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1118);
						(((v1119.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1122 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1123 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1122);
						(((v1123.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1126 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1127 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1126);
						(((v1127.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1130 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1131 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1130);
						(((v1131.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1134 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1135 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1134);
						(((v1135.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1138 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1139 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1138);
						(((v1139.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1142 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1143 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1142);
						(((v1143.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1146 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1147 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1146);
						v1148 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1149 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v149[0], v149[1], v105, v1148);
						v1151 = (((v1149.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20480), v149[0], v149[1], v1147, v1151);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				'b33: {
					v1155 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v1155.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
						v1160 = v114.wrapping_add(44u64);
						v1161 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1162 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1161);
						(((v1162.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1165 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1166 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1165);
						(((v1166.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1169 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1170 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1169);
						(((v1170.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1173 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1174 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1173);
						(((v1174.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1177 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1178 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1177);
						(((v1178.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1181 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1182 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1181);
						(((v1182.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1185 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1186 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1185);
						(((v1186.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1189 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1190 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1189);
						(((v1190.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1193 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1194 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1193);
						(((v1194.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1197 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1198 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1197);
						(((v1198.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1201 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1202 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1201);
						(((v1202.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1205 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1206 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1205);
						(((v1206.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1209 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1210 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1209);
						(((v1210.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1213 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1214 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1213);
						(((v1214.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1217 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1218 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1217);
						(((v1218.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1221 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1222 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1221);
						(((v1222.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1225 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1226 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1225);
						(((v1226.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1229 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1230 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1229);
						(((v1230.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1233 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1234 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1233);
						(((v1234.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1237 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1238 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1237);
						(((v1238.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1241 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1242 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1241);
						(((v1242.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1245 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1246 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1245);
						(((v1246.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1249 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1250 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1249);
						(((v1250.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1253 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1254 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1253);
						(((v1254.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1257 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1258 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1257);
						(((v1258.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1261 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1262 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1261);
						(((v1262.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1265 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1266 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1265);
						(((v1266.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1269 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1270 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1269);
						(((v1270.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1273 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1274 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1273);
						(((v1274.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1277 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1278 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1277);
						(((v1278.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1281 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1282 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1281);
						(((v1282.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1285 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1286 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1285);
						(((v1286.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1289 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1290 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1289);
						v1291 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1292 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v149[0], v149[1], v105, v1291);
						v1294 = (((v1292.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20480), v149[0], v149[1], v1290, v1294);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v1298 = (((v152 as u64)) as *const u32).read_unaligned();
				if ((((v1298.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
					v1303 = v114.wrapping_add(48u64);
					v1304 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1305 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1304);
					(((v1305.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v1308 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1309 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1308);
					(((v1309.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1312 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1313 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1312);
					(((v1313.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1316 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1317 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1316);
					(((v1317.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1320 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1321 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1320);
					(((v1321.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1324 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1325 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1324);
					(((v1325.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1328 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1329 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1328);
					(((v1329.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1332 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1333 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1332);
					(((v1333.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1336 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1337 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1336);
					(((v1337.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1340 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1341 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1340);
					(((v1341.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1344 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1345 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1344);
					(((v1345.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1348 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1349 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1348);
					(((v1349.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1352 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1353 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1352);
					(((v1353.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v1356 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1357 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1356);
					(((v1357.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v1360 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1361 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1360);
					(((v1361.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1364 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1365 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1364);
					(((v1365.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1368 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1369 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1368);
					(((v1369.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1372 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1373 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1372);
					(((v1373.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1376 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1377 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1376);
					(((v1377.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1380 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1381 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1380);
					(((v1381.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1384 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1385 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1384);
					(((v1385.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1388 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1389 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1388);
					(((v1389.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1392 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1393 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1392);
					(((v1393.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1396 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1397 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1396);
					(((v1397.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1400 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1401 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1400);
					(((v1401.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1404 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1405 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1404);
					(((v1405.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1408 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1409 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1408);
					(((v1409.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1412 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1413 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1412);
					(((v1413.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1416 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1417 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1416);
					(((v1417.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1420 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1421 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1420);
					(((v1421.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1424 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1425 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1424);
					(((v1425.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1428 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1429 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1428);
					(((v1429.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1432 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1433 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v149[0], v149[1], v97, v1432);
					v1434 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1435 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v149[0], v149[1], v105, v1434);
					v1437 = (((v1435.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20480), v149[0], v149[1], v1433, v1437);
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

/// `unheld_one`, called.
pub(super) unsafe extern "C" fn id860ef99cfde32be(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v67: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v101: R<2>;
	let mut v103: u32;
	let mut v107: u32;
	let mut v109: u64;
	let mut v114: u64;
	let mut v115: i32;
	let mut v104: R<4>;
	let mut v124: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = id0064b9bffd7ae4f(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, a1, a2[0], a2[1]);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = ia3bb94f268af5fdf(cx, fp.wrapping_add(9216), v24[0], v24[1], a0, a1, a2[0], a2[1], a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = R(core::array::from_fn(|r| vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1))));
								v58 = { let c0: R<2> = splat(0u32 as u32); i543c30cebb7cc633(cx, fp.wrapping_add(9216), v52[0], v52[1], a3, v57[0], v57[1], c0[0], c0[1]) };
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v67 = mul_r(splat(4u32 as u32), v57);
									v72 = ld_u32((0u64.wrapping_add((v66 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v61, v67), 1);
									v74 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = ia3bb94f268af5fdf(cx, fp.wrapping_add(9216), v47[0], v47[1], a0, a1, a2[0], a2[1], v103);
											ia07f5a77230c2271(cx, fp.wrapping_add(9216), v47[0], v47[1], a6, a7, v103, v104[0], v104[1], v104[2], v104[3]);
											if v48 {
												v124 = v103.wrapping_add(1u32);
												if v48 {
													if ((v124 < a4)) {
														v103 = v124;
														continue 'l25;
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
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v107 = ((-1i64 as i32) as u32);
							v109 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v114 = a6.wrapping_add(((v109.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64)));
							v115 = (v107 as i32);
							(((v114 as u64)) as *mut i32).write_unaligned(v115);
							iceda232fe1c48df0(cx, fp.wrapping_add(10752), v47[0], v47[1], a6, a7, v115);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `merge_pscan_inner`, called.
pub(super) unsafe extern "C" fn id87178e8fe165998(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v106: R<2>;
	let mut v103: u32;
	let mut v104: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: u32;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v149: u64;
	let mut v153: R<4>;
	let mut v120: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(63488);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(46592), v7[0], v7[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(8704), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(46592), v7[0], v7[1], a29);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(46592), v7[0], v7[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v80 = a29.wrapping_sub(v64);
			v82 = ceq_r(a30, splat(0u32 as u32));
			v83 = and_r(v7, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v86 = a27.wrapping_add(0u64);
					v91 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v80 >= v91);
					if v92 {
						v106 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v103 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v104 = (v103 != 0u32);
							if v104 {
								v119 = splat(if v104 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v115 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v117 = bsl_r(v83, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
								v119 = v117;
								break 'b13;
							}
						}
						v120 = bsl_r(v83, v119, splat(if v92 { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b8;
					}
				}
				v107 = v106;
				v108 = bic_r(v83, v107);
				v110 = (words2(bsl_r(v108, splat(0u32 as u32), splat(1u32 as u32)))[first(&v83) & 7] as u32);
				(((v86 as u64)) as *mut u32).write_unaligned(v110);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v97 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v98 = (v97 != 0u32);
		if v98 {
			return ;
		} else {
			v123 = fla((fp as u64).wrapping_add(20992), 216);
			v124 = (fp as u64).wrapping_add(20992);
			v125 = (fp as u64).wrapping_add(66560);
			i16f2f9b1bb968194(cx, fp.wrapping_add(46592), v7[0], v7[1], v53, v68, v71, false, v124.wrapping_sub(v125));
			v129 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = v68.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v7[0], v7[1], v53, v131);
			v133 = (fp as u64).wrapping_add(34816);
			v134 = (fp as u64).wrapping_add(49664);
			iee0448bf5190c878(cx, fp.wrapping_add(46592), v7[0], v7[1], v132, v129[0], v129[1], v133.wrapping_sub(v134));
			v137 = (((v130 as u64)) as *const u32).read_unaligned();
			v138 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v7[0], v7[1], v53, v137);
			v140 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v7[0], v7[1], v53, v140);
			v142 = fla((fp as u64).wrapping_add(34816), 64);
			v143 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v7, 64);
			v145 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v147 = lda_u32_o(add64(v145, splat64(4u64 as u64)), v7);
			v148 = (fp as u64).wrapping_add(39168);
			v149 = (fp as u64).wrapping_add(72704);
			{ let c0: R<4> = splat64(v141 as u64); icaaadf0a52ad57b8(cx, fp.wrapping_add(46592), v7[0], v7[1], c0[0], c0[1], c0[2], c0[3], v123[0], v123[1], v123[2], v123[3], v147[0], v147[1], v148.wrapping_sub(v149)) };
			i8d16da0df65413ca(cx, fp.wrapping_add(46592), v7[0], v7[1], v142[0], v142[1], v142[2], v142[3], v138, a30[0], a30[1], a31, a27, v79);
			v153 = fla((fp as u64).wrapping_add(39168), 104);
			i79d20b0482d56f3f(cx, fp.wrapping_add(46592), v7[0], v7[1], v142[0], v142[1], v142[2], v142[3], v153[0], v153[1], v153[2], v153[3], a30[0], a30[1], a31, a28);
			return ;
		}
	}
}

