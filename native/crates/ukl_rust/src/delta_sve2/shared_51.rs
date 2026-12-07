//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `drop_parts_drop_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9468ed5e1c0f513e(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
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
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `room_of_room_of`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i94b1ee8cbd887983(cx: Cx) {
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
	ib1afb93a7bdd35ff(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i94c3d5ffaad1ac15(cx: Cx) {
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
	i9a25c33675803b72(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_passes_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i94d42e03498a8a96(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v87: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<4>;
	let mut v105: u64;
	let mut v106: u64;
	let mut v110: R<2>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v115: u64;
	let mut v116: u64;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(55808);
	i9c8e94a77e689ade(cx, fp.wrapping_add(38912), v5, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v5) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = ia215259217eebe44(cx, fp.wrapping_add(38912), v5, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v5, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v49) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v79 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 != 0u32);
			if v80 {
				v87 = v80;
				break 'b5;
			} else {
				v84 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 != 0u32);
				v87 = v85;
				break 'b5;
			}
		}
		if v87 {
			return ;
		} else {
			v92 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v97 = (((v76.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v92, splat(v97 as u32));
			v100 = and_r(v5, v99);
			v101 = bic_r(v5, v100);
			v102 = any(&v101);
			if v102 {
				v104 = fla((fp as u64).wrapping_add(19968), 216);
				v105 = (fp as u64).wrapping_add(19968);
				v106 = (fp as u64).wrapping_add(58880);
				i1823c025cb38e480(cx, fp.wrapping_add(38912), v101, v51, v66, v69, false, v105.wrapping_sub(v106));
				v110 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v111 = v66.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v101, v51, v112);
				v114 = fla((fp as u64).wrapping_add(35840), 64);
				v115 = (fp as u64).wrapping_add(35840);
				v116 = (fp as u64).wrapping_add(41984);
				id1eaa9e3d22215b1(cx, fp.wrapping_add(38912), v101, v113, v110, v115.wrapping_sub(v116));
				v120 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v122 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v124 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v125 = (((v111 as u64)) as *const u32).read_unaligned();
				v126 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v101, v51, v125);
				v127 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v101) as u64 * 64)) as *const u32).read_unaligned();
				i4758d415fc39bd8b(cx, fp.wrapping_add(38912), v101, v104, v120, 12u32, v120, v127, v124, v110, v92);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9509796906418afb(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = i392a730c93bbe40e(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i957378bc1cba5d36(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v24: i32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v127: bool;
	let mut v136: R<2>;
	let mut v139: u32;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	'b3: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v24 = 0i32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v34 = add_r(a2, splat(12u32 as u32));
		v36 = add64(splat64(v29 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
		v37 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v3, v34), 1);
		v40 = ceq_r(and_r(v37, splat(536870912u32 as u32)), splat(0u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			v44 = i78c1112cdb9861f3(cx, fp.wrapping_add(12288), v41, a0, a1, a2, a3, a4, a5, false);
			(v47, v48) = (v41, v44);
			break 'b3;
		} else {
			(v47, v48) = (v14, splat(v15 as u32));
			break 'b3;
		}
	}
	'b8: {
		v49 = bic_r(v3, v47);
		v50 = any(&v49);
		if v50 {
			v52 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v49, v34), 1);
			v54 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v52.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
			v55 = add_r(a2, splat(4u32 as u32));
			v58 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v49, v55), 1);
			v59 = i99181a855574700e(cx, fp.wrapping_add(12288), v49, v31, v58);
			v61 = ceq_r(v59, splat(4294967295u32 as u32));
			v62 = and_r(v49, v61);
			v63 = bsl_r(v62, splat(0u32 as u32), v48);
			v64 = orr_r(v47, v62);
			v65 = bic_r(v49, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v72 = ceq_r(v54, splat(2u32 as u32));
					v73 = and_r(v65, v72);
					v74 = any(&v73);
					if v74 {
						v77 = i78c1112cdb9861f3(cx, fp.wrapping_add(12288), v73, a0, a1, a2, a3, a4, a5, true);
						v78 = bsl_r(v73, v77, v63);
						v79 = orr_r(v64, v73);
						(v82, v83) = (v79, v78);
						break 'b11;
					} else {
						(v82, v83) = (v64, v63);
						break 'b11;
					}
				}
				v84 = bic_r(v65, v82);
				v85 = any(&v84);
				if v85 {
					'b16: {
						v87 = i78c1112cdb9861f3(cx, fp.wrapping_add(12288), v84, a0, a1, a2, a3, a4, a5, false);
						if a3 {
							v90 = cgt_r(v87, splat(0u32 as u32));
							v93 = v90;
							break 'b16;
						} else {
							v93 = splat(if a3 { u32::MAX } else { 0 });
							break 'b16;
						}
					}
					'b19: {
						v94 = v93;
						v95 = bic_r(v84, v94);
						v96 = any(&v95);
						if v96 {
							v98 = i1cc998438fd0e1c4(cx, fp.wrapping_add(12288), v95, a0, a1, a2);
							v100 = bsl_r(v95, ceq_r(v98, R([vdupq_n_u32(0); 2])), v93);
							v103 = v100;
							break 'b19;
						} else {
							v103 = v93;
							break 'b19;
						}
					}
					v104 = v103;
					v105 = and_r(v84, v104);
					v106 = bsl_r(v105, v87, v83);
					v107 = orr_r(v82, v105);
					v108 = bic_r(v84, v107);
					v109 = any(&v108);
					if v109 {
						'b26: {
							v112 = ceq_r(v54, splat(4u32 as u32));
							v113 = and_r(v108, v112);
							v114 = bic_r(v108, v112);
							v115 = any(&v113);
							if v115 {
								'b27: {
									v118 = ieb4ea5dc42b5404f(cx, fp.wrapping_add(12288), v113, a0, a1, v59, 1u32, (1i64 as i32));
									v119 = iccc5d915d7a4df06(cx, fp.wrapping_add(12288), v113, a0, a1, a2, v59, v118, 4294967295u32, 4294967295u32);
									v120 = ceq_r(v119, R([vdupq_n_u32(0); 2]));
									v121 = v120;
									v122 = and_r(v113, v121);
									v123 = any(&v122);
									if v123 {
										v129 = ieb4ea5dc42b5404f(cx, fp.wrapping_add(12288), v122, a0, a1, v59, 0u32, (1i64 as i32));
										v130 = iccc5d915d7a4df06(cx, fp.wrapping_add(12288), v122, a0, a1, a2, v59, v129, 4294967295u32, 4294967295u32);
										v132 = bsl_r(v122, ceq_r(v130, R([vdupq_n_u32(0); 2])), v120);
										v135 = v132;
										break 'b27;
									} else {
										v135 = v120;
										break 'b27;
									}
								}
								v136 = and_r(v135, splat(1));
								v126 = v136;
								break 'b26;
							} else {
								v126 = splat(v24 as u32);
								break 'b26;
							}
						}
						'b30: {
							v127 = any(&v114);
							if v127 {
								v139 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v139 as u32), a1), splat(2u32 as u32))));
								v146 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v114, v143), 1);
								v148 = id382f0521f170d20(cx, fp.wrapping_add(12288), v114, a0, a1, v59, v54, v146);
								v149 = iccc5d915d7a4df06(cx, fp.wrapping_add(12288), v114, a0, a1, a2, v59, v148, 4294967295u32, 4294967295u32);
								v152 = bsl_r(v114, and_r(ceq_r(v149, R([vdupq_n_u32(0); 2])), splat(1)), v126);
								v155 = v152;
								break 'b30;
							} else {
								v155 = v126;
								break 'b30;
							}
						}
						'b33: {
							v157 = cne_r(v155, R([vdupq_n_u32(0); 2]));
							v158 = and_r(v108, v157);
							v159 = bic_r(v108, v157);
							v160 = any(&v158);
							if v160 {
								v162 = i0453f3373f3d64a4(cx, fp.wrapping_add(12288), v158, a0, a1, a2, splat(2147483647u32 as u32), splat((1i64 as i32) as u32), a4, a5, v87);
								v165 = v162;
								break 'b33;
							} else {
								v165 = splat(v15 as u32);
								break 'b33;
							}
						}
						v167 = bsl_r(v108, bsl_r(v159, v87, v165), v106);
						v69 = v167;
						break 'b8;
					} else {
						v69 = v106;
						break 'b8;
					}
				} else {
					v69 = v83;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = v48;
			break 'b8;
		}
	}
	return v69;
}

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i95802f75f963ee51(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	v54 = (fp as u64).wrapping_add(82432);
	i9c8e94a77e689ade(cx, fp.wrapping_add(65536), v6, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ia215259217eebe44(cx, fp.wrapping_add(65536), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i6506bd37c82c5674(cx, fp.wrapping_add(65536), v6, v60);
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
					v108 = (fp as u64).wrapping_add(85504);
					i1823c025cb38e480(cx, fp.wrapping_add(65536), v103, v53, v68, v71, true, v107.wrapping_sub(v108));
					v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = if4d177b29973b08b(cx, fp.wrapping_add(65536), v103, v53, v114);
					v116 = fla((fp as u64).wrapping_add(33792), 64);
					v117 = (fp as u64).wrapping_add(33792);
					v118 = (fp as u64).wrapping_add(68608);
					id1eaa9e3d22215b1(cx, fp.wrapping_add(65536), v103, v115, v112, v117.wrapping_sub(v118));
					v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v123 = (((v113 as u64)) as *const u32).read_unaligned();
					v124 = if4d177b29973b08b(cx, fp.wrapping_add(65536), v103, v53, v123);
					v126 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v127 = if4d177b29973b08b(cx, fp.wrapping_add(65536), v103, v53, v126);
					v128 = fla((fp as u64).wrapping_add(65536), 64);
					cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v103, 64);
					v130 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
					v132 = lda_u32_o(add64(v130, splat64(4u64 as u64)), v103);
					v133 = fla((fp as u64).wrapping_add(38144), 104);
					v134 = (fp as u64).wrapping_add(38144);
					v135 = (fp as u64).wrapping_add(79360);
					i5034a73bdd5b3a4e(cx, fp.wrapping_add(65536), v103, splat64(v127 as u64), v106, v132, v134.wrapping_sub(v135));
					v139 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v141 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v142 = fla((fp as u64).wrapping_add(65536), 216);
					cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(19968), &v103, 216);
					v144 = fla((fp as u64).wrapping_add(65720), 216);
					v145 = ld_u64(((fp as u64).wrapping_add(65720)) as *const u8, iota(0), 216);
					v147 = lda_u32_o(add64(v145, splat64(0u64 as u64)), v103);
					v150 = clt_r(v94, add_r(v147, splat(8u32 as u32)));
					v151 = and_r(v103, v150);
					v152 = any(&v151);
					if v152 {
						v155 = fla((fp as u64).wrapping_add(44800), 288);
						v156 = (fp as u64).wrapping_add(44800);
						v157 = (fp as u64).wrapping_add(90624);
						i58485853e53ce623(cx, fp.wrapping_add(65536), v151, v106, splat64(v124 as u64), v156.wrapping_sub(v157));
						ia54decfb36219b26(cx, fp.wrapping_add(65536), v151, splat64(v124 as u64), v133, v155, v94);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v163 = fla((fp as u64).wrapping_add(54016), 20);
				v164 = (fp as u64).wrapping_add(54016);
				v165 = (fp as u64).wrapping_add(75264);
				ic6cab163c5b7f20d(cx, fp.wrapping_add(65536), v103, v106, v164.wrapping_sub(v165));
				v168 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 20);
				v169 = fla((fp as u64).wrapping_add(54784), 20);
				v170 = (fp as u64).wrapping_add(54784);
				ic6cab163c5b7f20d(cx, fp.wrapping_add(65536), v103, v106, v170.wrapping_sub(v165));
				v174 = ld_u32(((fp as u64).wrapping_add(54784).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v175 = add_r(v168, v174);
				cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v103, 64);
				v177 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
				v179 = lda_u32_o(add64(v177, splat64(4u64 as u64)), v103);
				v182 = clt_r(v94, mul_r(v175, v179));
				v183 = and_r(v103, v182);
				v184 = any(&v183);
				if v184 {
					v186 = fla((fp as u64).wrapping_add(55552), 288);
					v187 = (fp as u64).wrapping_add(55552);
					v188 = (fp as u64).wrapping_add(90624);
					i8f58991025432f93(cx, fp.wrapping_add(65536), v183, v106, splat64(v124 as u64), v187.wrapping_sub(v188));
					v192 = lda_u32_o(add64(v122, splat64(36u64 as u64)), v183);
					v194 = cne_r(v192, splat(0u32 as u32));
					v195 = bic_r(v183, v194);
					i7c2d66f66291182f(cx, fp.wrapping_add(65536), v183, splat64(v124 as u64), v133, v186, bsl_r(v195, v139, v141), v94);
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

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9583ac57c80e9176(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v13: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<4>;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v135: u32;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v156: u32;
	let mut v163: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v196: u32;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v207: u32;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u32;
	let mut v192: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v213: u32;
	let mut v218: u64;
	let mut v219: bool;
	let mut v228: u64;
	let mut v229: bool;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: R<2>;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v264: u64;
	let mut v265: u32;
	let mut v272: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v327: u64;
	let mut v328: R<4>;
	let mut v329: u64;
	let mut v290: u32;
	let mut v296: u64;
	let mut v301: R<2>;
	let mut v303: u32;
	let mut v309: u64;
	let mut v314: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v316: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(41984);
	i9c8e94a77e689ade(cx, fp.wrapping_add(25088), v13, v63.wrapping_sub(v64));
	v67 = fla((fp as u64).wrapping_add(7936), 176);
	v68 = (l64(v67)[first(&v13) & 7] as u64);
	core::ptr::copy((v68 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v70 = ia215259217eebe44(cx, fp.wrapping_add(25088), v13, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i6506bd37c82c5674(cx, fp.wrapping_add(25088), v13, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v61) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v13, v111);
			v113 = bic_r(v13, v112);
			v114 = any(&v113);
			if v114 {
				v117 = cne_r(v104, splat(0u32 as u32));
				v118 = and_r(v113, v117);
				v119 = orr_r(v112, v118);
				v120 = bic_r(v113, v119);
				v121 = any(&v120);
				if v121 {
					v125 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v126 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v125);
					v128 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v129 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v128);
					v131 = (((v129.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v133 = (((v126.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
					v134 = 4u32.wrapping_add(v133);
					v135 = (((v81 as u64)) as *const u32).read_unaligned();
					(v138, v139, v140, v141, v142) = (v120, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v143 = any(&v138);
							if v143 {
								v150 = splat(if ((v139 < v131)) { u32::MAX } else { 0 });
								v151 = and_r(v138, v150);
								v152 = any(&v151);
								if v152 {
									'b24: {
										v156 = (((v129.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v163 = (((v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v156.wrapping_mul(v139).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v166 = splat(if ((v163.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
										v167 = and_r(v151, v166);
										v168 = bic_r(v151, v167);
										v169 = bic_r(v168, v119);
										v170 = any(&v169);
										if v170 {
											v173 = i9bf039b8ee28b1a1(cx, fp.wrapping_add(25088), v169, v126, v129, v139, v135);
											if v173 {
												v184 = bsl_r(v169, add_r(v140, splat(((v163 & 268435455u32)) as u32)), v140);
												(v176, v177, v178) = (v184, v141, v142);
												break 'b24;
											} else {
												v188 = bsl_r(v169, add_r(v141, splat(((v163 & 268435455u32)) as u32)), v141);
												v190 = bsl_r(v169, add_r(v142, splat(1u32 as u32)), v142);
												(v176, v177, v178) = (v140, v188, v190);
												break 'b24;
											}
										} else {
											(v176, v177, v178) = (v140, v141, v142);
											break 'b24;
										}
									}
									v179 = bic_r(v151, v119);
									v180 = any(&v179);
									if v180 {
										v192 = v139.wrapping_add(1u32);
										(v138, v139, v140, v141, v142) = (v179, v192, v176, v177, v178);
										continue 'l12;
									} else {
										(v145, v146, v147) = (v177, v176, v178);
										break 'b17;
									}
								} else {
									(v145, v146, v147) = (v141, v140, v142);
									break 'b17;
								}
							} else {
								(v145, v146, v147) = (v141, v140, v142);
								break 'b17;
							}
						}
						if v121 {
							'b29: {
								v196 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v196 != 0u32)) {
									v207 = 0u32;
									break 'b29;
								} else {
									v202 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v203 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v202);
									v205 = (((v203.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v207 = v205;
									break 'b29;
								}
							}
							v208 = v78.wrapping_add(28u64);
							v209 = (((v208 as u64)) as *const u32).read_unaligned();
							v210 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v209);
							v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v213 = 4u32.wrapping_mul(v134);
							v218 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v207 as u32), v145))), R([vdupq_n_u32(0); 2])))[first(&v120) & 7] as u64);
							v219 = i82b155760a7a5560(cx, fp.wrapping_add(25088), v120, v89, 4u32, v218);
							if ((!v219)) {
								return ;
							} else {
								if v121 {
									v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v212 as u32), v146))), R([vdupq_n_u32(0); 2])))[first(&v120) & 7] as u64);
									v229 = i82b155760a7a5560(cx, fp.wrapping_add(25088), v120, v89, 7u32, v228);
									if ((!v229)) {
										return ;
									} else {
										if v121 {
											v236 = (((v78.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v237 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v236);
											i4562f707c6534e6a(cx, fp.wrapping_add(25088), v120, v126, v129, v237, v131, v135, 2u32);
											v240 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v241 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v240);
											v242 = (((v208 as u64)) as *const u32).read_unaligned();
											v243 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v242);
											v245 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v246 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v120, v63, v245);
											(v249, v250, v251, v252) = (v120, 0u32, splat(v212 as u32), splat(v207 as u32));
											'l38: loop {
												'b43: {
													v253 = any(&v249);
													if v253 {
														v259 = splat(if ((v250 < v131)) { u32::MAX } else { 0 });
														v260 = and_r(v249, v259);
														v261 = any(&v260);
														if v261 {
															'b50: {
																v264 = v129.wrapping_add(324u64);
																v265 = (((v264 as u64)) as *const u32).read_unaligned();
																v272 = (((v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v265.wrapping_mul(v250).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v275 = splat(if ((v272.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
																v276 = and_r(v260, v275);
																v277 = bic_r(v260, v276);
																v278 = bic_r(v277, v119);
																v279 = any(&v278);
																if v279 {
																	v282 = i9bf039b8ee28b1a1(cx, fp.wrapping_add(25088), v278, v126, v129, v250, v135);
																	if v282 {
																		v290 = (((v264 as u64)) as *const u32).read_unaligned();
																		v296 = v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v290.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																		(((v296 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v251))[last(&v278)] as u32));
																		v301 = bsl_r(v278, add_r(v251, splat(((v272 & 268435455u32)) as u32)), v251);
																		(v285, v286) = (v301, v252);
																		break 'b50;
																	} else {
																		v303 = (((v264 as u64)) as *const u32).read_unaligned();
																		v309 = v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v303.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																		(((v309 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v252))[last(&v278)] as u32));
																		v314 = bsl_r(v278, add_r(v252, splat(((v272 & 268435455u32)) as u32)), v252);
																		(v285, v286) = (v251, v314);
																		break 'b50;
																	}
																} else {
																	(v285, v286) = (v251, v252);
																	break 'b50;
																}
															}
															v287 = bic_r(v260, v119);
															v288 = any(&v287);
															if v288 {
																v316 = v250.wrapping_add(1u32);
																(v249, v250, v251, v252) = (v287, v316, v285, v286);
																continue 'l38;
															} else {
																(v255, v256) = (v286, v285);
																break 'b43;
															}
														} else {
															(v255, v256) = (v252, v251);
															break 'b43;
														}
													} else {
														(v255, v256) = (v252, v251);
														break 'b43;
													}
												}
												if v121 {
													(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v255)[last(&v120)] as u32));
													(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
													(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v256)[last(&v120)] as u32));
													(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
													v327 = v246.wrapping_add(336u64);
													v328 = cat_w(v147, R([vdupq_n_u32(0); 2]));
													v329 = (((v327 as u64)) as *const u64).read_unaligned();
													(((v327 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v329 as u64), v328))[last(&v120)] as u64));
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
}

/// `plan_order_patterns_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i95ffca2e4f89de9e(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v18: R<2>;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	let mut v143: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v134: u32;
	let mut v187: R<2>;
	let mut v168: u32;
	let mut v176: R<2>;
	let mut v177: u32;
	let mut v178: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v184: u32;
	let mut v229: u32;
	let mut v231: u32;
	let mut v232: u32;
	let mut v234: u32;
	let mut v236: u32;
	let mut v196: R<2>;
	let mut v201: bool;
	let mut v263: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v204: u32;
	let mut v209: u32;
	let mut v213: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v239: R<2>;
	let mut v240: u32;
	let mut v241: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v220: u32;
	let mut v242: u32;
	let mut v248: u32;
	let mut v254: u32;
	let mut v260: u32;
	let mut v278: u32;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v285: bool;
	let mut v407: u32;
	let mut v289: R<2>;
	let mut v290: u32;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v298: bool;
	let mut v294: R<2>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v311: u32;
	let mut v314: u32;
	let mut v399: R<2>;
	let mut v404: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v327: u32;
	let mut v328: u32;
	let mut v330: u32;
	let mut v390: u32;
	let mut v333: R<2>;
	let mut v334: u32;
	let mut v335: R<2>;
	let mut v336: R<4>;
	let mut v341: R<2>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v348: u64;
	let mut v353: R<4>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v359: R<4>;
	let mut v372: u64;
	let mut v377: R<4>;
	let mut v379: R<2>;
	let mut v382: R<4>;
	let mut v383: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v384: u64;
	let mut v385: u32;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v363: u32;
	v18 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(44032);
	i9c8e94a77e689ade(cx, fp.wrapping_add(27136), v18, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(7936), 176);
	v71 = (l64(v70)[first(&v18) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = ia215259217eebe44(cx, fp.wrapping_add(27136), v18, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i6506bd37c82c5674(cx, fp.wrapping_add(27136), v18, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v87 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v18, v111);
			v113 = bic_r(v18, v112);
			v114 = any(&v113);
			if v114 {
				'b14: {
					v117 = (((v81.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v118 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v113, v66, v117);
					v120 = (((v81.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v121 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v113, v66, v120);
					v123 = (((v81.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v124 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v113, v66, v123);
					if07f47bff8b20131(cx, fp.wrapping_add(27136), v113, v118, v121);
					v127 = (((v118.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
					v129 = (((v118.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
					if v114 {
						if ((0u32 < v129)) {
							v132 = 0u32;
							'l15: loop {
								v134 = v127.wrapping_add(8u32.wrapping_mul(v132));
								(((v118.wrapping_add(((v134 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								(((v118.wrapping_add(((v134.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v114 {
									v168 = v132.wrapping_add(1u32);
									if v114 {
										if ((v168 < v129)) {
											v132 = v168;
											continue 'l15;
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
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					v143 = (fp as u64).wrapping_add(21248);
					(((v143 as u64)) as *mut u64).write_unaligned(v118);
					v145 = (fp as u64).wrapping_add(21256);
					(((v145 as u64)) as *mut u32).write_unaligned(0u32);
					v147 = (fp as u64).wrapping_add(21260);
					(((v147 as u64)) as *mut u32).write_unaligned(0u32);
					v149 = (fp as u64).wrapping_add(21264);
					(((v149 as u64)) as *mut u32).write_unaligned(0u32);
					v151 = (fp as u64).wrapping_add(21268);
					(((v151 as u64)) as *mut u32).write_unaligned(0u32);
					v153 = v118.wrapping_add(508u64);
					v155 = (((v118.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
					v156 = ieeff00b5b879e876(cx, fp.wrapping_add(27136), v113, v118, v155, false, v143);
					(((v153 as u64)) as *mut u32).write_unaligned((words2(v156)[last(&v113)] as u32));
					v158 = v118.wrapping_add(528u64);
					v159 = (((v158 as u64)) as *const u32).read_unaligned();
					v160 = v118.wrapping_add(484u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					if v114 {
						if ((0u32 < v161)) {
							(v176, v177, v178) = (v113, 0u32, splat(v159 as u32));
							'l25: loop {
								'b34: {
									v184 = (((base_on(&v176, (v121.wrapping_add(((336u32.wrapping_add(4488u32.wrapping_mul(v177)).wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v184 == 0u32)) {
										v196 = v178;
										break 'b34;
									} else {
										v201 = any(&v176);
										if v201 {
											v204 = (((v118.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
											v209 = (((v118.wrapping_add(((v204.wrapping_add(4u32.wrapping_mul(v177)) as u64))) as u64)) as *const u32).read_unaligned();
											v213 = (((v118.wrapping_add(((v209.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
											v215 = cgt_r(splat(v213 as u32), v178);
											v216 = and_r(v176, v215);
											v217 = bsl_r(v216, splat(v213 as u32), v178);
											v196 = v217;
											break 'b34;
										} else {
											v196 = v178;
											break 'b34;
										}
									}
								}
								v197 = bic_r(v176, v112);
								v198 = any(&v197);
								if v198 {
									v220 = v177.wrapping_add(1u32);
									if v198 {
										if ((v220 < v161)) {
											(v176, v177, v178) = (v197, v220, v196);
											continue 'l25;
										} else {
											v187 = v196;
											break 'b22;
										}
									} else {
										v187 = v196;
										break 'b22;
									}
								} else {
									v187 = v196;
									break 'b22;
								}
							}
						} else {
							v187 = splat(v159 as u32);
							break 'b22;
						}
					} else {
						v187 = splat(v159 as u32);
						break 'b22;
					}
				}
				v188 = bic_r(v113, v112);
				v189 = any(&v188);
				if v189 {
					'b39: {
						(((v158 as u64)) as *mut u32).write_unaligned((words2(v187)[last(&v188)] as u32));
						v229 = (((v160 as u64)) as *const u32).read_unaligned();
						v231 = 336u32.wrapping_add(4488u32.wrapping_mul(v229));
						v232 = (((v160 as u64)) as *const u32).read_unaligned();
						v234 = v231.wrapping_add(4u32.wrapping_mul(v232));
						v236 = (((v124.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if v189 {
							if ((0u32 < v236)) {
								(v239, v240, v241) = (v188, 0u32, splat(0u32 as u32));
								'l42: loop {
									'b51: {
										v242 = 8u32.wrapping_mul(v240);
										v248 = (((base_on(&v239, (v124.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v254 = (((base_on(&v239, (v124.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(3u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v260 = (((base_on(&v239, (v124.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(2u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v254 != 4294967295u32)) {
											v278 = v254;
											break 'b51;
										} else {
											v278 = v260;
											break 'b51;
										}
									}
									'b54: {
										if ((v248 == 0u32)) {
											v272 = v241;
											break 'b54;
										} else {
											if ((v278 == 4294967295u32)) {
												v272 = v241;
												break 'b54;
											} else {
												v285 = any(&v239);
												if v285 {
													(v289, v290, v291) = (v239, 0u32, splat(if false { u32::MAX } else { 0 }));
													'l63: loop {
														'b70: {
															v292 = any(&v289);
															if v292 {
																'b71: {
																	v298 = (v290 < v129);
																	if v298 {
																		v302 = bsl_r(v289, ceq_r(v291, R([vdupq_n_u32(0); 2])), splat(if v298 { u32::MAX } else { 0 }));
																		v305 = v302;
																		break 'b71;
																	} else {
																		v305 = splat(if v298 { u32::MAX } else { 0 });
																		break 'b71;
																	}
																}
																v306 = v305;
																v307 = and_r(v289, v306);
																v308 = any(&v307);
																if v308 {
																	'b80: {
																		v311 = v127.wrapping_add(8u32.wrapping_mul(v290));
																		v314 = (((v118.wrapping_add(((v311 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v314 != v248)) {
																			v320 = v291;
																			break 'b80;
																		} else {
																			if v308 {
																				'b88: {
																					v327 = (((v118.wrapping_add(((v311.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v328 = v327.wrapping_shr(16u32 as u32);
																					v330 = (v327.wrapping_shr(8u32 as u32) & 255u32);
																					if v308 {
																						(v333, v334, v335, v336) = (v307, 0u32, splat(0u32 as u32), splat64(0u64 as u64));
																						'l87: loop {
																							'b93: {
																								if ((((v328.wrapping_shr(v334 as u32) & 1u32)) != 0u32)) {
																									v348 = (v334 as u64);
																									v353 = bsl_w(v333, orr_r(v336, shlv64(splat64(v348 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v335), R([vdupq_n_u32(0); 2]))), splat(63)))), v336);
																									v355 = bsl_r(v333, add_r(v335, splat(1u32 as u32)), v335);
																									(v358, v359) = (v355, v353);
																									break 'b93;
																								} else {
																									(v358, v359) = (v335, v336);
																									break 'b93;
																								}
																							}
																							v360 = bic_r(v333, v112);
																							v361 = any(&v360);
																							if v361 {
																								v363 = v334.wrapping_add(1u32);
																								if v361 {
																									if ((v363 < 16u32)) {
																										(v333, v334, v335, v336) = (v360, v363, v358, v359);
																										continue 'l87;
																									} else {
																										(v341, v342) = (v358, v359);
																										break 'b88;
																									}
																								} else {
																									(v341, v342) = (v358, v359);
																									break 'b88;
																								}
																							} else {
																								(v341, v342) = (v358, v359);
																								break 'b88;
																							}
																						}
																					} else {
																						(v341, v342) = (splat(0u32 as u32), splat64(0u64 as u64));
																						break 'b88;
																					}
																				}
																				'b94: {
																					v343 = bic_r(v307, v112);
																					if ((v330 != 0u32)) {
																						v372 = (v330.wrapping_sub(1u32) as u64);
																						v377 = bsl_w(v343, orr_r(v342, shlv64(splat64(v372 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v341), R([vdupq_n_u32(0); 2]))), splat(63)))), v342);
																						v379 = bsl_r(v343, add_r(v341, splat(1u32 as u32)), v341);
																						(v382, v383) = (v377, v379);
																						break 'b94;
																					} else {
																						(v382, v383) = (v342, v341);
																						break 'b94;
																					}
																				}
																				v384 = (l64(v382)[first(&v343) & 7] as u64);
																				v385 = (words2(v383)[first(&v343) & 7] as u32);
																				v386 = i583c75fa6d3e37ae(cx, fp.wrapping_add(27136), v343, v66, v278, v384, v385);
																				v388 = bsl_r(v343, ceq_r(v386, R([vdupq_n_u32(0); 2])), v291);
																				v320 = v388;
																				break 'b80;
																			} else {
																				v320 = v291;
																				break 'b80;
																			}
																		}
																	}
																	v321 = bic_r(v307, v112);
																	v322 = any(&v321);
																	if v322 {
																		v390 = v290.wrapping_add(1u32);
																		(v289, v290, v291) = (v321, v390, v320);
																		continue 'l63;
																	} else {
																		v294 = v320;
																		break 'b70;
																	}
																} else {
																	v294 = v291;
																	break 'b70;
																}
															} else {
																v294 = v291;
																break 'b70;
															}
														}
														v295 = bic_r(v239, v112);
														v296 = any(&v295);
														if v296 {
															v393 = v294;
															v394 = and_r(v295, v393);
															v395 = any(&v394);
															if v395 {
																v399 = add_r(splat(v234 as u32), mul_r(splat(4u32 as u32), v241));
																{ let i = words2(v399); stj_u32(v394, splat(v248 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v404 = bsl_r(v394, add_r(v241, splat(1u32 as u32)), v241);
																v272 = v404;
																break 'b54;
															} else {
																v272 = v241;
																break 'b54;
															}
														} else {
															v272 = v241;
															break 'b54;
														}
													}
												} else {
													v272 = v241;
													break 'b54;
												}
											}
										}
									}
									v273 = bic_r(v239, v112);
									v274 = any(&v273);
									if v274 {
										v407 = v240.wrapping_add(1u32);
										if v274 {
											if ((v407 < v236)) {
												(v239, v240, v241) = (v273, v407, v272);
												continue 'l42;
											} else {
												v263 = v272;
												break 'b39;
											}
										} else {
											v263 = v272;
											break 'b39;
										}
									} else {
										v263 = v272;
										break 'b39;
									}
								}
							} else {
								v263 = splat(0u32 as u32);
								break 'b39;
							}
						} else {
							v263 = splat(0u32 as u32);
							break 'b39;
						}
					}
					v264 = bic_r(v188, v112);
					v265 = any(&v264);
					if v265 {
						(((v121.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v263)[last(&v264)] as u32));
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
	}
}

/// `text_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9606965f62ab3e8e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v73: bool;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v108: u32;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v144: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v175: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v153: bool;
	let mut v157: bool;
	let mut v165: bool;
	let mut v161: bool;
	let mut v169: bool;
	let mut v173: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	'b5: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v22 = lda_u32(a1, v5);
		v23 = add64(a0, splat64(12u64 as u64));
		v24 = lda_u32(v23, v5);
		v26 = cge_r(v22, v24);
		v27 = and_r(v5, v26);
		v28 = bic_r(v5, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u64(a0, v28);
				v32 = lda_u32(a1, v28);
				sta_u32(a1, v28, add_r(v32, splat(1u32 as u32)));
				v37 = lda_u8_o(add64(v31, cat_w(v32, R([vdupq_n_u32(0); 2]))), v28);
				v38 = v37;
				v40 = cne_r(lda_u8(add64(a0, splat64(16u64 as u64)), v28), R([vdupq_n_u32(0); 2]));
				v41 = ceq_r(v40, R([vdupq_n_u32(0); 2]));
				v44 = orr_r(v41, cne_r(v38, splat(92u32 as u32)));
				v45 = and_r(v28, v44);
				v46 = any(&v45);
				if v46 {
					v52 = clt_r(v38, splat(128u32 as u32));
					v53 = bic_r(v45, v52);
					v55 = clt_r(v38, splat(224u32 as u32));
					v56 = bic_r(v53, v55);
					v58 = clt_r(v38, splat(240u32 as u32));
					v59 = bic_r(v56, v58);
					v62 = bsl_r(v53, bsl_r(v56, bsl_r(v59, splat(4u32 as u32), splat(3u32 as u32)), splat(2u32 as u32)), splat(1u32 as u32));
					sta_u32(a2, v45, v38);
					(v71, v72) = (v45, 1u32);
					'l6: loop {
						'b14: {
							v73 = any(&v71);
							if v73 {
								v79 = clt_r(splat(v72 as u32), v62);
								v80 = v79;
								v81 = and_r(v71, v80);
								v82 = lda_u32(a1, v81);
								v83 = lda_u32(v23, v81);
								v86 = and_r(v79, clt_r(v82, v83));
								v87 = and_r(v71, v86);
								v88 = any(&v87);
								if v88 {
									v91 = lda_u64(a0, v87);
									v92 = lda_u32(a1, v87);
									sta_u32(a1, v87, add_r(v92, splat(1u32 as u32)));
									v97 = lda_u8(add64(v91, cat_w(v92, R([vdupq_n_u32(0); 2]))), v87);
									v98 = v97;
									v99 = 8u32.wrapping_mul(v72);
									v100 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v98.0[r], vdupq_n_s32((((v99 as u32) % 32) as i32))); r += 1; } R(_o) };
									v101 = lda_u32(a2, v87);
									sta_u32(a2, v87, orr_r(v101, v100));
									v104 = bic_r(v87, v27);
									v105 = any(&v104);
									if v105 {
										v108 = v72.wrapping_add(1u32);
										(v71, v72) = (v104, v108);
										continue 'l6;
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
						v75 = bic_r(v45, v27);
						v76 = bsl_r(v75, v62, splat(0u32 as u32));
						v77 = orr_r(v27, v75);
						(v66, v67) = (v77, v76);
						break 'b7;
					}
				} else {
					(v66, v67) = (v27, splat(0u32 as u32));
					break 'b7;
				}
			}
			v68 = bic_r(v28, v66);
			v69 = any(&v68);
			if v69 {
				'b19: {
					v111 = lda_u32(a1, v68);
					v112 = lda_u32(v23, v68);
					v114 = cge_r(v111, v112);
					v115 = and_r(v68, v114);
					v116 = any(&v115);
					if v116 {
						v119 = i7fdd359717fc7fe9(cx, fp.wrapping_add(2560), v115, splat(92u32 as u32), a2);
						v120 = bsl_r(v115, v119, v67);
						v121 = orr_r(v66, v115);
						(v124, v125) = (v121, v120);
						break 'b19;
					} else {
						(v124, v125) = (v66, v67);
						break 'b19;
					}
				}
				v126 = bic_r(v68, v124);
				v127 = any(&v126);
				if v127 {
					v129 = lda_u64(a0, v126);
					v130 = lda_u32(a1, v126);
					sta_u32(a1, v126, add_r(v130, splat(1u32 as u32)));
					v135 = lda_u8_o(add64(v129, cat_w(v130, R([vdupq_n_u32(0); 2]))), v126);
					v136 = v135;
					(v139, v140, v141) = (v126, v126, v125);
					'l22: loop {
						v142 = any(&v139);
						if v142 {
							'b39: {
								'b38: {
									'b36: {
										'b37: {
											'b35: {
												'b34: {
													v144 = (words2(v136)[first(&v139) & 7] as u32);
													v146 = ceq_r(v136, splat(v144 as u32));
													v147 = and_r(v139, v146);
													v148 = bic_r(v139, v147);
													match v144 {
														34u32 => {
															v175 = any(&v147);
															if v175 {
																v183 = i7fdd359717fc7fe9(cx, fp.wrapping_add(2560), v147, splat(34u32 as u32), a2);
																v184 = bsl_r(v147, v183, v141);
																(v151, v152) = (v10, v184);
																break 'b34;
															} else {
																(v139, v140, v141) = (v148, v147, v141);
																continue 'l22;
															}
														}
														92u32 => {
															(v151, v152) = (v147, v141);
															break 'b34;
														}
														110u32 => {
															(v155, v156) = (v147, v141);
															break 'b35;
														}
														114u32 => {
															(v163, v164) = (v147, v141);
															break 'b36;
														}
														116u32 => {
															(v159, v160) = (v147, v141);
															break 'b37;
														}
														117u32 => {
															(v167, v168) = (v147, v141);
															break 'b38;
														}
														_ => {
															(v171, v172) = (v147, v141);
															break 'b39;
														}
													}
												}
												v153 = any(&v151);
												if v153 {
													v187 = i7fdd359717fc7fe9(cx, fp.wrapping_add(2560), v151, splat(92u32 as u32), a2);
													v188 = bsl_r(v151, v187, v152);
													(v155, v156) = (v10, v188);
													break 'b35;
												} else {
													(v139, v140, v141) = (v148, v151, v152);
													continue 'l22;
												}
											}
											v157 = any(&v155);
											if v157 {
												v191 = i7fdd359717fc7fe9(cx, fp.wrapping_add(2560), v155, splat(10u32 as u32), a2);
												v192 = bsl_r(v155, v191, v156);
												(v159, v160) = (v10, v192);
												break 'b37;
											} else {
												(v139, v140, v141) = (v148, v155, v156);
												continue 'l22;
											}
										}
										v161 = any(&v159);
										if v161 {
											v195 = i7fdd359717fc7fe9(cx, fp.wrapping_add(2560), v159, splat(9u32 as u32), a2);
											v196 = bsl_r(v159, v195, v160);
											(v163, v164) = (v10, v196);
											break 'b36;
										} else {
											(v139, v140, v141) = (v148, v159, v160);
											continue 'l22;
										}
									}
									v165 = any(&v163);
									if v165 {
										v199 = i7fdd359717fc7fe9(cx, fp.wrapping_add(2560), v163, splat(13u32 as u32), a2);
										v200 = bsl_r(v163, v199, v164);
										(v167, v168) = (v10, v200);
										break 'b38;
									} else {
										(v139, v140, v141) = (v148, v163, v164);
										continue 'l22;
									}
								}
								v169 = any(&v167);
								if v169 {
									'b54: {
										v203 = i20e59a0d9f3a8783(cx, fp.wrapping_add(2560), v167, a0, a1);
										v205 = ceq_r(v203, splat(4294967295u32 as u32));
										v206 = bic_r(v167, v205);
										v207 = any(&v206);
										if v207 {
											v210 = i7fdd359717fc7fe9(cx, fp.wrapping_add(2560), v206, v203, a2);
											v211 = bsl_r(v206, v210, splat(4294967295u32 as u32));
											v214 = v211;
											break 'b54;
										} else {
											v214 = splat(4294967295u32 as u32);
											break 'b54;
										}
									}
									v215 = bsl_r(v167, v214, v168);
									(v171, v172) = (v10, v215);
									break 'b39;
								} else {
									(v139, v140, v141) = (v148, v167, v168);
									continue 'l22;
								}
							}
							v173 = any(&v171);
							if v173 {
								v217 = lda_u32(a1, v171);
								sta_u32(a1, v171, sub_r(v217, splat(1u32 as u32)));
								v220 = i7fdd359717fc7fe9(cx, fp.wrapping_add(2560), v171, splat(92u32 as u32), a2);
								v221 = bsl_r(v171, v220, v172);
								(v139, v140, v141) = (v148, v10, v221);
								continue 'l22;
							} else {
								(v139, v140, v141) = (v148, v171, v172);
								continue 'l22;
							}
						} else {
							v49 = v141;
							break 'b5;
						}
					}
				} else {
					v49 = v125;
					break 'b5;
				}
			} else {
				v49 = v67;
				break 'b5;
			}
		} else {
			v49 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v49;
}

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i961f4ed25b04bd46(cx: Cx) {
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
	ib4ffae1f2194d561(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `layer_kills`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9665f41510fe3679(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v77: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v81: R<2>;
	let mut v96: R<4>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v84: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v104: R<2>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v21 = ie5523f221150a274(cx, fp.wrapping_add(6144), v3, a0, a1);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v3, v23);
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			v29 = (((v16.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = if109092ab923e012(cx, fp.wrapping_add(6144), v25, v16);
			v31 = (v29 as u64);
			v32 = i8b5d7e5e385fa66c(cx, fp.wrapping_add(7680), v25, v18, 0u32, v21, splat(5u32 as u32), 0u64);
			v36 = add64(splat64(v31 as u64), cat_w((lo::<2, 4>(v32)), R([vdupq_n_u32(0); 2])));
			v37 = i8b5d7e5e385fa66c(cx, fp.wrapping_add(7680), v25, v18, 0u32, v21, splat(3u32 as u32), 0u64);
			v41 = add64(v36, cat_w((lo::<2, 4>(v37)), R([vdupq_n_u32(0); 2])));
			v42 = (v30 as u64);
			v43 = lt64(splat64(v42 as u64), v36);
			v46 = orr_r(v43, lt64(splat64(v42 as u64), v41));
			v47 = and_r(v25, v46);
			v48 = orr_r(v24, v47);
			v49 = bic_r(v25, v48);
			v50 = any(&v49);
			if v50 {
				v55 = lo::<2, 4>(v36);
				v56 = lo::<2, 4>(v41);
				(v59, v60, v61) = (v49, v55, v56);
				'l6: loop {
					'b11: {
						v62 = any(&v59);
						if v62 {
							v70 = clt_r(v60, v61);
							v71 = and_r(v59, v70);
							v72 = any(&v71);
							if v72 {
								'b16: {
									v77 = add_r(v60, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v61, v60).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
									if ((v20 != 0u64)) {
										{ let b = bits(&v71); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v20 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b16;
									} else {
										break 'b16;
									}
								}
								v84 = i8b5d7e5e385fa66c(cx, fp.wrapping_add(7680), v71, v16, 0u32, v77, splat(1u32 as u32), 0u64);
								v88 = clt_r((lo::<2, 4>(v84)), a2);
								v89 = and_r(v71, v88);
								v90 = bic_r(v71, v88);
								v92 = bsl_r(v89, add_r(v77, splat(1u32 as u32)), v60);
								v93 = bsl_r(v90, v77, v61);
								v94 = bic_r(v71, v48);
								(v59, v60, v61) = (v94, v92, v93);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b17: {
						v64 = clt_r(v60, v56);
						v65 = v64;
						v66 = and_r(v49, v65);
						v67 = any(&v66);
						if v67 {
							v96 = i8b5d7e5e385fa66c(cx, fp.wrapping_add(7680), v66, v16, 0u32, v60, splat(1u32 as u32), 0u64);
							v100 = bsl_r(v66, ceq_r((lo::<2, 4>(v96)), a2), v64);
							v103 = v100;
							break 'b17;
						} else {
							v103 = v64;
							break 'b17;
						}
					}
					v104 = bsl_r(v49, v103, splat(if false { u32::MAX } else { 0 }));
					v53 = v104;
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v53;
}

/// `fx_wants`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9668dc95107953fc(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(40u64 as u64));
			v18 = lda_u32(v17, v1);
			v20 = ceq_r(v18, splat(0u32 as u32));
			v21 = and_r(v1, v20);
			v22 = bic_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				'b8: {
					v29 = lda_u32(v17, v22);
					v31 = ceq_r(v29, splat(1u32 as u32));
					v32 = and_r(v22, v31);
					v33 = any(&v32);
					if v33 {
						v36 = ceq_r(a2, R([vdupq_n_u32(0); 2]));
						v37 = v36;
						v38 = bic_r(v32, v37);
						v40 = lda_u32(add64(a0, splat64(44u64 as u64)), v38);
						v42 = orr_r(v36, cne_r(v40, splat(1u32 as u32)));
						v45 = bsl_r(v32, orr_r(v42, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) })), splat(if true { u32::MAX } else { 0 }));
						v46 = orr_r(v21, v32);
						(v49, v50) = (v46, v45);
						break 'b8;
					} else {
						(v49, v50) = (v21, splat(if true { u32::MAX } else { 0 }));
						break 'b8;
					}
				}
				v51 = bic_r(v22, v49);
				v52 = any(&v51);
				if v52 {
					v54 = a2;
					v55 = and_r(v51, v54);
					v57 = lda_u32(add64(a0, splat64(44u64 as u64)), v55);
					v59 = and_r(a2, ceq_r(v57, splat(2u32 as u32)));
					v62 = bsl_r(v51, and_r(v59, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) })), v50);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v50;
					break 'b5;
				}
			} else {
				v27 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v25 = i710cc2bcdc05281a(cx, fp.wrapping_add(0), v1, v11, a1, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9676aaf860c32eaf(cx: Cx) {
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
	if258954d67deffe3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `order_passes_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i96ba10d092d2b0fc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v29: u32;
	let mut v26: u32;
	'b3: {
		v0 = k;
		v9 = (fp as u64).wrapping_add(12032);
		v10 = (fp as u64).wrapping_add(31744);
		iebdbe74d80349d9e(cx, fp.wrapping_add(17408), v0, a0, a1, a2, v9.wrapping_sub(v10));
		v14 = (((v9.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v9.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v18 = ((((v9.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = if4d177b29973b08b(cx, fp.wrapping_add(17408), v0, a0, v20);
		if v18 {
			v29 = 0u32;
			break 'b3;
		} else {
			v26 = (((v21.wrapping_add(((v16 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 < v14)) {
				v29 = v14;
				break 'b3;
			} else {
				v29 = 0u32;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `wave_join_count_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i96c6fd6d30e4224d(cx: Cx) {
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
	i9c5023ede9b973a1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_ixplaces_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i96cda238d05002cd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v61: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v53: u32;
	let mut v54: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(54272);
		i3e5a1de908f58da4(cx, fp.wrapping_add(34304), v2, a0, a1, a2, true, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(37376);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(34304), v2, v18, v15, v19.wrapping_sub(v20));
		v23 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v2, a0, v23);
		v26 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = if4d177b29973b08b(cx, fp.wrapping_add(34304), v2, a0, v26);
		v28 = (fp as u64).wrapping_add(34304);
		core::ptr::copy((v19 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v33 = (fp as u64).wrapping_add(25600);
		v34 = (fp as u64).wrapping_add(48128);
		i4994edc55f0d4ba8(cx, fp.wrapping_add(34304), v2, v27, v10, v32, v33.wrapping_sub(v34));
		core::ptr::copy((v19 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v38 = (((v28 as u64)) as *const u64).read_unaligned();
		v40 = (((v38.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v40 != 0u32)) {
			v61 = 0u32;
			break 'b3;
		} else {
			v44 = (fp as u64).wrapping_add(32256);
			v45 = (fp as u64).wrapping_add(44032);
			ibfb62eabf996964c(cx, fp.wrapping_add(34304), v2, v10, v44.wrapping_sub(v45));
			v48 = (((v44 as u64)) as *const u32).read_unaligned();
			v49 = (fp as u64).wrapping_add(33024);
			ibfb62eabf996964c(cx, fp.wrapping_add(34304), v2, v10, v49.wrapping_sub(v45));
			v53 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v54 = v48.wrapping_add(v53);
			core::ptr::copy((v19 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
			v56 = (((v28 as u64)) as *const u64).read_unaligned();
			v58 = (((v56.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v59 = v54.wrapping_mul(v58);
			v61 = v59;
			break 'b3;
		}
	}
	return v61;
}

/// `ch_maps_in`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i970536bf45044709(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v25: u32;
	let mut v22: u32;
	let mut v29: u32;
	let mut v32: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v43: u32;
	'b4: {
		v1 = k;
		v10 = a1.wrapping_add(48u32);
		v14 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v14)) {
			(v17, v18, v19) = (v10, 0u32, 0u32);
			'l3: loop {
				'b7: {
					v22 = (((a0.wrapping_add(((v17 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v22 == 9u32)) {
						v29 = v18.wrapping_add(1u32);
						v32 = v29;
						break 'b7;
					} else {
						v32 = v18;
						break 'b7;
					}
				}
				v36 = (((a0.wrapping_add(((v17.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v40 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))));
				v41 = any(&v1);
				if v41 {
					v43 = v19.wrapping_add(1u32);
					if v41 {
						if ((v43 < v14)) {
							(v17, v18, v19) = (v40, v32, v43);
							continue 'l3;
						} else {
							v25 = v32;
							break 'b4;
						}
					} else {
						v25 = v32;
						break 'b4;
					}
				} else {
					v25 = v32;
					break 'b4;
				}
			}
		} else {
			v25 = 0u32;
			break 'b4;
		}
	}
	return v25;
}

/// `fx_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i97439b2d2d184305(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u64, a7: u64) {
	let mut v3: R<2>;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	v3 = k;
	v23 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	v28 = (fp as u64).wrapping_add(3584);
	v29 = a7.wrapping_add(v28);
	(((v29.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v29.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v29.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v29.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v29.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(a3);
	(((v29.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(a4);
	(((v29.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v23);
	(((v29.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v25);
	(((v29.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v27);
	(((v29.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(a5);
	return ;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i979b129a2137f23c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v41: R<2>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = add_r(splat(v23 as u32), mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(v25)[first(&v36) & 7] as u32);
			v38 = (words2(a2)[first(&v36) & 7] as u32);
			v39 = i027c0fe64d458d59(cx, fp.wrapping_add(3072), v36, a0, v37, v13, v38);
			v40 = bsl_w(v36, splat64(v39 as u64), v29);
			v41 = bic_r(v27, v36);
			(v27, v28, v29) = (v41, v36, v40);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `po_rows`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i979e53795f407ee3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v7: R<4>;
	let mut v39: u64;
	let mut v8: R<4>;
	let mut v40: u64;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	'b5: {
		v1 = k;
		v7 = fla((fp as u64).wrapping_add(11264), 4);
		v39 = (fp as u64).wrapping_add(11264);
		v8 = fla((fp as u64).wrapping_add(11520), 4);
		v40 = (fp as u64).wrapping_add(11520);
		v9 = ic9af90d93669e8bd(cx, fp.wrapping_add(12800), v1, a0, a1, splat(a2 as u32), v39, v40);
		v11 = ceq_r(v9, splat(4294967295u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v18 = cne_r(v16, splat(4294967295u32 as u32));
				v19 = and_r(v13, v18);
				v20 = bic_r(v13, v18);
				v21 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v22 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v23 = bsl_r(v20, v22, v21);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v13, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i09a412652f69fed9(cx, fp.wrapping_add(12800), v26, a0, v23, splat64(0u64 as u64), splat(0u32 as u32));
					v33 = bsl_w(v26, v32, splat64(0u64 as u64));
					v36 = v33;
					break 'b6;
				} else {
					v36 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v37 = bsl_w(v13, v36, splat64(0u64 as u64));
			v30 = v37;
			break 'b5;
		} else {
			v30 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

