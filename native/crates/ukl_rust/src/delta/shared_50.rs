//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_source_count`'s chunk of every lane.
pub(super) unsafe fn idcb19b207bf1cc7a(cx: Cx) {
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
	ia1c1f4b2f834ac0f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_encwords`'s chunk of every lane.
pub(super) unsafe fn idcefdfbf08f721cc(cx: Cx) {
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
	i4c9e6bda75f14978(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f17_length`, called.
#[inline]
pub(super) unsafe fn idd0d12a8edd59e51(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v1 = k;
	v8 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = i6742f808a9883b62(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<2, 4>(v8)), 2u32, 3u32, a3);
	return v12;
}

/// `room_of_room_of_items_inner`, called.
pub(super) unsafe fn idd238f7d0d408fb2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `order_seal`'s chunk of every lane.
pub(super) unsafe fn idd6ab48fb21e5967(cx: Cx) {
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
	i3fbc1f5883048211(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_parts`, called.
pub(super) unsafe fn idddac3504fb19f87(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u64, a4: R<2>) {
	let mut v1: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u64;
	let mut v60: R<4>;
	let mut v61: u32;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: u32;
	v1 = k;
	v12 = fla((cx.fp as u64).wrapping_add(12544), 24);
	v13 = fla((cx.fp as u64).wrapping_add(13312), 24);
	ia06bf9be81d9b53b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a4);
	v15 = fla((cx.fp as u64).wrapping_add(19456), 24);
	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(19456), &v1, 24);
	cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13312), &v1, 24);
	v18 = fla((cx.fp as u64).wrapping_add(14080), 48);
	zrob((cx.fp as u64).wrapping_add(14080), &v1, 48);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(12544)) as *const u8, iota(0), 24);
	v21 = i26a846a648473af4(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a0, a1, v20);
	{ let i = words2(iota(0)); stj_u64(v1, v21, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(14088), 48);
	v24 = fla((cx.fp as u64).wrapping_add(12548), 24);
	v25 = ld_u32(((cx.fp as u64).wrapping_add(12548)) as *const u8, iota(0), 24);
	v26 = ibdf0b1e5aafe7e63(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v25);
	v27 = ld_u32(((cx.fp as u64).wrapping_add(12544)) as *const u8, iota(0), 24);
	v28 = ibdf0b1e5aafe7e63(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v27);
	{ let i = words2(iota(0)); stj_u64(v1, sub64(v26, v28), |j| (((cx.fp as u64).wrapping_add(14088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(14096), 48);
	v33 = fla((cx.fp as u64).wrapping_add(12556), 24);
	v34 = ld_u32(((cx.fp as u64).wrapping_add(12556)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v34, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(14104), 48);
	v38 = fla((cx.fp as u64).wrapping_add(12560), 24);
	v39 = ld_u32(((cx.fp as u64).wrapping_add(12560)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v39, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14104)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v42 = fla((cx.fp as u64).wrapping_add(14112), 48);
	v43 = fla((cx.fp as u64).wrapping_add(12552), 24);
	v44 = ld_u32(((cx.fp as u64).wrapping_add(12552)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v44, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14112)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(14120), 48);
	v48 = fla((cx.fp as u64).wrapping_add(12564), 24);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u64(v1, cat_w(v49, R([vdupq_n_u32(0); 2])), |j| (((cx.fp as u64).wrapping_add(14120)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v53 = 0u32;
	'l1: loop {
		v55 = (((a3.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		v56 = (v55 as u32);
		v58 = ((v53 as u64)).wrapping_mul(8u64);
		v60 = ld_u64(((cx.fp as u64).wrapping_add(14080).wrapping_add((v58 as u64))) as *const u8, iota(0), 48);
		v61 = v56.wrapping_add(40u32);
		v63 = i0470c2290403bc50(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a3, v61, a4, v53, v60);
		v64 = any(&v1);
		if v64 {
			v66 = v53.wrapping_add(1u32);
			if v64 {
				if ((v66 < 6u32)) {
					v53 = v66;
					continue 'l1;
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

/// `clif_tape_first_child`, called.
pub(super) unsafe fn ide0c2ffbb6e537fe(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = id3ed844a143e9fe2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ife9a8c937e76ad40(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `k0_pass_header_inner`, called.
pub(super) unsafe fn ide59e2380b06f6ff(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v40: R<2>;
	let mut v91: u32;
	let mut v93: u32;
	let mut v94: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v101: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: R<2>;
	let mut v128: u32;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v151: R<2>;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v152: R<2>;
	let mut v154: u64;
	let mut v155: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v296: u64;
	let mut v300: u32;
	let mut v305: u64;
	let mut v306: u32;
	let mut v307: u64;
	let mut v310: u32;
	let mut v311: u64;
	let mut v314: u32;
	let mut v315: u64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v326: u32;
	let mut v327: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v338: u32;
	let mut v339: u64;
	let mut v342: u32;
	let mut v343: u64;
	let mut v346: u32;
	let mut v347: u64;
	let mut v350: u32;
	let mut v351: u64;
	let mut v354: u32;
	let mut v355: u64;
	let mut v358: u32;
	let mut v359: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v378: u32;
	let mut v379: u64;
	let mut v382: u32;
	let mut v383: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v390: u32;
	let mut v391: u64;
	let mut v394: u32;
	let mut v395: u64;
	let mut v398: u32;
	let mut v399: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v414: u32;
	let mut v415: u64;
	let mut v418: u32;
	let mut v419: u64;
	let mut v422: u32;
	let mut v423: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v430: u32;
	let mut v431: u64;
	let mut v434: u32;
	let mut v435: u64;
	let mut v436: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v440: u64;
	let mut v444: u32;
	let mut v449: u64;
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
	let mut v578: u32;
	let mut v579: u64;
	let mut v580: u64;
	let mut v581: u32;
	let mut v582: u64;
	let mut v584: u64;
	let mut v588: u32;
	let mut v593: u64;
	let mut v594: u32;
	let mut v595: u64;
	let mut v598: u32;
	let mut v599: u64;
	let mut v602: u32;
	let mut v603: u64;
	let mut v606: u32;
	let mut v607: u64;
	let mut v610: u32;
	let mut v611: u64;
	let mut v614: u32;
	let mut v615: u64;
	let mut v618: u32;
	let mut v619: u64;
	let mut v622: u32;
	let mut v623: u64;
	let mut v626: u32;
	let mut v627: u64;
	let mut v630: u32;
	let mut v631: u64;
	let mut v634: u32;
	let mut v635: u64;
	let mut v638: u32;
	let mut v639: u64;
	let mut v642: u32;
	let mut v643: u64;
	let mut v646: u32;
	let mut v647: u64;
	let mut v650: u32;
	let mut v651: u64;
	let mut v654: u32;
	let mut v655: u64;
	let mut v658: u32;
	let mut v659: u64;
	let mut v662: u32;
	let mut v663: u64;
	let mut v666: u32;
	let mut v667: u64;
	let mut v670: u32;
	let mut v671: u64;
	let mut v674: u32;
	let mut v675: u64;
	let mut v678: u32;
	let mut v679: u64;
	let mut v682: u32;
	let mut v683: u64;
	let mut v686: u32;
	let mut v687: u64;
	let mut v690: u32;
	let mut v691: u64;
	let mut v694: u32;
	let mut v695: u64;
	let mut v698: u32;
	let mut v699: u64;
	let mut v702: u32;
	let mut v703: u64;
	let mut v706: u32;
	let mut v707: u64;
	let mut v710: u32;
	let mut v711: u64;
	let mut v714: u32;
	let mut v715: u64;
	let mut v718: u32;
	let mut v719: u64;
	let mut v722: u32;
	let mut v723: u64;
	let mut v724: u64;
	let mut v725: u32;
	let mut v726: u64;
	let mut v728: u64;
	let mut v732: u32;
	let mut v737: u64;
	let mut v738: u32;
	let mut v739: u64;
	let mut v742: u32;
	let mut v743: u64;
	let mut v746: u32;
	let mut v747: u64;
	let mut v750: u32;
	let mut v751: u64;
	let mut v754: u32;
	let mut v755: u64;
	let mut v758: u32;
	let mut v759: u64;
	let mut v762: u32;
	let mut v763: u64;
	let mut v766: u32;
	let mut v767: u64;
	let mut v770: u32;
	let mut v771: u64;
	let mut v774: u32;
	let mut v775: u64;
	let mut v778: u32;
	let mut v779: u64;
	let mut v782: u32;
	let mut v783: u64;
	let mut v786: u32;
	let mut v787: u64;
	let mut v790: u32;
	let mut v791: u64;
	let mut v794: u32;
	let mut v795: u64;
	let mut v798: u32;
	let mut v799: u64;
	let mut v802: u32;
	let mut v803: u64;
	let mut v806: u32;
	let mut v807: u64;
	let mut v810: u32;
	let mut v811: u64;
	let mut v814: u32;
	let mut v815: u64;
	let mut v818: u32;
	let mut v819: u64;
	let mut v822: u32;
	let mut v823: u64;
	let mut v826: u32;
	let mut v827: u64;
	let mut v830: u32;
	let mut v831: u64;
	let mut v834: u32;
	let mut v835: u64;
	let mut v838: u32;
	let mut v839: u64;
	let mut v842: u32;
	let mut v843: u64;
	let mut v846: u32;
	let mut v847: u64;
	let mut v850: u32;
	let mut v851: u64;
	let mut v854: u32;
	let mut v855: u64;
	let mut v858: u32;
	let mut v859: u64;
	let mut v862: u32;
	let mut v863: u64;
	let mut v866: u32;
	let mut v867: u64;
	let mut v868: u64;
	let mut v869: u32;
	let mut v870: u64;
	let mut v872: u64;
	let mut v876: u32;
	let mut v881: u64;
	let mut v882: u32;
	let mut v883: u64;
	let mut v886: u32;
	let mut v887: u64;
	let mut v890: u32;
	let mut v891: u64;
	let mut v894: u32;
	let mut v895: u64;
	let mut v898: u32;
	let mut v899: u64;
	let mut v902: u32;
	let mut v903: u64;
	let mut v906: u32;
	let mut v907: u64;
	let mut v910: u32;
	let mut v911: u64;
	let mut v914: u32;
	let mut v915: u64;
	let mut v918: u32;
	let mut v919: u64;
	let mut v922: u32;
	let mut v923: u64;
	let mut v926: u32;
	let mut v927: u64;
	let mut v930: u32;
	let mut v931: u64;
	let mut v934: u32;
	let mut v935: u64;
	let mut v938: u32;
	let mut v939: u64;
	let mut v942: u32;
	let mut v943: u64;
	let mut v946: u32;
	let mut v947: u64;
	let mut v950: u32;
	let mut v951: u64;
	let mut v954: u32;
	let mut v955: u64;
	let mut v958: u32;
	let mut v959: u64;
	let mut v962: u32;
	let mut v963: u64;
	let mut v966: u32;
	let mut v967: u64;
	let mut v970: u32;
	let mut v971: u64;
	let mut v974: u32;
	let mut v975: u64;
	let mut v978: u32;
	let mut v979: u64;
	let mut v982: u32;
	let mut v983: u64;
	let mut v986: u32;
	let mut v987: u64;
	let mut v990: u32;
	let mut v991: u64;
	let mut v994: u32;
	let mut v995: u64;
	let mut v998: u32;
	let mut v999: u64;
	let mut v1002: u32;
	let mut v1003: u64;
	let mut v1006: u32;
	let mut v1007: u64;
	let mut v1010: u32;
	let mut v1011: u64;
	let mut v1012: u64;
	let mut v1013: u32;
	let mut v1014: u64;
	let mut v1016: u64;
	let mut v1020: u32;
	let mut v1025: u64;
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
	let mut v1150: u32;
	let mut v1151: u64;
	let mut v1154: u32;
	let mut v1155: u64;
	let mut v1156: u64;
	let mut v1157: u32;
	let mut v1158: u64;
	let mut v1160: u64;
	let mut v1164: u32;
	let mut v1169: u64;
	let mut v1170: u32;
	let mut v1171: u64;
	let mut v1174: u32;
	let mut v1175: u64;
	let mut v1178: u32;
	let mut v1179: u64;
	let mut v1182: u32;
	let mut v1183: u64;
	let mut v1186: u32;
	let mut v1187: u64;
	let mut v1190: u32;
	let mut v1191: u64;
	let mut v1194: u32;
	let mut v1195: u64;
	let mut v1198: u32;
	let mut v1199: u64;
	let mut v1202: u32;
	let mut v1203: u64;
	let mut v1206: u32;
	let mut v1207: u64;
	let mut v1210: u32;
	let mut v1211: u64;
	let mut v1214: u32;
	let mut v1215: u64;
	let mut v1218: u32;
	let mut v1219: u64;
	let mut v1222: u32;
	let mut v1223: u64;
	let mut v1226: u32;
	let mut v1227: u64;
	let mut v1230: u32;
	let mut v1231: u64;
	let mut v1234: u32;
	let mut v1235: u64;
	let mut v1238: u32;
	let mut v1239: u64;
	let mut v1242: u32;
	let mut v1243: u64;
	let mut v1246: u32;
	let mut v1247: u64;
	let mut v1250: u32;
	let mut v1251: u64;
	let mut v1254: u32;
	let mut v1255: u64;
	let mut v1258: u32;
	let mut v1259: u64;
	let mut v1262: u32;
	let mut v1263: u64;
	let mut v1266: u32;
	let mut v1267: u64;
	let mut v1270: u32;
	let mut v1271: u64;
	let mut v1274: u32;
	let mut v1275: u64;
	let mut v1278: u32;
	let mut v1279: u64;
	let mut v1282: u32;
	let mut v1283: u64;
	let mut v1286: u32;
	let mut v1287: u64;
	let mut v1290: u32;
	let mut v1291: u64;
	let mut v1294: u32;
	let mut v1295: u64;
	let mut v1298: u32;
	let mut v1299: u64;
	let mut v1300: u64;
	let mut v1301: u32;
	let mut v1302: u64;
	let mut v1304: u64;
	v40 = k;
	v91 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3 as u64)) as *const u32).read_unaligned();
	v95 = (cx.fp as u64).wrapping_add(7936);
	v96 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v98 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v98 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	core::ptr::copy((v96 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	v101 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, a27);
	if ((v101 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v105 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, v101);
			v109 = a1.wrapping_add((((v101.wrapping_mul(v91) as u64)).wrapping_mul(4u64)));
			v112 = a2.wrapping_add(((v101.wrapping_mul(v93) as u64)));
			v118 = ((v101.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v119 = a4.wrapping_add(v118);
			v120 = a5.wrapping_add(v118);
			v123 = add_r(splat(a27.wrapping_sub(v105).wrapping_mul(8u32) as u32), a28);
			v128 = (((v119.wrapping_add((((0u32.wrapping_add(v94) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v129 = cge_r(v123, splat(v128 as u32));
			v130 = v129;
			v131 = bic_r(v40, v130);
			v132 = any(&v131);
			if v132 {
				'b8: {
					v135 = (((v120.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v136 = (v135 != 0u32);
					if v136 {
						v151 = splat(if v136 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v147 = (((v120.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v149 = bsl_r(v131, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
						v151 = v149;
						break 'b8;
					}
				}
				v152 = bsl_r(v131, v151, v129);
				v139 = v152;
				break 'b7;
			} else {
				v139 = v129;
				break 'b7;
			}
		}
		v140 = v139;
		v141 = and_r(v40, v140);
		v142 = bic_r(v40, v141);
		v143 = any(&v142);
		if v143 {
			'b13: {
				v154 = v112.wrapping_add(16u64);
				v155 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v155.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v161 = v109.wrapping_add(16u64);
					v162 = (((v161 as u64)) as *const u32).read_unaligned();
					v163 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v162);
					(((v163.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v166 = (((v161 as u64)) as *const u32).read_unaligned();
					v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v166);
					(((v167.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v170 = (((v161 as u64)) as *const u32).read_unaligned();
					v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v170);
					(((v171.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v174 = (((v161 as u64)) as *const u32).read_unaligned();
					v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v174);
					(((v175.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v178 = (((v161 as u64)) as *const u32).read_unaligned();
					v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v178);
					(((v179.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v182 = (((v161 as u64)) as *const u32).read_unaligned();
					v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v182);
					(((v183.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v186 = (((v161 as u64)) as *const u32).read_unaligned();
					v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v186);
					(((v187.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v190 = (((v161 as u64)) as *const u32).read_unaligned();
					v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v190);
					(((v191.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v194 = (((v161 as u64)) as *const u32).read_unaligned();
					v195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v194);
					(((v195.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v198 = (((v161 as u64)) as *const u32).read_unaligned();
					v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v198);
					(((v199.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v202 = (((v161 as u64)) as *const u32).read_unaligned();
					v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v202);
					(((v203.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v206 = (((v161 as u64)) as *const u32).read_unaligned();
					v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v206);
					(((v207.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v210 = (((v161 as u64)) as *const u32).read_unaligned();
					v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v210);
					(((v211.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v214 = (((v161 as u64)) as *const u32).read_unaligned();
					v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v214);
					(((v215.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v218 = (((v161 as u64)) as *const u32).read_unaligned();
					v219 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v218);
					(((v219.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v222 = (((v161 as u64)) as *const u32).read_unaligned();
					v223 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v222);
					(((v223.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v226 = (((v161 as u64)) as *const u32).read_unaligned();
					v227 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v226);
					(((v227.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v230 = (((v161 as u64)) as *const u32).read_unaligned();
					v231 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v230);
					(((v231.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v234 = (((v161 as u64)) as *const u32).read_unaligned();
					v235 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v234);
					(((v235.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v238 = (((v161 as u64)) as *const u32).read_unaligned();
					v239 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v238);
					(((v239.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v242 = (((v161 as u64)) as *const u32).read_unaligned();
					v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v242);
					(((v243.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v246 = (((v161 as u64)) as *const u32).read_unaligned();
					v247 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v246);
					(((v247.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v250 = (((v161 as u64)) as *const u32).read_unaligned();
					v251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v250);
					(((v251.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v254 = (((v161 as u64)) as *const u32).read_unaligned();
					v255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v254);
					(((v255.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v258 = (((v161 as u64)) as *const u32).read_unaligned();
					v259 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v258);
					(((v259.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v262 = (((v161 as u64)) as *const u32).read_unaligned();
					v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v262);
					(((v263.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v266 = (((v161 as u64)) as *const u32).read_unaligned();
					v267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v266);
					(((v267.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v270 = (((v161 as u64)) as *const u32).read_unaligned();
					v271 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v270);
					(((v271.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v274 = (((v161 as u64)) as *const u32).read_unaligned();
					v275 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v274);
					(((v275.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v278 = (((v161 as u64)) as *const u32).read_unaligned();
					v279 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v278);
					(((v279.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v282 = (((v161 as u64)) as *const u32).read_unaligned();
					v283 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v282);
					(((v283.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v286 = (((v161 as u64)) as *const u32).read_unaligned();
					v287 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v286);
					(((v287.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v290 = (((v161 as u64)) as *const u32).read_unaligned();
					v291 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v290);
					v292 = (((v95 as u64)) as *const u64).read_unaligned();
					v293 = (((v161 as u64)) as *const u32).read_unaligned();
					v294 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v292, v293);
					v296 = (((v294.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ia6dc703220419e19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v291, v296);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v300 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v300.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v305 = v109.wrapping_add(20u64);
					v306 = (((v305 as u64)) as *const u32).read_unaligned();
					v307 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v306);
					(((v307.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v310 = (((v305 as u64)) as *const u32).read_unaligned();
					v311 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v310);
					(((v311.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v314 = (((v305 as u64)) as *const u32).read_unaligned();
					v315 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v314);
					(((v315.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v318 = (((v305 as u64)) as *const u32).read_unaligned();
					v319 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v318);
					(((v319.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v322 = (((v305 as u64)) as *const u32).read_unaligned();
					v323 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v322);
					(((v323.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v326 = (((v305 as u64)) as *const u32).read_unaligned();
					v327 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v326);
					(((v327.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v330 = (((v305 as u64)) as *const u32).read_unaligned();
					v331 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v330);
					(((v331.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v334 = (((v305 as u64)) as *const u32).read_unaligned();
					v335 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v334);
					(((v335.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v338 = (((v305 as u64)) as *const u32).read_unaligned();
					v339 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v338);
					(((v339.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v342 = (((v305 as u64)) as *const u32).read_unaligned();
					v343 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v342);
					(((v343.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v346 = (((v305 as u64)) as *const u32).read_unaligned();
					v347 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v346);
					(((v347.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v350 = (((v305 as u64)) as *const u32).read_unaligned();
					v351 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v350);
					(((v351.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v354 = (((v305 as u64)) as *const u32).read_unaligned();
					v355 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v354);
					(((v355.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v358 = (((v305 as u64)) as *const u32).read_unaligned();
					v359 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v358);
					(((v359.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v362 = (((v305 as u64)) as *const u32).read_unaligned();
					v363 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v362);
					(((v363.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v366 = (((v305 as u64)) as *const u32).read_unaligned();
					v367 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v366);
					(((v367.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v370 = (((v305 as u64)) as *const u32).read_unaligned();
					v371 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v370);
					(((v371.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v374 = (((v305 as u64)) as *const u32).read_unaligned();
					v375 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v374);
					(((v375.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v378 = (((v305 as u64)) as *const u32).read_unaligned();
					v379 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v378);
					(((v379.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v382 = (((v305 as u64)) as *const u32).read_unaligned();
					v383 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v382);
					(((v383.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v386 = (((v305 as u64)) as *const u32).read_unaligned();
					v387 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v386);
					(((v387.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v390 = (((v305 as u64)) as *const u32).read_unaligned();
					v391 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v390);
					(((v391.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v394 = (((v305 as u64)) as *const u32).read_unaligned();
					v395 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v394);
					(((v395.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v398 = (((v305 as u64)) as *const u32).read_unaligned();
					v399 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v398);
					(((v399.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v402 = (((v305 as u64)) as *const u32).read_unaligned();
					v403 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v402);
					(((v403.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v406 = (((v305 as u64)) as *const u32).read_unaligned();
					v407 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v406);
					(((v407.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v410 = (((v305 as u64)) as *const u32).read_unaligned();
					v411 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v410);
					(((v411.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v414 = (((v305 as u64)) as *const u32).read_unaligned();
					v415 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v414);
					(((v415.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v418 = (((v305 as u64)) as *const u32).read_unaligned();
					v419 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v418);
					(((v419.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v422 = (((v305 as u64)) as *const u32).read_unaligned();
					v423 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v422);
					(((v423.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v426 = (((v305 as u64)) as *const u32).read_unaligned();
					v427 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v426);
					(((v427.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v430 = (((v305 as u64)) as *const u32).read_unaligned();
					v431 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v430);
					(((v431.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v434 = (((v305 as u64)) as *const u32).read_unaligned();
					v435 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v434);
					v436 = (((v95 as u64)) as *const u64).read_unaligned();
					v437 = (((v305 as u64)) as *const u32).read_unaligned();
					v438 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v436, v437);
					v440 = (((v438.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ia6dc703220419e19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v435, v440);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v444 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v444.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					v449 = v109.wrapping_add(24u64);
					v450 = (((v449 as u64)) as *const u32).read_unaligned();
					v451 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v450);
					(((v451.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v454 = (((v449 as u64)) as *const u32).read_unaligned();
					v455 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v454);
					(((v455.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v458 = (((v449 as u64)) as *const u32).read_unaligned();
					v459 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v458);
					(((v459.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v462 = (((v449 as u64)) as *const u32).read_unaligned();
					v463 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v462);
					(((v463.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v466 = (((v449 as u64)) as *const u32).read_unaligned();
					v467 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v466);
					(((v467.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v470 = (((v449 as u64)) as *const u32).read_unaligned();
					v471 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v470);
					(((v471.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v474 = (((v449 as u64)) as *const u32).read_unaligned();
					v475 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v474);
					(((v475.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v478 = (((v449 as u64)) as *const u32).read_unaligned();
					v479 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v478);
					(((v479.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v482 = (((v449 as u64)) as *const u32).read_unaligned();
					v483 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v482);
					(((v483.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v486 = (((v449 as u64)) as *const u32).read_unaligned();
					v487 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v486);
					(((v487.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v490 = (((v449 as u64)) as *const u32).read_unaligned();
					v491 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v490);
					(((v491.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v494 = (((v449 as u64)) as *const u32).read_unaligned();
					v495 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v494);
					(((v495.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v498 = (((v449 as u64)) as *const u32).read_unaligned();
					v499 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v498);
					(((v499.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v502 = (((v449 as u64)) as *const u32).read_unaligned();
					v503 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v502);
					(((v503.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v506 = (((v449 as u64)) as *const u32).read_unaligned();
					v507 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v506);
					(((v507.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v510 = (((v449 as u64)) as *const u32).read_unaligned();
					v511 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v510);
					(((v511.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v514 = (((v449 as u64)) as *const u32).read_unaligned();
					v515 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v514);
					(((v515.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v518 = (((v449 as u64)) as *const u32).read_unaligned();
					v519 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v518);
					(((v519.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v522 = (((v449 as u64)) as *const u32).read_unaligned();
					v523 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v522);
					(((v523.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v526 = (((v449 as u64)) as *const u32).read_unaligned();
					v527 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v526);
					(((v527.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v530 = (((v449 as u64)) as *const u32).read_unaligned();
					v531 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v530);
					(((v531.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v534 = (((v449 as u64)) as *const u32).read_unaligned();
					v535 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v534);
					(((v535.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v538 = (((v449 as u64)) as *const u32).read_unaligned();
					v539 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v538);
					(((v539.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v542 = (((v449 as u64)) as *const u32).read_unaligned();
					v543 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v542);
					(((v543.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v546 = (((v449 as u64)) as *const u32).read_unaligned();
					v547 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v546);
					(((v547.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v550 = (((v449 as u64)) as *const u32).read_unaligned();
					v551 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v550);
					(((v551.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v554 = (((v449 as u64)) as *const u32).read_unaligned();
					v555 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v554);
					(((v555.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v558 = (((v449 as u64)) as *const u32).read_unaligned();
					v559 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v558);
					(((v559.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v562 = (((v449 as u64)) as *const u32).read_unaligned();
					v563 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v562);
					(((v563.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v566 = (((v449 as u64)) as *const u32).read_unaligned();
					v567 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v566);
					(((v567.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v570 = (((v449 as u64)) as *const u32).read_unaligned();
					v571 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v570);
					(((v571.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v574 = (((v449 as u64)) as *const u32).read_unaligned();
					v575 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v574);
					(((v575.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v578 = (((v449 as u64)) as *const u32).read_unaligned();
					v579 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v578);
					v580 = (((v95 as u64)) as *const u64).read_unaligned();
					v581 = (((v449 as u64)) as *const u32).read_unaligned();
					v582 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v580, v581);
					v584 = (((v582.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ia6dc703220419e19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v579, v584);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v588 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v588.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					v593 = v109.wrapping_add(28u64);
					v594 = (((v593 as u64)) as *const u32).read_unaligned();
					v595 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v594);
					(((v595.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v598 = (((v593 as u64)) as *const u32).read_unaligned();
					v599 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v598);
					(((v599.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v602 = (((v593 as u64)) as *const u32).read_unaligned();
					v603 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v602);
					(((v603.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v606 = (((v593 as u64)) as *const u32).read_unaligned();
					v607 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v606);
					(((v607.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v610 = (((v593 as u64)) as *const u32).read_unaligned();
					v611 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v610);
					(((v611.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v614 = (((v593 as u64)) as *const u32).read_unaligned();
					v615 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v614);
					(((v615.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v618 = (((v593 as u64)) as *const u32).read_unaligned();
					v619 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v618);
					(((v619.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v622 = (((v593 as u64)) as *const u32).read_unaligned();
					v623 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v622);
					(((v623.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v626 = (((v593 as u64)) as *const u32).read_unaligned();
					v627 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v626);
					(((v627.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v630 = (((v593 as u64)) as *const u32).read_unaligned();
					v631 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v630);
					(((v631.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v634 = (((v593 as u64)) as *const u32).read_unaligned();
					v635 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v634);
					(((v635.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v638 = (((v593 as u64)) as *const u32).read_unaligned();
					v639 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v638);
					(((v639.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v642 = (((v593 as u64)) as *const u32).read_unaligned();
					v643 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v642);
					(((v643.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v646 = (((v593 as u64)) as *const u32).read_unaligned();
					v647 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v646);
					(((v647.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v650 = (((v593 as u64)) as *const u32).read_unaligned();
					v651 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v650);
					(((v651.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v654 = (((v593 as u64)) as *const u32).read_unaligned();
					v655 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v654);
					(((v655.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v658 = (((v593 as u64)) as *const u32).read_unaligned();
					v659 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v658);
					(((v659.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v662 = (((v593 as u64)) as *const u32).read_unaligned();
					v663 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v662);
					(((v663.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v666 = (((v593 as u64)) as *const u32).read_unaligned();
					v667 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v666);
					(((v667.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v670 = (((v593 as u64)) as *const u32).read_unaligned();
					v671 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v670);
					(((v671.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v674 = (((v593 as u64)) as *const u32).read_unaligned();
					v675 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v674);
					(((v675.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v678 = (((v593 as u64)) as *const u32).read_unaligned();
					v679 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v678);
					(((v679.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v682 = (((v593 as u64)) as *const u32).read_unaligned();
					v683 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v682);
					(((v683.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v686 = (((v593 as u64)) as *const u32).read_unaligned();
					v687 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v686);
					(((v687.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v690 = (((v593 as u64)) as *const u32).read_unaligned();
					v691 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v690);
					(((v691.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v694 = (((v593 as u64)) as *const u32).read_unaligned();
					v695 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v694);
					(((v695.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v698 = (((v593 as u64)) as *const u32).read_unaligned();
					v699 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v698);
					(((v699.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v702 = (((v593 as u64)) as *const u32).read_unaligned();
					v703 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v702);
					(((v703.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v706 = (((v593 as u64)) as *const u32).read_unaligned();
					v707 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v706);
					(((v707.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v710 = (((v593 as u64)) as *const u32).read_unaligned();
					v711 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v710);
					(((v711.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v714 = (((v593 as u64)) as *const u32).read_unaligned();
					v715 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v714);
					(((v715.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v718 = (((v593 as u64)) as *const u32).read_unaligned();
					v719 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v718);
					(((v719.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v722 = (((v593 as u64)) as *const u32).read_unaligned();
					v723 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v722);
					v724 = (((v95 as u64)) as *const u64).read_unaligned();
					v725 = (((v593 as u64)) as *const u32).read_unaligned();
					v726 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v724, v725);
					v728 = (((v726.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ia6dc703220419e19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v723, v728);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v732 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v732.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					v737 = v109.wrapping_add(32u64);
					v738 = (((v737 as u64)) as *const u32).read_unaligned();
					v739 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v738);
					(((v739.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v742 = (((v737 as u64)) as *const u32).read_unaligned();
					v743 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v742);
					(((v743.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v746 = (((v737 as u64)) as *const u32).read_unaligned();
					v747 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v746);
					(((v747.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v750 = (((v737 as u64)) as *const u32).read_unaligned();
					v751 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v750);
					(((v751.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v754 = (((v737 as u64)) as *const u32).read_unaligned();
					v755 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v754);
					(((v755.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v758 = (((v737 as u64)) as *const u32).read_unaligned();
					v759 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v758);
					(((v759.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v762 = (((v737 as u64)) as *const u32).read_unaligned();
					v763 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v762);
					(((v763.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v766 = (((v737 as u64)) as *const u32).read_unaligned();
					v767 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v766);
					(((v767.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v770 = (((v737 as u64)) as *const u32).read_unaligned();
					v771 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v770);
					(((v771.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v774 = (((v737 as u64)) as *const u32).read_unaligned();
					v775 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v774);
					(((v775.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v778 = (((v737 as u64)) as *const u32).read_unaligned();
					v779 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v778);
					(((v779.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v782 = (((v737 as u64)) as *const u32).read_unaligned();
					v783 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v782);
					(((v783.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v786 = (((v737 as u64)) as *const u32).read_unaligned();
					v787 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v786);
					(((v787.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v790 = (((v737 as u64)) as *const u32).read_unaligned();
					v791 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v790);
					(((v791.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v794 = (((v737 as u64)) as *const u32).read_unaligned();
					v795 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v794);
					(((v795.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v798 = (((v737 as u64)) as *const u32).read_unaligned();
					v799 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v798);
					(((v799.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v802 = (((v737 as u64)) as *const u32).read_unaligned();
					v803 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v802);
					(((v803.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v806 = (((v737 as u64)) as *const u32).read_unaligned();
					v807 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v806);
					(((v807.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v810 = (((v737 as u64)) as *const u32).read_unaligned();
					v811 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v810);
					(((v811.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v814 = (((v737 as u64)) as *const u32).read_unaligned();
					v815 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v814);
					(((v815.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v818 = (((v737 as u64)) as *const u32).read_unaligned();
					v819 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v818);
					(((v819.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v822 = (((v737 as u64)) as *const u32).read_unaligned();
					v823 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v822);
					(((v823.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v826 = (((v737 as u64)) as *const u32).read_unaligned();
					v827 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v826);
					(((v827.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v830 = (((v737 as u64)) as *const u32).read_unaligned();
					v831 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v830);
					(((v831.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v834 = (((v737 as u64)) as *const u32).read_unaligned();
					v835 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v834);
					(((v835.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v838 = (((v737 as u64)) as *const u32).read_unaligned();
					v839 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v838);
					(((v839.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v842 = (((v737 as u64)) as *const u32).read_unaligned();
					v843 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v842);
					(((v843.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v846 = (((v737 as u64)) as *const u32).read_unaligned();
					v847 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v846);
					(((v847.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v850 = (((v737 as u64)) as *const u32).read_unaligned();
					v851 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v850);
					(((v851.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v854 = (((v737 as u64)) as *const u32).read_unaligned();
					v855 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v854);
					(((v855.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v858 = (((v737 as u64)) as *const u32).read_unaligned();
					v859 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v858);
					(((v859.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v862 = (((v737 as u64)) as *const u32).read_unaligned();
					v863 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v862);
					(((v863.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v866 = (((v737 as u64)) as *const u32).read_unaligned();
					v867 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v866);
					v868 = (((v95 as u64)) as *const u64).read_unaligned();
					v869 = (((v737 as u64)) as *const u32).read_unaligned();
					v870 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v868, v869);
					v872 = (((v870.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ia6dc703220419e19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v867, v872);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v876 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v876.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					v881 = v109.wrapping_add(36u64);
					v882 = (((v881 as u64)) as *const u32).read_unaligned();
					v883 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v882);
					(((v883.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v886 = (((v881 as u64)) as *const u32).read_unaligned();
					v887 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v886);
					(((v887.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v890 = (((v881 as u64)) as *const u32).read_unaligned();
					v891 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v890);
					(((v891.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v894 = (((v881 as u64)) as *const u32).read_unaligned();
					v895 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v894);
					(((v895.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v898 = (((v881 as u64)) as *const u32).read_unaligned();
					v899 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v898);
					(((v899.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v902 = (((v881 as u64)) as *const u32).read_unaligned();
					v903 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v902);
					(((v903.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v906 = (((v881 as u64)) as *const u32).read_unaligned();
					v907 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v906);
					(((v907.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v910 = (((v881 as u64)) as *const u32).read_unaligned();
					v911 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v910);
					(((v911.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v914 = (((v881 as u64)) as *const u32).read_unaligned();
					v915 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v914);
					(((v915.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
					v918 = (((v881 as u64)) as *const u32).read_unaligned();
					v919 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v918);
					(((v919.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v922 = (((v881 as u64)) as *const u32).read_unaligned();
					v923 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v922);
					(((v923.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v926 = (((v881 as u64)) as *const u32).read_unaligned();
					v927 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v926);
					(((v927.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v930 = (((v881 as u64)) as *const u32).read_unaligned();
					v931 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v930);
					(((v931.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v934 = (((v881 as u64)) as *const u32).read_unaligned();
					v935 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v934);
					(((v935.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v938 = (((v881 as u64)) as *const u32).read_unaligned();
					v939 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v938);
					(((v939.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v942 = (((v881 as u64)) as *const u32).read_unaligned();
					v943 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v942);
					(((v943.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v946 = (((v881 as u64)) as *const u32).read_unaligned();
					v947 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v946);
					(((v947.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v950 = (((v881 as u64)) as *const u32).read_unaligned();
					v951 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v950);
					(((v951.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v954 = (((v881 as u64)) as *const u32).read_unaligned();
					v955 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v954);
					(((v955.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v958 = (((v881 as u64)) as *const u32).read_unaligned();
					v959 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v958);
					(((v959.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v962 = (((v881 as u64)) as *const u32).read_unaligned();
					v963 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v962);
					(((v963.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v966 = (((v881 as u64)) as *const u32).read_unaligned();
					v967 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v966);
					(((v967.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v970 = (((v881 as u64)) as *const u32).read_unaligned();
					v971 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v970);
					(((v971.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v974 = (((v881 as u64)) as *const u32).read_unaligned();
					v975 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v974);
					(((v975.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v978 = (((v881 as u64)) as *const u32).read_unaligned();
					v979 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v978);
					(((v979.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v982 = (((v881 as u64)) as *const u32).read_unaligned();
					v983 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v982);
					(((v983.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v986 = (((v881 as u64)) as *const u32).read_unaligned();
					v987 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v986);
					(((v987.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v990 = (((v881 as u64)) as *const u32).read_unaligned();
					v991 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v990);
					(((v991.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v994 = (((v881 as u64)) as *const u32).read_unaligned();
					v995 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v994);
					(((v995.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v998 = (((v881 as u64)) as *const u32).read_unaligned();
					v999 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v998);
					(((v999.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1002 = (((v881 as u64)) as *const u32).read_unaligned();
					v1003 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1002);
					(((v1003.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1006 = (((v881 as u64)) as *const u32).read_unaligned();
					v1007 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1006);
					(((v1007.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1010 = (((v881 as u64)) as *const u32).read_unaligned();
					v1011 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1010);
					v1012 = (((v95 as u64)) as *const u64).read_unaligned();
					v1013 = (((v881 as u64)) as *const u32).read_unaligned();
					v1014 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1012, v1013);
					v1016 = (((v1014.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ia6dc703220419e19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1011, v1016);
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v1020 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v1020.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					v1025 = v109.wrapping_add(40u64);
					v1026 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1027 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1026);
					(((v1027.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1030 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1031 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1030);
					(((v1031.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1034 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1035 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1034);
					(((v1035.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1038 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1039 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1038);
					(((v1039.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1042 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1043 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1042);
					(((v1043.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1046 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1047 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1046);
					(((v1047.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1050 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1051 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1050);
					(((v1051.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1054 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1055 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1054);
					(((v1055.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1058 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1059 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1058);
					(((v1059.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1062 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1063 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1062);
					(((v1063.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1066 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1067 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1066);
					(((v1067.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1070 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1071 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1070);
					(((v1071.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1074 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1075 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1074);
					(((v1075.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1078 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1079 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1078);
					(((v1079.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1082 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1083 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1082);
					(((v1083.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1086 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1087 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1086);
					(((v1087.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1090 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1091 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1090);
					(((v1091.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1094 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1095 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1094);
					(((v1095.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1098 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1099 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1098);
					(((v1099.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1102 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1103 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1102);
					(((v1103.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1106 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1107 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1106);
					(((v1107.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1110 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1111 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1110);
					(((v1111.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1114 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1114);
					(((v1115.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1118 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1118);
					(((v1119.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1122 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1122);
					(((v1123.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1126 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1126);
					(((v1127.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1130 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1130);
					(((v1131.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1134 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1134);
					(((v1135.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1138 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1138);
					(((v1139.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1142 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1142);
					(((v1143.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1146 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1146);
					(((v1147.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1150 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1151 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1150);
					(((v1151.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1154 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1155 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1154);
					v1156 = (((v95 as u64)) as *const u64).read_unaligned();
					v1157 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1158 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1156, v1157);
					v1160 = (((v1158.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ia6dc703220419e19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1155, v1160);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v1164 = (((v154 as u64)) as *const u32).read_unaligned();
			if ((((v1164.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				v1169 = v109.wrapping_add(44u64);
				v1170 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1170);
				(((v1171.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
				v1174 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1174);
				(((v1175.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1178 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1178);
				(((v1179.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1182 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1182);
				(((v1183.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1186 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1186);
				(((v1187.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1190 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1190);
				(((v1191.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1194 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1194);
				(((v1195.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1198 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1198);
				(((v1199.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1202 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1202);
				(((v1203.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1206 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1206);
				(((v1207.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1210 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1210);
				(((v1211.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1214 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1214);
				(((v1215.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1218 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1219 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1218);
				(((v1219.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
				v1222 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1223 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1222);
				(((v1223.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1226 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1227 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1226);
				(((v1227.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1230 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1231 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1230);
				(((v1231.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1234 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1235 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1234);
				(((v1235.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1238 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1239 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1238);
				(((v1239.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1242 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1242);
				(((v1243.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1246 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1247 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1246);
				(((v1247.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1250 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1250);
				(((v1251.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1254 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1254);
				(((v1255.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1258 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1259 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1258);
				(((v1259.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1262 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1262);
				(((v1263.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1266 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1266);
				(((v1267.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1270 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1271 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1270);
				(((v1271.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1274 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1275 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1274);
				(((v1275.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1278 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1279 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1278);
				(((v1279.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1282 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1283 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1282);
				(((v1283.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1286 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1287 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1286);
				(((v1287.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1290 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1291 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1290);
				(((v1291.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1294 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1295 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1294);
				(((v1295.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1298 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1299 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1298);
				v1300 = (((v95 as u64)) as *const u64).read_unaligned();
				v1301 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1302 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1300, v1301);
				v1304 = (((v1302.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ia6dc703220419e19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1299, v1304);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `text_ascii`, called.
pub(super) unsafe fn ideab9b094baa7a52(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: u32;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v23: u8;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		v10 = a1.wrapping_add(a3);
		if ((v10 < a2)) {
			v15 = v10;
			break 'b3;
		} else {
			v15 = a2;
			break 'b3;
		}
	}
	'b7: {
		if ((a1 < v15)) {
			(v18, v19, v20) = (a1, v6, v5);
			'l6: loop {
				'b10: {
					v23 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v23 as u32)) >= 128u32)) {
						v34 = orr_r(v20, v0);
						(v37, v38) = (v34, 4294967295u32);
						break 'b10;
					} else {
						(v37, v38) = (v20, v19);
						break 'b10;
					}
				}
				v39 = bic_r(v0, v37);
				v40 = any(&v39);
				if v40 {
					v42 = v18.wrapping_add(1u32);
					if v40 {
						if ((v42 < v15)) {
							(v18, v19, v20) = (v42, v38, v37);
							continue 'l6;
						} else {
							(v27, v28) = (v37, v38);
							break 'b7;
						}
					} else {
						(v27, v28) = (v37, v38);
						break 'b7;
					}
				} else {
					(v27, v28) = (v37, v38);
					break 'b7;
				}
			}
		} else {
			(v27, v28) = (v5, v6);
			break 'b7;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { v15 } else { v28 });
}

/// `square_map_inner`, called.
pub(super) unsafe fn ided795bba45f24c3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v102: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: R<4>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v74 = add_r(splat(v73 as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v10, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v10, v91);
		v93 = bic_r(v10, v92);
		v94 = any(&v93);
		if v94 {
			v106 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v107 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v106);
			v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v110 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v109);
			v112 = (((v107.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v113 = v110.wrapping_add(320u64);
			(((v113 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v112)));
			(((v110.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v112);
			v119 = v107.wrapping_add(336u64);
			v121 = mul64(cat_w(v74, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
			v123 = ld_u64((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v93, v74), 8);
			v124 = v110.wrapping_add(336u64);
			v125 = add64(splat64(v124 as u64), v121);
			{ let i = words2(v74); stj_u64(v93, mul64(mul64(v123, v123), v123), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_xpasses_again_inner`, called.
pub(super) unsafe fn idef0b05c71676d68(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v35: u32;
	let mut v43: bool;
	let mut v45: u32;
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
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v99: R<2>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v156: u32;
	let mut v118: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v132: R<2>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v150: R<2>;
	let mut v153: u32;
	v5 = k;
	v35 = 0u32;
	v43 = false;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v45)) {
					(v65, v66, v67, v68, v69) = (v60, 0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v35 as u32), splat(v35 as u32));
					'l8: loop {
						'b16: {
							'b13: {
								v75 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
								v76 = a4.wrapping_add(v75);
								v77 = a5.wrapping_add(v75);
								v81 = v76.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v82 = (((base_on(&v65, (v81 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v82 == 0u32)) {
									v99 = v67;
									break 'b13;
								} else {
									'b17: {
										v104 = (((base_on(&v65, (v77.wrapping_add(360u64) as u64)) as u64)) as *const u32).read_unaligned();
										v105 = (v104 != 0u32);
										if v105 {
											v113 = splat(if v105 { u32::MAX } else { 0 });
											break 'b17;
										} else {
											v109 = (((base_on(&v65, (v77.wrapping_add(364u64) as u64)) as u64)) as *const u32).read_unaligned();
											v111 = bsl_r(v65, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
											v113 = v111;
											break 'b17;
										}
									}
									v114 = bsl_r(v65, v113, v67);
									v115 = (words2(v114)[first(&v65) & 7] != 0);
									if v115 {
										v99 = v114;
										break 'b13;
									} else {
										v118 = any(&v65);
										if v118 {
											'b30: {
												v123 = a1.wrapping_add((((v66.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
												v126 = a2.wrapping_add(((v66.wrapping_mul(v50) as u64)));
												v127 = ibb3af2f4affbb7d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
												if v127 {
													v130 = bsl_r(v65, splat(1u32 as u32), v68);
													v134 = v130;
													break 'b30;
												} else {
													v132 = bsl_r(v65, splat(0u32 as u32), v68);
													v134 = v132;
													break 'b30;
												}
											}
											'b33: {
												(((v81 as u64)) as *mut u32).write_unaligned((words2(v134)[last(&v65)] as u32));
												if v127 {
													v140 = v76.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
													v141 = (((v140 as u64)) as *const u32).read_unaligned();
													(((v140 as u64)) as *mut u32).write_unaligned(v141.wrapping_add(1u32));
													break 'b33;
												} else {
													break 'b33;
												}
											}
											'b36: {
												if v127 {
													v147 = i67cff9a743c57e78(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
													v148 = bsl_r(v65, splat(v147 as u32), v69);
													v152 = v148;
													break 'b36;
												} else {
													v150 = bsl_r(v65, splat(0u32 as u32), v69);
													v152 = v150;
													break 'b36;
												}
											}
											v153 = (words2(v152)[first(&v65) & 7] as u32);
											i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, v153);
											(v93, v94, v95) = (v114, v134, v152);
											break 'b16;
										} else {
											(v93, v94, v95) = (v114, v68, v69);
											break 'b16;
										}
									}
								}
							}
							i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, 0u32);
							(v93, v94, v95) = (v99, v68, v69);
							break 'b16;
						}
						v96 = bic_r(v65, v59);
						v97 = any(&v96);
						if v97 {
							v156 = v66.wrapping_add(1u32);
							if v97 {
								if ((v156 < v45)) {
									(v65, v66, v67, v68, v69) = (v96, v156, v93, v94, v95);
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
		v85 = bic_r(v60, v59);
		v86 = any(&v85);
		if v86 {
			i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_count_items`'s chunk of every lane.
pub(super) unsafe fn idf2182982561fd8d(cx: Cx) {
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
	idf2d5d10a3d3fc3d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

