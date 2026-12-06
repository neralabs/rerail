//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `ch_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i21e621b206364260(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8192), 376);
			v19 = (fp as u64).wrapping_add(40192);
			v20 = (fp as u64).wrapping_add(52224);
			i175e58e74df58048(cx, fp.wrapping_add(76800), v1, a0, v14);
			v22 = (fp as u64).wrapping_add(94720);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 376);
			core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 376);
			v25 = (fp as u64).wrapping_add(40496);
			(((v25 as u64)) as *mut u32).write_unaligned(2u32);
			v27 = (fp as u64).wrapping_add(40472);
			(((v27 as u64)) as *mut u64).write_unaligned(16u64);
			v29 = (fp as u64).wrapping_add(40456);
			(((v29 as u64)) as *mut i64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(40464);
			(((v31 as u64)) as *mut i64).write_unaligned(a2);
			v33 = (fp as u64).wrapping_add(64512);
			core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 376);
			v35 = (fp as u64).wrapping_add(20224);
			core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 376);
			cpy(at((fp as u64).wrapping_add(8192), iota(0), 376), [(v35 as u64); 8], &v1, 376);
			v38 = ie992af5b148089a0(cx, fp.wrapping_add(33280), v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = ifbc6126f5f295dec(cx, fp.wrapping_add(33280), v49, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v54 = eq64(v53, splat64(a3 as u64));
							v55 = v54;
							v56 = and_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v60 = ifbc6126f5f295dec(cx, fp.wrapping_add(33280), v56, a0, splat(v14 as u32), v43, splat(3u32 as u32));
								v62 = bsl_r(v56, eq64(v60, splat64(a4 as u64)), v54);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v54;
								break 'b11;
							}
						}
						v66 = v65;
						v67 = and_r(v49, v66);
						v69 = bsl_r(v67, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v71 = ie992af5b148089a0(cx, fp.wrapping_add(33280), v49, v18);
							(v42, v43, v44) = (v49, v71, v69);
							continue 'l4;
						} else {
							v40 = v69;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i21eaddd435639dcb(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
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
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i6ae7865b0fe9c5fe(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `plan_order_order_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i21ee92f51f4d24bf(cx: Cx) {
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
	id50daa06b1c8c326(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_count_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2273a679b983084e(cx: Cx) {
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
	i7f54b8a690bea2e3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_fn_entries`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i22b03577d4996ff1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v19 = add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), a1));
			v23 = lda_u32_o(add64(a0, cat_w(add_r(v19, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
			v25 = and_r(R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			(v31, v32) = (1u32, v25);
			'l3: loop {
				'b9: {
					v38 = lda_u32(add64(a0, cat_w(add_r(v19, splat(4u32.wrapping_mul(1u32.wrapping_add(v31)) as u32)), R([vdupq_n_u32(0); 2]))), v0);
					v39 = cne_r(v38, splat(0u32 as u32));
					v41 = and_r(R(core::array::from_fn(|r| vshlq_u32(v38.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v44 = and_r(v39, cgt_r(v41, v32));
					v45 = and_r(v0, v44);
					v46 = bsl_r(v45, v41, v32);
					v47 = any(&v0);
					if v47 {
						v51 = v31.wrapping_add(1u32);
						if v47 {
							if ((v51 < 3u32)) {
								(v31, v32) = (v51, v46);
								continue 'l3;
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
				v49 = add_r(v46, splat(1u32 as u32));
				v29 = v49;
				break 'b4;
			}
		} else {
			v27 = ibf2cfa2557d6559a(cx, fp.wrapping_add(0), v0, v12, a1);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `semi_change_semi_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i22b45600b2047780(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	i10479d4debb85a5b(cx, fp.wrapping_add(21504), v7);
	v55 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ia215259217eebe44(cx, fp.wrapping_add(21504), v7, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i6506bd37c82c5674(cx, fp.wrapping_add(21504), v7, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v122 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v123 = if4d177b29973b08b(cx, fp.wrapping_add(21504), v7, v52, v122);
			v125 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v126 = if4d177b29973b08b(cx, fp.wrapping_add(21504), v7, v52, v125);
			v128 = (((v66.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v129 = if4d177b29973b08b(cx, fp.wrapping_add(21504), v7, v52, v128);
			idee5352c47cfb280(cx, fp.wrapping_add(21504), v7, v52, v69, true, v123, v126, v129, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `work_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i22d96c7c8f2830dc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	v1 = k;
	v23 = (!63u32);
	v26 = a0.wrapping_add(((((623u32 & v23)) as u64)));
	v29 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v30 = mul_r(splat(4u32 as u32), a1);
	v33 = and_r(add_r(add_r(splat(64u32 as u32), v30), splat(63u32 as u32)), splat(v23 as u32));
	v36 = and_r(add_r(add_r(v33, v30), splat(63u32 as u32)), splat(v23 as u32));
	v39 = and_r(add_r(add_r(v36, v30), splat(63u32 as u32)), splat(v23 as u32));
	v41 = mul_r(splat(4u32 as u32), add_r(v29, splat(1u32 as u32)));
	v44 = and_r(add_r(add_r(v39, v41), splat(63u32 as u32)), splat(v23 as u32));
	v47 = and_r(add_r(add_r(v44, v41), splat(63u32 as u32)), splat(v23 as u32));
	v50 = and_r(add_r(add_r(v47, v30), splat(63u32 as u32)), splat(v23 as u32));
	v53 = and_r(add_r(add_r(v50, v30), splat(63u32 as u32)), splat(v23 as u32));
	v56 = and_r(add_r(add_r(v53, v30), splat(63u32 as u32)), splat(v23 as u32));
	v58 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v61 = and_r(add_r(add_r(v56, v58), splat(63u32 as u32)), splat(v23 as u32));
	v64 = and_r(add_r(add_r(v61, v30), splat(63u32 as u32)), splat(v23 as u32));
	v67 = and_r(add_r(add_r(v64, v58), splat(63u32 as u32)), splat(v23 as u32));
	v68 = fla((fp as u64).wrapping_add(3072), 64);
	stj_u64(v1, splat64(v26 as u64), |j| (((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, a1, |j| (((fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v29, |j| (((fp as u64).wrapping_add(3072).wrapping_add(12u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v33, |j| (((fp as u64).wrapping_add(3072).wrapping_add(20u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v36, |j| (((fp as u64).wrapping_add(3072).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v39, |j| (((fp as u64).wrapping_add(3072).wrapping_add(28u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v44, |j| (((fp as u64).wrapping_add(3072).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v47, |j| (((fp as u64).wrapping_add(3072).wrapping_add(36u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v50, |j| (((fp as u64).wrapping_add(3072).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v53, |j| (((fp as u64).wrapping_add(3072).wrapping_add(44u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v56, |j| (((fp as u64).wrapping_add(3072).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v61, |j| (((fp as u64).wrapping_add(3072).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v64, |j| (((fp as u64).wrapping_add(3072).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v67, |j| (((fp as u64).wrapping_add(3072).wrapping_add(60u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	return ;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i22e56d8b59cf9289(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v34: u32;
	'b3: {
		v0 = k;
		v9 = ifc93191ed8552634(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
		v13 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v9 < v14)) {
			v19 = v9;
			break 'b3;
		} else {
			v19 = v14;
			break 'b3;
		}
	}
	'b6: {
		v20 = ifc93191ed8552634(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
		v21 = ie2b5892b6ff34883(cx, fp.wrapping_add(5120), v0, a0, a1, a2, 2u32, a3);
		v23 = v20.wrapping_add(((v21 as u32)));
		if ((v23 < v19)) {
			v28 = v19;
			break 'b6;
		} else {
			v28 = v23;
			break 'b6;
		}
	}
	'b9: {
		v29 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v28 < v29)) {
			v34 = v28;
			break 'b9;
		} else {
			v34 = v29;
			break 'b9;
		}
	}
	return v34;
}

/// `consolidate_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i22f5ed714085f554(cx: Cx) {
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
	i65962568cb47a73e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_terms_from`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i230de73d656ef0a5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<2>;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: u32;
	let mut v24: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: bool;
	let mut v48: bool;
	let mut v50: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v60: bool;
	let mut v63: u32;
	let mut v66: u32;
	v5 = k;
	v15 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v16 = (v15 == 1u32);
	(v18, v19) = (0u32, true);
	'l1: loop {
		'b4: {
			v21 = 384u32.wrapping_add(8u32.wrapping_mul(v18));
			v24 = (((a1.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
			if v16 {
				v34 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v18)) as u64))) as u64)) as *const u32).read_unaligned();
				v37 = v34;
				break 'b4;
			} else {
				v37 = 0u32;
				break 'b4;
			}
		}
		'b7: {
			v38 = v24.wrapping_add(v37);
			v42 = (((a1.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 < v42)) {
				v47 = false;
				break 'b7;
			} else {
				v47 = v19;
				break 'b7;
			}
		}
		'b12: {
			v48 = any(&v5);
			if v48 {
				v50 = v18.wrapping_add(1u32);
				if v48 {
					if ((v50 < 8u32)) {
						(v18, v19) = (v50, v47);
						continue 'l1;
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
		'b17: {
			v27 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			if v28 {
				v60 = v28;
				break 'b17;
			} else {
				v60 = v47;
				break 'b17;
			}
		}
		'b20: {
			if v60 {
				v63 = (((a0.wrapping_add(568u64) as u64)) as *const u32).read_unaligned();
				v66 = v63;
				break 'b20;
			} else {
				v66 = 0u32;
				break 'b20;
			}
		}
		return v66;
	}
}

/// `runs_index`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i232a440dfe0fdfd0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v130: R<2>;
	let mut v131: u32;
	let mut v132: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v186: R<2>;
	let mut v222: R<2>;
	let mut v223: u32;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v224: bool;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v301: R<4>;
	let mut v303: R<2>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<4>;
	let mut v320: R<2>;
	let mut v182: u32;
	let mut v264: R<2>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v274: R<2>;
	let mut v277: R<4>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v284: R<2>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v294: R<2>;
	let mut v298: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = (l64(a0)[first(&v18) & 7] as u64);
	v40 = eq64(a0, splat64(v38 as u64));
	v41 = bic_r(v18, v40);
	v42 = any(&v41);
	if v42 {
		v44 = i9c21e54fd48442d5(cx, fp.wrapping_add(4608), v18, a0, a1);
		v46 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v48 = add64(a0, v46);
		v50 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v52 = and_r((lo::<2, 4>(v44)), v50);
		(v56, v57, v58, v59) = (v18, v52, splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v62 = add64(v48, mul64(cat_w(v57, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v63 = { let a = l64(v62); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v56); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v56, v65);
				v67 = any(&v66);
				if v67 {
					v70 = { let a = l64(v62); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v66); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					v71 = bsl_r(v66, v70, v63);
					v73 = ceq_r(v71, splat(0u32 as u32));
					v74 = and_r(v66, v73);
					v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v58);
					v76 = orr_r(v59, v74);
					v77 = bic_r(v66, v76);
					v79 = ceq_r(v71, splat(4294967295u32 as u32));
					v80 = and_r(v77, v79);
					(v83, v84, v85, v86) = (v76, v80, v71, v75);
					break 'b6;
				} else {
					(v83, v84, v85, v86) = (v59, v22, v63, v58);
					break 'b6;
				}
			}
			'b9: {
				v87 = bic_r(v56, v83);
				v88 = bic_r(v87, v84);
				v89 = any(&v88);
				if v89 {
					v92 = ib9f2d21b0b6afccf(cx, fp.wrapping_add(4608), v88, a0, sub_r(v85, splat(1u32 as u32)), a1);
					v93 = v92;
					v94 = and_r(v88, v93);
					v95 = orr_r(v83, v94);
					v96 = bic_r(v88, v95);
					v97 = bic_r(v96, v84);
					v100 = bsl_r(v97, and_r(add_r(v57, splat(1u32 as u32)), v50), v57);
					(v103, v104) = (v95, v100);
					break 'b9;
				} else {
					(v103, v104) = (v83, v57);
					break 'b9;
				}
			}
			v105 = bic_r(v56, v103);
			v106 = any(&v105);
			if v106 {
				(v56, v57, v58, v59) = (v105, v104, v86, v103);
				continue 'l3;
			} else {
				'b15: {
					v110 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v112 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]));
					sta_u32_o(add64(a0, add64(v110, v112)), v18, v104);
					v117 = v86;
					v118 = and_r(v18, v117);
					v119 = any(&v118);
					if v119 {
						v122 = lda_u32(add64(a0, splat64(344u64 as u64)), v118);
						(v130, v131) = (v118, 0u32);
						'l14: loop {
							v132 = any(&v130);
							if v132 {
								v135 = clt_r(splat(v131 as u32), v122);
								v136 = and_r(v130, v135);
								v137 = any(&v136);
								if v137 {
									'b30: {
										v144 = lda_u64(add64(a0, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v131)) as u64)) as u64)), v136);
										v146 = eq64(v144, splat64(0u64 as u64));
										v147 = and_r(v136, v146);
										v148 = bic_r(v136, v147);
										v149 = any(&v148);
										if v149 {
											v152 = v144;
											v153 = add64(a0, v152);
											v154 = i76a67fe81132699f(cx, fp.wrapping_add(4608), v148, a0, a1, splat(v131 as u32));
											v164 = add64(v153, mul64(cat_w(and_r((lo::<2, 4>(shr64(mul64(v154, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v50), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v166 = { let a = l64(v164); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v148); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v167 = v152;
											sta_u32(add64(a0, add64(mul64(shr64(add64(add64(v167, mul64(splat64(4u64 as u64), add64(cat_w(v50, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v112)), v148, v166);
											break 'b30;
										} else {
											break 'b30;
										}
									}
									if v137 {
										v182 = v131.wrapping_add(1u32);
										(v130, v131) = (v136, v182);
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
				'b23: {
					v126 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v127 = and_r(v18, v126);
					v128 = any(&v127);
					if v128 {
						v186 = lda_u32(add64(a0, splat64(344u64 as u64)), v127);
						(v222, v223) = (v127, 0u32);
						'l22: loop {
							v224 = any(&v222);
							if v224 {
								v227 = clt_r(splat(v223 as u32), v186);
								v228 = and_r(v222, v227);
								v229 = any(&v228);
								if v229 {
									'b38: {
										v232 = i76a67fe81132699f(cx, fp.wrapping_add(4608), v228, a0, a1, splat(v223 as u32));
										v233 = v232;
										v237 = lda_u8(add64(a0, splat64(((376u32.wrapping_add(v223) as u64)) as u64)), v228);
										v239 = ceq_r(v237, splat(1u32 as u32));
										v240 = v233;
										v242 = eor_r(v240, splat64(9223372036854775808u64 as u64));
										v243 = v239;
										v244 = bic_r(v228, v243);
										v245 = lo::<2, 4>(v242);
										v249 = bsl_r(v244, eor_r(((lo::<2, 4>(v240))), splat(2147483648u32 as u32)), v245);
										v252 = bsl_r(v244, splat(0u32 as u32), (lo::<2, 4>(shr64(v242, (32u64 as u32) % 64))));
										v253 = add64(a0, splat64(776u64 as u64));
										v256 = add64(v253, splat64(((16u32.wrapping_mul(v223) as u64)) as u64));
										v257 = { let a = l64(v256); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v259 = clt_r(v249, v257);
										v260 = and_r(v228, v259);
										v261 = any(&v260);
										if v261 {
											{ let a = l64(v256); let xs = words2(v249); let ys = [0; 8]; let b = bits(&v260); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v267 = add64(v256, splat64(4u64 as u64));
										v268 = { let a = l64(v267); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v270 = cgt_r(v249, v268);
										v271 = and_r(v228, v270);
										v272 = any(&v271);
										if v272 {
											{ let a = l64(v267); let xs = words2(v249); let ys = [0; 8]; let b = bits(&v271); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v277 = add64(v256, splat64(8u64 as u64));
										v278 = { let a = l64(v277); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v280 = clt_r(v252, v278);
										v281 = and_r(v228, v280);
										v282 = any(&v281);
										if v282 {
											{ let a = l64(v277); let xs = words2(v252); let ys = [0; 8]; let b = bits(&v281); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v287 = add64(v256, splat64(12u64 as u64));
										v288 = { let a = l64(v287); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v290 = cgt_r(v252, v288);
										v291 = and_r(v228, v290);
										v292 = any(&v291);
										if v292 {
											{ let a = l64(v287); let xs = words2(v252); let ys = [0; 8]; let b = bits(&v291); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v229 {
										v298 = v223.wrapping_add(1u32);
										(v222, v223) = (v228, v298);
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				'b33: {
					v190 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v192 = add64(a0, v190);
					v195 = add64(v192, mul64(cat_w(v104, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v197 = { let a = l64(v195); let xs = words2(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v200 = v197;
					v201 = ceq_r(v200, splat((0i64 as i32) as u32));
					v204 = and_r(v201, cne_r(a2, splat((0i64 as i32) as u32)));
					v205 = bic_r(v18, v204);
					v206 = bsl_r(v205, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v207 = cne_r(v200, splat((0i64 as i32) as u32));
					v211 = and_r(v207, ceq_r(add_r(v200, a2), splat((0i64 as i32) as u32)));
					v212 = bic_r(v18, v211);
					v216 = sub_r(v206, bsl_r(v212, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v218 = cne_r(v216, splat((0i64 as i32) as u32));
					v219 = and_r(v18, v218);
					v220 = any(&v219);
					if v220 {
						v301 = add64(a0, splat64(644u64 as u64));
						{ let a = l64(v301); let xs = words2(v216); let ys = [0; 8]; let b = bits(&v219); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v307 = mul64(v44, sx64(a2));
				v308 = add64(a0, splat64(636u64 as u64));
				v309 = lo::<2, 4>(v307);
				v310 = { let a = l64(v308); let xs = words2(v309); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v313 = clt_r(add_r(v310, v309), v310);
				v314 = bic_r(v18, v313);
				v315 = bsl_r(v314, splat(0u32 as u32), splat(1u32 as u32));
				v316 = add64(a0, splat64(640u64 as u64));
				{ let a = l64(v316); let xs = words2(add_r((lo::<2, 4>(shr64(v307, (32u64 as u32) % 64))), v315)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			}
		}
	} else {
		i064b1c4adf191a93(cx, fp.wrapping_add(0), v18, v38, a1, a2);
		return ;
	}
}

/// `chains_count`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i236dd652ac725f2e(cx: Cx) {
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
	i04f4725db710458c(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_flips`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2372d320e9ab8e60(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: i32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b5: {
		v1 = k;
		v21 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
		v25 = lda_u32_o(add64(v21, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v30 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v31 = and_r(v1, v30);
		v32 = bic_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v32);
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v51 = lda_u32_o(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32)))), R([vdupq_n_u32(0); 2]))), v32);
				v52 = lda_u64(v35, v32);
				if v37 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v62 = lda_u32_o(add64(v52, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v56 as u32)))), R([vdupq_n_u32(0); 2]))), v32);
				v63 = i75ff4cbc48628b1e(cx, fp.wrapping_add(11264), v32, a0, a1, a2, v51, a3, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v32, v65);
				v67 = any(&v66);
				if v67 {
					v69 = i75ff4cbc48628b1e(cx, fp.wrapping_add(11264), v66, a0, a1, a2, v51, a3, v51);
					v71 = bsl_r(v66, ceq_r(v69, a3), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v32, v74, splat(if true { u32::MAX } else { 0 }));
			v40 = v75;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `po_subset`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i23d9b414ad87736a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v16: R<2>;
	let mut v25: R<2>;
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
					v25 = add_r(add_r(a1, splat(114688u32 as u32)), splat(v12 as u32));
					v28 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v25), 1);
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

/// `ch_step_term`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i240478670ac6ae48(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	'b3: {
		v1 = k;
		v11 = ief20175c748a8ffd(cx, fp.wrapping_add(9216), v1, a0, a1, a2, a3, a4, a5);
		sta_u64_o(a6, v1, splat64((0i64 as i64) as u64));
		v14 = ceq_r(v11, splat(4294967295u32 as u32));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = i49078503fdf0fdfd(cx, fp.wrapping_add(9216), v15, a0, a2, cat_w(v11, R([vdupq_n_u32(0); 2])), a6);
			v20 = bsl_r(v15, v19, splat(0u32 as u32));
			v23 = v20;
			break 'b3;
		} else {
			v23 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v23;
}

/// `wave_head_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i244707299d3e0e6c(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `wv_adder`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i24ae4739b9d50461(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v32: R<2>;
	let mut v55: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	v13 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(v13 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v15), 1);
	v19 = add_r(v18, splat(24u32 as u32));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v19), 1);
	(v24, v25, v26, v27) = (v1, 0u32, splat(v9 as u32), v5);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v36 = cle_r(splat(v25 as u32), v22);
				v37 = and_r(v24, v36);
				v38 = any(&v37);
				if v38 {
					v41 = i15e3c223888abed2(cx, fp.wrapping_add(2048), v37, a0, a1, v25);
					v42 = add_r(v41, splat(24u32 as u32));
					v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v42), 1);
					v47 = ceq_r(v45, a2);
					v48 = and_r(v37, v47);
					v49 = bsl_r(v48, v41, v26);
					v50 = orr_r(v27, v48);
					v51 = bic_r(v37, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v30, v31) = (v50, v49);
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
		v32 = bic_r(v1, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `probe_price`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i24c7728a0fa21108(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<4>;
	'b4: {
		v3 = k;
		v17 = 0u64;
		v18 = 0u32;
		v19 = false;
		v20 = (l64(a0)[first(&v3) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			(v31, v32, v33, v34, v35, v36, v37, v38) = (v3, a1, splat64(v17 as u64), splat(v18 as u32), splat(v18 as u32), splat(v18 as u32), splat(if v19 { u32::MAX } else { 0 }), splat64(0u64 as u64));
			'l3: loop {
				v39 = any(&v31);
				if v39 {
					v42 = cne_r(v32, splat(4294967295u32 as u32));
					v43 = and_r(v31, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v47 = fla((fp as u64).wrapping_add(6912), 80);
							v48 = fla((fp as u64).wrapping_add(9472), 80);
							v49 = (l64(a0)[first(&v43) & 7] as u64);
							v51 = eq64(a0, splat64(v49 as u64));
							v52 = bic_r(v43, v51);
							v53 = any(&v52);
							if v53 {
								i104bff03d31c4beb(cx, fp.wrapping_add(13312), v43, a0, v32);
								v57 = fla((fp as u64).wrapping_add(22016), 80);
								cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v43, 80);
								break 'b11;
							} else {
								ibac819690b708a79(cx, fp.wrapping_add(13312), v43, v49, v32);
								v61 = fla((fp as u64).wrapping_add(22016), 80);
								cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v43, 80);
								break 'b11;
							}
						}
						'b14: {
							cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v43, 80);
							v66 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(0u64)) as *const u8, iota(0), 80);
							v68 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(44u64)) as *const u8, iota(0), 80);
							v70 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v72 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v74 = cne_r(ld_u8(((fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
							v75 = bsl_w(v43, v66, v33);
							v76 = bsl_r(v43, v68, v34);
							v77 = bsl_r(v43, v70, v35);
							v78 = bsl_r(v43, v72, v36);
							v79 = bsl_r(v43, v74, v37);
							v81 = and_r((lo::<2, 4>(a2)), splat(15u32 as u32));
							v82 = v79;
							v83 = and_r(v43, v82);
							v84 = bic_r(v43, v82);
							v85 = cgt_r(a3, splat(0u32 as u32));
							v86 = v85;
							v87 = and_r(v83, v86);
							v92 = lda_u64(add64(v75, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v81)), R([vdupq_n_u32(0); 2]))), v87);
							v95 = and_r(and_r(v85, ne64(v92, splat64(0u64 as u64))), splat(1));
							v96 = any(&v84);
							if v96 {
								v98 = i93eae3c0eb9d9b26(cx, fp.wrapping_add(13312), v84, v47, a2, a3);
								v100 = bsl_r(v84, and_r(v98, splat(1)), v95);
								v103 = v100;
								break 'b14;
							} else {
								v103 = v95;
								break 'b14;
							}
						}
						v105 = cne_r(v103, R([vdupq_n_u32(0); 2]));
						v106 = bic_r(v43, v105);
						v111 = bsl_w(v43, add64(v38, bsl_w(v106, cat_w(sub_r(v77, v76), R([vdupq_n_u32(0); 2])), splat64(1u64 as u64))), v38);
						(v31, v32, v33, v34, v35, v36, v37, v38) = (v43, v78, v75, v76, v77, v78, v79, v111);
						continue 'l3;
					} else {
						v29 = v38;
						break 'b4;
					}
				} else {
					v29 = v38;
					break 'b4;
				}
			}
		} else {
			v27 = i20fc58aec80d2e9d(cx, fp.wrapping_add(0), v3, v20, a1, a2, a3);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i24ecee6b4b0a30dc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = i8e8586e8dbd5f0d2(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	ibac819690b708a79(cx, fp.wrapping_add(9728), v0, a0, v5);
	v8 = fla((fp as u64).wrapping_add(18432), 80);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 80);
	v10 = i3d8942b4259a74be(cx, fp.wrapping_add(9728), v0, v6, splat(a2 as u32), a3);
	return v10;
}

/// `sk_label_grow`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i252fd9d32ca5d801(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v35: bool;
	let mut v37: u32;
	let mut v47: u32;
	let mut v39: u32;
	let mut v48: u64;
	let mut v51: u64;
	let mut v55: i64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v73: bool;
	let mut v91: u32;
	let mut v75: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v100: bool;
	let mut v106: u32;
	let mut v114: u32;
	let mut v83: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v126: u32;
	let mut v130: i64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v141: u32;
	let mut v146: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v164: u64;
	let mut v151: bool;
	let mut v168: u32;
	v4 = k;
	v21 = a0.wrapping_add(48u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = a0.wrapping_add(56u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	if ((2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32))) <= v23)) {
		return ;
	} else {
		if ((v23 >= 2048u32)) {
			return ;
		} else {
			'b8: {
				v35 = (0u32 < v23);
				if v35 {
					v37 = 0u32;
					'l7: loop {
						v47 = 0u32;
						'l9: loop {
							'b18: {
								v48 = a0.wrapping_add(18768u64);
								v51 = v48.wrapping_add((((v37 as u64)).wrapping_mul(16u64)));
								v55 = (((v51.wrapping_add((((v47 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
								v56 = (v55 as u64);
								v57 = a0.wrapping_add(51536u64);
								v58 = 4u32.wrapping_mul(v37);
								v60 = v58.wrapping_add(2u32.wrapping_mul(v47));
								v63 = v57.wrapping_add((((v60 as u64)).wrapping_mul(4u64)));
								(((v63 as u64)) as *mut u32).write_unaligned(((v56 as u32)));
								v69 = v57.wrapping_add((((v60.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v69 as u64)) as *mut u32).write_unaligned(((v56.wrapping_shr(32u64 as u32) as u32)));
								v73 = any(&v4);
								if v73 {
									v75 = v47.wrapping_add(1u32);
									if v73 {
										if ((v75 < 2u32)) {
											v47 = v75;
											continue 'l9;
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								} else {
									break 'b18;
								}
							}
							if v73 {
								v83 = v37.wrapping_add(1u32);
								if v73 {
									if ((v83 < v23)) {
										v37 = v83;
										continue 'l7;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					}
				} else {
					break 'b8;
				}
			}
			'b15: {
				v39 = 2u32.wrapping_mul(v23);
				(((v21 as u64)) as *mut u64).write_unaligned(((v39 as u64)));
				if ((0u32 < v39)) {
					v91 = 0u32;
					'l14: loop {
						v92 = a0.wrapping_add(18768u64);
						v95 = v92.wrapping_add((((v91 as u64)).wrapping_mul(16u64)));
						(((v95.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
						(((v95.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
						v100 = any(&v4);
						if v100 {
							v106 = v91.wrapping_add(1u32);
							if v100 {
								if ((v106 < v39)) {
									v91 = v106;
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
			(((v24 as u64)) as *mut u64).write_unaligned(0u64);
			if v35 {
				v114 = 0u32;
				'l29: loop {
					'b38: {
						v115 = a0.wrapping_add(51536u64);
						v116 = 4u32.wrapping_mul(v114);
						v120 = (((v115.wrapping_add((((v116 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v121 = (v120 as u64);
						v126 = (((v115.wrapping_add((((v116.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v130 = (((v121 | (((v126 as u64)).wrapping_shl(32u64 as u32)))) as i64);
						v135 = (((v115.wrapping_add((((v116.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v136 = (v135 as u64);
						v141 = (((v115.wrapping_add((((v116.wrapping_add(3u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v146 = (((((v136 | (((v141 as u64)).wrapping_shl(32u64 as u32)))) as i64)) as u64);
						if ((v130 == (-1i64 as i64))) {
							break 'b38;
						} else {
							v154 = i7c7e4c299a763f3b(cx, fp.wrapping_add(2048), v4, a0, v130);
							v155 = a0.wrapping_add(18768u64);
							v158 = v155.wrapping_add((((v154 as u64)).wrapping_mul(16u64)));
							(((v158.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v130);
							v161 = v158.wrapping_add(8u64);
							(((v161 as u64)) as *mut i64).write_unaligned(((v146 as i64)));
							v164 = (((v24 as u64)) as *const u64).read_unaligned();
							(((v24 as u64)) as *mut u64).write_unaligned(v164.wrapping_add(1u64));
							break 'b38;
						}
					}
					v151 = any(&v4);
					if v151 {
						v168 = v114.wrapping_add(1u32);
						if v151 {
							if ((v168 < v23)) {
								v114 = v168;
								continue 'l29;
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
	}
}

/// `sk_group_remove`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2534fda0c6438d58(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<2>, a7: u32, a8: u64) {
	let mut v8: R<2>;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v87: R<4>;
	let mut v90: R<2>;
	let mut v93: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v109: R<2>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v112: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v140: R<2>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: u64;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v180: R<2>;
	v8 = k;
	v30 = a4.wrapping_add(40u32);
	v34 = (((a3.wrapping_add(((v30.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((v34 == 0u32)) {
		return ;
	} else {
		v39 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		if ((v39 != 3u64)) {
			'b9: {
				v43 = ceq_r(a6, splat(0u32 as u32));
				v44 = and_r(v8, v43);
				v45 = any(&v44);
				if v45 {
					i49a4ad068025a0f3(cx, fp.wrapping_add(9728), v44, a0, a1, a2, a3, a4, a5, 0u32, v34);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			return ;
		} else {
			'b10: {
				v47 = (((a0 as u64)) as *const u64).read_unaligned();
				if ((v47 < ((v34 as u64)))) {
					v56 = (v47 as u32);
					v59 = v56;
					break 'b10;
				} else {
					v59 = v34;
					break 'b10;
				}
			}
			(v61, v62) = (v8, a6);
			'l11: loop {
				'b16: {
					v63 = any(&v61);
					if v63 {
						v72 = clt_r(v62, splat(v59 as u32));
						v73 = and_r(v61, v72);
						v74 = any(&v73);
						if v74 {
							v77 = i46a82e6bbac143e5(cx, fp.wrapping_add(11264), v73, a3, splat(v30 as u32), v62, splat(1u32 as u32));
							v80 = i544d88d7863fb3a1(cx, fp.wrapping_add(9728), v73, a1, a2, (lo::<2, 4>(v77)), a5);
							v84 = i1c1e2874fff9787d(cx, fp.wrapping_add(10752), v73, 0u64, 0u32, v80);
							v85 = a0.wrapping_add(336u64);
							v87 = v84;
							v90 = lo::<2, 4>(and_r(shr64(v87, (8u64 as u32) % 64), splat64(255u64 as u64)));
							v93 = add64(splat64(v85 as u64), mul64(cat_w(v90, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v96 = eq64(and_r(v87, splat64(1u64 as u64)), splat64(0u64 as u64));
							v97 = bic_r(v73, v96);
							{ let a = at(0u64.wrapping_add((v85 as u64)), v90, 4); let xs = words2(sub_r(R([vdupq_n_u32(0); 2]), bsl_r(v97, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)))); let ys = [0; 8]; let b = bits(&v73); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v102 = a0.wrapping_add(51536u64);
							v104 = lo::<2, 4>(shr64(v87, (56u64 as u32) % 64));
							v106 = orr_r(shl64(v87, (8u64 as u32) % 64), splat64(128u64 as u64));
							(v109, v110, v111) = (v73, v106, splat(0u32 as u32));
							'l17: loop {
								'b25: {
									v112 = any(&v109);
									if v112 {
										v129 = eq64(and_r(v110, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
										v130 = and_r(v109, v129);
										v131 = any(&v130);
										if v131 {
											v135 = bsl_w(v130, shl64(v110, (1u64 as u32) % 64), v110);
											v137 = bsl_r(v130, add_r(v111, splat(1u32 as u32)), v111);
											(v109, v110, v111) = (v130, v135, v137);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v114 = add_r(v111, splat(1u32 as u32));
								v115 = mul_r(v104, splat(32u32 as u32));
								v117 = clt_r(v114, splat(32u32 as u32));
								v118 = bic_r(v73, v117);
								i296a4bfae7a24ff7(cx, fp.wrapping_add(9728), v73, add64(splat64(v102 as u64), mul64(cat_w(sub_r(add_r(v115, bsl_r(v118, splat(32u32 as u32), v114)), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))));
								if v74 {
									v140 = add_r(v62, splat(a7 as u32));
									(v61, v62) = (v73, v140);
									continue 'l11;
								} else {
									break 'b16;
								}
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				'b22: {
					v67 = ceq_r(a6, splat(0u32 as u32));
					v68 = and_r(v8, v67);
					v69 = any(&v68);
					if v69 {
						(((a0 as u64)) as *mut u64).write_unaligned(v47.wrapping_sub(((v59 as u64))));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				'b31: {
					if ((v59 != 0u32)) {
						(v154, v155) = (v8, a6);
						'l30: loop {
							v156 = any(&v154);
							if v156 {
								v159 = clt_r(v155, splat(256u32 as u32));
								v160 = and_r(v154, v159);
								v161 = any(&v160);
								if v161 {
									'b38: {
										v164 = a0.wrapping_add(80u64);
										v166 = add64(splat64(v164 as u64), cat_w(v155, R([vdupq_n_u32(0); 2])));
										v167 = ld_u8((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v160, v155), 1);
										v170 = cle_r(v167, splat(32u32 as u32));
										v171 = and_r(v160, v170);
										v172 = any(&v171);
										if v172 {
											v175 = ibd3972623797b50d(cx, fp.wrapping_add(9728), v171, a0, v155);
											{ let i = words2(v155); stj_u8(v171, v175, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b38;
										} else {
											break 'b38;
										}
									}
									if v161 {
										v180 = add_r(v155, splat(a7 as u32));
										(v154, v155) = (v160, v180);
										continue 'l30;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							} else {
								break 'b31;
							}
						}
					} else {
						break 'b31;
					}
				}
				return ;
			}
		}
	}
}

/// `atoms_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i253ba4c34de0c54e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v8 = lda_u64(a0, v2);
	v10 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	v11 = add_r(v10, splat(64u32 as u32));
	v14 = and_r(v11, splat(((!7u32)) as u32));
	v15 = lda_u64(a0, v2);
	v18 = lda_u32_o(add64(v15, cat_w(v11, R([vdupq_n_u32(0); 2]))), v2);
	v21 = add_r(v14, mul_r(v18, splat((8i64 as i32) as u32)));
	v26 = lda_u32_o(add64(v8, cat_w(add_r(v21, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
	return v26;
}

/// `probe_outside`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i255570899fcbba86(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v26: R<2>;
	let mut v14: u32;
	let mut v15: R<4>;
	let mut v17: i64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: i64;
	let mut v24: R<2>;
	'b3: {
		v1 = k;
		v9 = a0.wrapping_add(352u64);
		v10 = (((v9 as u64)) as *const u32).read_unaligned();
		if ((v10 == 4294967295u32)) {
			v26 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v14 = (((v9 as u64)) as *const u32).read_unaligned();
			v15 = i534f13e99c059cde(cx, fp.wrapping_add(4096), v1, a1, a2, v14);
			v17 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
			v18 = lt64s(v15, splat64(v17 as u64));
			v19 = v18;
			v20 = bic_r(v1, v19);
			v22 = (((base_on(&v20, (a0.wrapping_add(368u64) as u64)) as u64)) as *const i64).read_unaligned();
			v24 = orr_r(v18, lt64s(splat64(v22 as u64), v15));
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `merge_encwords_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i25607d8b69c9f93c(cx: Cx) {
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
	iceb24bb1e6a2d63a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_arg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i259c297111bff467(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v126: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(184u64 as u64));
			v21 = lda_u32(v20, v1);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v1, v23);
			v25 = bic_r(v1, v24);
			v26 = any(&v25);
			if v26 {
				'b8: {
					v32 = fla((fp as u64).wrapping_add(8192), 376);
					v33 = lda_u32(v20, v25);
					v34 = fla((fp as u64).wrapping_add(40192), 376);
					v35 = fla((fp as u64).wrapping_add(52224), 376);
					v36 = (l64(a0)[first(&v25) & 7] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v25, v38);
					v40 = any(&v39);
					if v40 {
						ia1dbe6f0ba96bcb0(cx, fp.wrapping_add(76800), v25, a0, v33);
						v44 = fla((fp as u64).wrapping_add(94720), 376);
						cpyb((fp as u64).wrapping_add(52224), (fp as u64).wrapping_add(94720), &v25, 376);
						break 'b8;
					} else {
						i7888dccf5d0f6cd9(cx, fp.wrapping_add(76800), v25, v36, v33);
						v48 = fla((fp as u64).wrapping_add(94720), 376);
						cpyb((fp as u64).wrapping_add(52224), (fp as u64).wrapping_add(94720), &v25, 376);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v25, 376);
				v52 = fla((fp as u64).wrapping_add(40496), 376);
				stj_u32(v25, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(40496)).wrapping_add(j as u64 * 376)) as *mut u8);
				v54 = fla((fp as u64).wrapping_add(40472), 376);
				stj_u64(v25, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40472)).wrapping_add(j as u64 * 376)) as *mut u8);
				v56 = fla((fp as u64).wrapping_add(40456), 376);
				stj_u64(v25, a1, |j| (((fp as u64).wrapping_add(40456)).wrapping_add(j as u64 * 376)) as *mut u8);
				v58 = fla((fp as u64).wrapping_add(40464), 376);
				stj_u64(v25, a2, |j| (((fp as u64).wrapping_add(40464)).wrapping_add(j as u64 * 376)) as *mut u8);
				v60 = fla((fp as u64).wrapping_add(64512), 376);
				cpyb((fp as u64).wrapping_add(64512), (fp as u64).wrapping_add(40192), &v25, 376);
				v62 = fla((fp as u64).wrapping_add(20224), 376);
				cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(64512), &v25, 376);
				cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20224), &v25, 376);
				v65 = ie992af5b148089a0(cx, fp.wrapping_add(33280), v25, v32);
				(v67, v68, v69, v70) = (v25, v65, splat(4294967295u32 as u32), v24);
				'l9: loop {
					'b14: {
						v71 = any(&v67);
						if v71 {
							v79 = cne_r(v68, splat(4294967295u32 as u32));
							v80 = and_r(v67, v79);
							v81 = any(&v80);
							if v81 {
								'b17: {
									v84 = lda_u32(v20, v80);
									v85 = if4d246773a9775bb(cx, fp.wrapping_add(33280), v80, a0, v84, v68, splat(2u32 as u32));
									v86 = eq64(v85, a3);
									v87 = v86;
									v88 = and_r(v80, v87);
									v89 = any(&v88);
									if v89 {
										v92 = lda_u32(v20, v88);
										v93 = if4d246773a9775bb(cx, fp.wrapping_add(33280), v88, a0, v92, v68, splat(3u32 as u32));
										v95 = bsl_r(v88, eq64(v93, a4), v86);
										v98 = v95;
										break 'b17;
									} else {
										v98 = v86;
										break 'b17;
									}
								}
								'b20: {
									v99 = v98;
									v100 = and_r(v80, v99);
									v101 = any(&v100);
									if v101 {
										v103 = lda_u32(v20, v100);
										v104 = if4d246773a9775bb(cx, fp.wrapping_add(33280), v100, a0, v103, v68, splat(4u32 as u32));
										v106 = bsl_r(v100, eq64(v104, a5), v98);
										v109 = v106;
										break 'b20;
									} else {
										v109 = v98;
										break 'b20;
									}
								}
								'b23: {
									v110 = v109;
									v111 = and_r(v80, v110);
									v112 = any(&v111);
									if v112 {
										v114 = lda_u32(v20, v111);
										v115 = if4d246773a9775bb(cx, fp.wrapping_add(33280), v111, a0, v114, v68, splat(5u32 as u32));
										v117 = bsl_r(v111, (lo::<2, 4>(v115)), v69);
										v118 = orr_r(v70, v111);
										(v121, v122) = (v118, v117);
										break 'b23;
									} else {
										(v121, v122) = (v70, v69);
										break 'b23;
									}
								}
								v123 = bic_r(v80, v121);
								v124 = any(&v123);
								if v124 {
									v126 = ie992af5b148089a0(cx, fp.wrapping_add(33280), v123, v32);
									(v67, v68, v69, v70) = (v123, v126, v122, v121);
									continue 'l9;
								} else {
									(v73, v74) = (v121, v122);
									break 'b14;
								}
							} else {
								(v73, v74) = (v70, v69);
								break 'b14;
							}
						} else {
							(v73, v74) = (v70, v69);
							break 'b14;
						}
					}
					v75 = bic_r(v25, v73);
					v76 = bsl_r(v75, splat(4294967295u32 as u32), v74);
					v30 = v76;
					break 'b5;
				}
			} else {
				v30 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i8987d95dbc1f2323(cx, fp.wrapping_add(0), v1, v14, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i25bb5dac0ecd126e(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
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
				v60 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v52, v58);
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
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `own_len`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i26138d0e7ea47327(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v9: bool;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v17: u32;
	let mut v25: u32;
	let mut v23: u32;
	'b3: {
		v1 = k;
		v9 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v9 {
			v17 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v25 = v17;
			break 'b3;
		} else {
			v23 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `part_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2633b6ad0665805b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v31: R<4>;
	'b3: {
		v2 = k;
		v11 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
		v13 = lda_u32_o(add64(v11, splat64(4u64 as u64)), v2);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u64(a1, v16);
			v21 = lda_u32(add64(a1, splat64(36u64 as u64)), v16);
			v26 = lda_u32_o(add64(v19, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v16);
			v27 = ief7d374970b94240(cx, fp.wrapping_add(10240), v16, a0, v26, v13);
			v28 = bsl_w(v16, v27, splat64((0i64 as i64) as u64));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v31;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i26590a09f0aae2f2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: u32;
	v1 = k;
	v10 = i9801d590de4f8da6(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
	v12 = lo::<2, 4>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<2, 4>(v10);
	v14 = ic4616e04d960080a(cx, fp.wrapping_add(3072), v1, a0, v12, 0u32, 4u32);
	v15 = lo::<2, 4>(v14);
	(v17, v18, v19) = (v1, 1u32, v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(splat(v18 as u32), v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i65cbde6666fa0aa2(cx, fp.wrapping_add(3072), v26, a0, a1, a2, v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), splat(v18 as u32)));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v37 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v26, v37, v34);
						continue 'l1;
					} else {
						v22 = v34;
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

/// `seq_val`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i26614a7829f90e74(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> i64 {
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
		v14 = ia9efdfbab2c53d93(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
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
					v27 = ic80b654f4154946e(cx, fp.wrapping_add(27648), v1, a0, v13.wrapping_add(a2), 0u32);
					v30 = v27;
					break 'b9;
				} else {
					v30 = (0i64 as i64);
					break 'b9;
				}
			}
			v31 = i4cd228033115ee3e(cx, fp.wrapping_add(13824), v1, v11, v14, v30);
			v20 = v31;
			break 'b5;
		} else {
			v20 = v14;
			break 'b5;
		}
	}
	return v20;
}

/// `wave_gate_pick_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2674ddb1178fa245(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v29: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v40: bool;
	let mut v43: u32;
	let mut v46: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = if4d177b29973b08b(cx, fp.wrapping_add(9216), v4, a0, v13);
		v15 = (((a2 as u64)) as *const u32).read_unaligned();
		v17 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 0u32);
		if v18 {
			v21 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v22 = (v21 == 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v18;
			break 'b3;
		}
	}
	'b6: {
		v26 = (v15 == 3u32);
		if v26 {
			v31 = v26;
			break 'b6;
		} else {
			v29 = (v15 == 4u32);
			if v29 {
				v34 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v35 = (v34 != 0u32);
				v31 = v35;
				break 'b6;
			} else {
				v31 = v29;
				break 'b6;
			}
		}
	}
	'b11: {
		if v25 {
			v40 = v31;
			break 'b11;
		} else {
			v40 = v25;
			break 'b11;
		}
	}
	'b14: {
		if v40 {
			v43 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v46 = v43;
			break 'b14;
		} else {
			v46 = 0u32;
			break 'b14;
		}
	}
	return v46;
}

/// `replace_rows_header_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i269c01effc0ec945(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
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
				v60 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v52, v58);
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
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i269e070a24978284(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = i08a94cfcba561213(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = if404ba874e05c5f4(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i26a1318073e947df(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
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
						v33 = i454ed5a14be26f1d(cx, fp.wrapping_add(2048), v27, a0, v32);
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
			v16 = i7bd41597041ef23e(cx, fp.wrapping_add(0), v1, v7, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

