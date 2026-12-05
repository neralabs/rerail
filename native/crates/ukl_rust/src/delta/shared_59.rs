//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_place`'s chunk of every lane.
pub(super) unsafe fn iede15e740036abd2(cx: Cx) {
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
	i4d48501e487f969c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_seal_items_inner`, called.
pub(super) unsafe fn iedebbb5fe8a731c8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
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
				v61 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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

/// `k0_pass_header_items`'s chunk of every lane.
pub(super) unsafe fn iee7ee3f2c5b7c222(cx: Cx) {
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
	ia86f022bfdf59e59(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ix_entry`, called.
pub(super) unsafe fn iefa9d542df137fc0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	v2 = k;
	v10 = (((a1.wrapping_add(216u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(112u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((a0.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	return add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32)));
}

/// `gone_one`, called.
pub(super) unsafe fn iefd418104843f439(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v16: R<2>;
	'b3: {
		v0 = k;
		if ((a5 != 0u32)) {
			v14 = iabaf7463e6a650e8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a5.wrapping_sub(1u32), a6, a7);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i0309c6657da3c0b6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a6, a7);
			v18 = v16;
			break 'b3;
		}
	}
	return v18;
}

/// `wv_xwalk`, called.
pub(super) unsafe fn if0319a6fac92213d(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: bool, a3: u64, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u32;
	let mut v27: i32;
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
	let mut v281: u64;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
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
	let mut v289: R<4>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v299: R<4>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v319: R<4>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v328: R<2>;
	let mut v329: R<4>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v338: bool;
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
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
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
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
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
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v363: R<4>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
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
	let mut v180: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v474: bool;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v387: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v501: R<2>;
	let mut v543: bool;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v564: R<2>;
	let mut v566: R<2>;
	let mut v569: R<2>;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v579: R<2>;
	let mut v619: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v626: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v634: R<4>;
	let mut v636: R<4>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v644: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v601: R<2>;
	let mut v658: bool;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v670: R<4>;
	let mut v671: R<4>;
	let mut v673: R<4>;
	let mut v676: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v768: bool;
	let mut v684: bool;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: bool;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: bool;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: bool;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: bool;
	let mut v689: R<2>;
	let mut v690: R<4>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v793: R<2>;
	let mut v709: R<4>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v713: R<2>;
	let mut v716: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: bool;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: bool;
	let mut v798: R<2>;
	let mut v800: R<2>;
	let mut v803: R<2>;
	let mut v721: R<2>;
	let mut v723: R<2>;
	let mut v726: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v808: R<2>;
	let mut v810: R<2>;
	let mut v813: R<2>;
	let mut v731: R<2>;
	let mut v733: R<2>;
	let mut v736: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: bool;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: bool;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v827: R<2>;
	let mut v828: bool;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v835: R<2>;
	let mut v758: R<2>;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v27 = 0i32;
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v39 = add_r(a1, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v2, v39), 1);
		v43 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v42);
		v45 = ceq_r(v43, splat(4294967295u32 as u32));
		v46 = and_r(v2, v45);
		v47 = bic_r(v2, v46);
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
						v77 = i603b16e9eaa98cc7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v58, a0, v43, v66, ((v75 as i32)));
						v78 = a0.wrapping_add(208u64);
						v79 = id930446662487097(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v58, v32, v78, v43);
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
									v104 = i78995ca01afdb822(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, a0, a1, v79, a2, a3, a4, 0u32);
									v107 = v104;
									break 'b14;
								} else {
									v107 = splat(v11 as u32);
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
									v139 = id0f0da11be57cc13(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v134, a0, v122);
									v142 = v139;
									break 'b29;
								} else {
									v142 = splat(v11 as u32);
									break 'b29;
								}
							}
							'b41: {
								v143 = bsl_r(v135, splat(0u32 as u32), v142);
								v144 = id930446662487097(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v129, v32, v78, v43);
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
							v167 = fla((cx.fp as u64).wrapping_add(11520), 352);
							v168 = fla((cx.fp as u64).wrapping_add(22784), 352);
							i06a7e58a0be6d4fb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v129, a0, a1, v43, v77);
							v170 = fla((cx.fp as u64).wrapping_add(68096), 352);
							cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v129, 352);
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v129, 352);
							v173 = ie79f998ce7c151c0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v129, v167);
							(v175, v176, v177, v178, v179) = (v129, v173, v128, splat(0u32 as u32), v127);
							'l47: loop {
								'b64: {
									v180 = any(&v175);
									if v180 {
										v189 = cne_r(v176, splat(4294967295u32 as u32));
										v190 = and_r(v175, v189);
										v191 = any(&v190);
										if v191 {
											'b78: {
												v194 = and_r(v190, v133);
												v195 = any(&v194);
												if v195 {
													'b84: {
														v198 = cge_r(v176, v143);
														v199 = v198;
														v200 = bic_r(v194, v199);
														v201 = any(&v200);
														if v201 {
															v211 = ia2dae68cde77209c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v200, a0, v122, v176);
															v213 = bsl_r(v200, ceq_r(v211, R([vdupq_n_u32(0); 2])), v198);
															v216 = v213;
															break 'b84;
														} else {
															v216 = v198;
															break 'b84;
														}
													}
													v217 = bsl_r(v194, v216, v115);
													v204 = v217;
													break 'b78;
												} else {
													v204 = v115;
													break 'b78;
												}
											}
											'b95: {
												v205 = v204;
												v206 = and_r(v190, v205);
												v207 = bic_r(v190, v206);
												v208 = bic_r(v207, v177);
												v209 = any(&v208);
												if v209 {
													v219 = i5fbed5ed27298b6c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v208, a0, a1, v43, v77, v176);
													v221 = ceq_r(v219, R([vdupq_n_u32(0); 2]));
													v222 = and_r(v208, v221);
													v223 = orr_r(v206, v222);
													v224 = bic_r(v208, v223);
													v225 = bic_r(v224, v177);
													v226 = any(&v225);
													if v226 {
														'b112: {
															v235 = cne_r(v144, splat(4294967295u32 as u32));
															v236 = v235;
															v237 = and_r(v225, v236);
															v238 = any(&v237);
															if v238 {
																v241 = i1fb34a40adb3d579(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v237, a0, v32, v78, v43, v144, v77, v176, v166);
																v243 = bsl_r(v237, ceq_r(v241, R([vdupq_n_u32(0); 2])), v235);
																v246 = v243;
																break 'b112;
															} else {
																v246 = v235;
																break 'b112;
															}
														}
														v247 = v246;
														v248 = and_r(v225, v247);
														v249 = orr_r(v223, v248);
														v250 = bic_r(v225, v249);
														v251 = bic_r(v250, v177);
														v252 = any(&v251);
														if v252 {
															v254 = i9b22bd83ee476282(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v251, splat64(a0 as u64), a1, v176, splat((1i64 as i32) as u32), splat64(a3 as u64), a4, v178);
															v255 = bsl_r(v251, v254, v178);
															if a2 {
																v258 = bsl_r(v251, v254, v179);
																v259 = orr_r(v177, v251);
																(v229, v230, v231) = (v259, v255, v258);
																break 'b95;
															} else {
																(v229, v230, v231) = (v177, v255, v179);
																break 'b95;
															}
														} else {
															(v229, v230, v231) = (v177, v178, v179);
															break 'b95;
														}
													} else {
														(v229, v230, v231) = (v177, v178, v179);
														break 'b95;
													}
												} else {
													(v229, v230, v231) = (v177, v178, v179);
													break 'b95;
												}
											}
											v232 = bic_r(v190, v229);
											v233 = any(&v232);
											if v233 {
												v262 = ie79f998ce7c151c0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v232, v167);
												v263 = bsl_r(v232, v262, v176);
												(v175, v176, v177, v178, v179) = (v232, v263, v229, v230, v231);
												continue 'l47;
											} else {
												(v182, v183, v184) = (v229, v230, v231);
												break 'b64;
											}
										} else {
											(v182, v183, v184) = (v177, v178, v179);
											break 'b64;
										}
									} else {
										(v182, v183, v184) = (v177, v178, v179);
										break 'b64;
									}
								}
								v185 = bic_r(v129, v182);
								v186 = any(&v185);
								if v186 {
									'b87: {
										v267 = cne_r(v144, splat(4294967295u32 as u32));
										v268 = and_r(v185, v267);
										v269 = bic_r(v185, v267);
										v270 = any(&v268);
										if v270 {
											v273 = i5ae46d659ca63fa6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v268, a0, a1, v144, a2, a3, a4, v183);
											v276 = v273;
											break 'b87;
										} else {
											v276 = splat(v11 as u32);
											break 'b87;
										}
									}
									v278 = bsl_r(v185, bsl_r(v269, v183, v276), v184);
									v279 = orr_r(v182, v185);
									(v86, v87, v88) = (v279, v278, v183);
									break 'b8;
								} else {
									(v86, v87, v88) = (v182, v184, v183);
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
					v281 = a0.wrapping_add(208u64);
					v282 = if0cc618b24a73e89(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v89, v32, v281, v43);
					v284 = cne_r(v282, splat(4294967295u32 as u32));
					v285 = and_r(v89, v284);
					v286 = any(&v285);
					if v286 {
						v289 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), [(v281 as u64); 8], &v285, 48);
						v291 = fla((cx.fp as u64).wrapping_add(35336), 48);
						v292 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v294 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v282));
						v297 = lda_u32(add64(v292, cat_w(v294, R([vdupq_n_u32(0); 2]))), v285);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), [(v281 as u64); 8], &v285, 48);
						v299 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v303 = lda_u32(add64(v299, cat_w(add_r(v294, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v285);
						v305 = cge_r(v297, v303);
						v306 = and_r(v285, v305);
						v307 = bsl_r(v306, splat(0u32 as u32), v87);
						v308 = orr_r(v86, v306);
						v309 = bic_r(v285, v308);
						v310 = any(&v309);
						if v310 {
							v319 = fla((cx.fp as u64).wrapping_add(40960), 48);
							cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), [(v281 as u64); 8], &v309, 48);
							v321 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
							v322 = fla((cx.fp as u64).wrapping_add(40984), 48);
							v323 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
							v328 = lda_u32(add64(v321, mul64(cat_w(add_r(v323, v282), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v309);
							v329 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v309, a0, v328);
							(v332, v333, v334, v335, v336, v337) = (v309, v297, v308, splat(v27 as u32), v88, v307);
							'l26: loop {
								'b38: {
									v338 = any(&v332);
									if v338 {
										v348 = clt_r(v333, v303);
										v349 = and_r(v332, v348);
										v350 = any(&v349);
										if v350 {
											'b50: {
												v353 = i856dab3e34b9177d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v349, splat64(a0 as u64), a1, v329, v333);
												v355 = ceq_r(v353, R([vdupq_n_u32(0); 2]));
												v356 = and_r(v349, v355);
												v357 = bic_r(v349, v356);
												v358 = bic_r(v357, v334);
												v359 = any(&v358);
												if v359 {
													v363 = lda_u64(add64(v329, splat64(600u64 as u64)), v358);
													v369 = lda_u32(add64(v329, add64(v363, cat_w(mul_r(splat(4u32 as u32), v333), R([vdupq_n_u32(0); 2])))), v358);
													v370 = bsl_r(v358, v369, v335);
													v371 = i9b22bd83ee476282(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v358, splat64(a0 as u64), a1, v333, v370, splat64(a3 as u64), a4, v336);
													v372 = bsl_r(v358, v371, v336);
													if a2 {
														v382 = bsl_r(v358, v371, v337);
														v383 = orr_r(v334, v358);
														(v375, v376, v377, v378) = (v383, v370, v372, v382);
														break 'b50;
													} else {
														(v375, v376, v377, v378) = (v334, v370, v372, v337);
														break 'b50;
													}
												} else {
													(v375, v376, v377, v378) = (v334, v335, v336, v337);
													break 'b50;
												}
											}
											v379 = bic_r(v349, v375);
											v380 = any(&v379);
											if v380 {
												v387 = bsl_r(v379, add_r(v333, splat(1u32 as u32)), v333);
												(v332, v333, v334, v335, v336, v337) = (v379, v387, v375, v376, v377, v378);
												continue 'l26;
											} else {
												(v340, v341, v342) = (v375, v377, v378);
												break 'b38;
											}
										} else {
											(v340, v341, v342) = (v334, v336, v337);
											break 'b38;
										}
									} else {
										(v340, v341, v342) = (v334, v336, v337);
										break 'b38;
									}
								}
								v343 = bic_r(v309, v340);
								v344 = bsl_r(v343, v341, v342);
								v345 = orr_r(v340, v343);
								(v313, v314, v315) = (v345, v344, v341);
								break 'b23;
							}
						} else {
							(v313, v314, v315) = (v308, v307, v88);
							break 'b23;
						}
					} else {
						(v313, v314, v315) = (v86, v87, v88);
						break 'b23;
					}
				}
				v316 = bic_r(v89, v313);
				v317 = any(&v316);
				if v317 {
					v390 = fla((cx.fp as u64).wrapping_add(35328), 48);
					cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), [(v281 as u64); 8], &v316, 48);
					v392 = fla((cx.fp as u64).wrapping_add(35360), 48);
					v393 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
					v394 = cle_r(v393, splat(1u32 as u32));
					v395 = v394;
					v396 = bic_r(v316, v395);
					v397 = fla((cx.fp as u64).wrapping_add(35364), 48);
					v398 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
					v402 = ceq_r(orr_r(v394, ceq_r(v398, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v403 = and_r(v316, v402);
					v404 = bsl_r(v403, splat(0u32 as u32), v314);
					v405 = orr_r(v313, v403);
					v406 = bic_r(v316, v405);
					v407 = any(&v406);
					if v407 {
						'b46: {
							v410 = mul_r(splat(8u32 as u32), v43);
							v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(2u32 as u32))));
							v416 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v413), 1);
							v419 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(3u32 as u32))));
							v422 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v419), 1);
							v423 = id0f0da11be57cc13(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, a0, v416);
							v424 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v406, v50), 1);
							v428 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v424.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v429 = bic_r(v406, v428);
							v431 = bsl_r(v429, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v432 = ic5213d776d3f99a3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, a0);
							v433 = v431;
							v434 = id09839cecc425d95(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, v281, v433, splat(if v432 { u32::MAX } else { 0 }));
							v435 = sub_r(R([vdupq_n_u32(0); 2]), v433);
							v436 = id09839cecc425d95(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v406, v281, v435, splat(if v432 { u32::MAX } else { 0 }));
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
									v460 = fla((cx.fp as u64).wrapping_add(11776), 352);
									v461 = fla((cx.fp as u64).wrapping_add(23040), 352);
									i7727a0e11780b2b7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v450, a0, v416);
									v463 = fla((cx.fp as u64).wrapping_add(52736), 352);
									cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v450, 352);
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v450, 352);
									v466 = ie79f998ce7c151c0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v450, v460);
									(v469, v470, v471, v472, v473) = (v450, v466, v449, v315, v448);
									'l51: loop {
										'b67: {
											v474 = any(&v469);
											if v474 {
												v484 = cne_r(v470, splat(4294967295u32 as u32));
												v485 = and_r(v469, v484);
												v486 = any(&v485);
												if v486 {
													'b81: {
														v489 = i5fbed5ed27298b6c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v485, a0, a1, v43, v416, v470);
														v490 = ceq_r(v489, R([vdupq_n_u32(0); 2]));
														v491 = v490;
														v492 = bic_r(v485, v491);
														v493 = any(&v492);
														if v493 {
															v496 = ib11795ce68a67d45(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v492, a0, a1, v43, v470, (-1i64 as i32));
															v498 = bsl_r(v492, ceq_r(v496, R([vdupq_n_u32(0); 2])), v490);
															v501 = v498;
															break 'b81;
														} else {
															v501 = v490;
															break 'b81;
														}
													}
													'b98: {
														v502 = v501;
														v503 = and_r(v485, v502);
														v504 = bic_r(v485, v503);
														v505 = bic_r(v504, v471);
														v506 = any(&v505);
														if v506 {
															v508 = i9b22bd83ee476282(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v505, splat64(a0 as u64), a1, v470, v435, splat64(a3 as u64), a4, v472);
															v509 = bsl_r(v505, v508, v472);
															if a2 {
																v518 = bsl_r(v505, v508, v473);
																v519 = orr_r(v471, v505);
																(v512, v513, v514) = (v519, v509, v518);
																break 'b98;
															} else {
																(v512, v513, v514) = (v471, v509, v473);
																break 'b98;
															}
														} else {
															(v512, v513, v514) = (v471, v472, v473);
															break 'b98;
														}
													}
													v515 = bic_r(v485, v512);
													v516 = any(&v515);
													if v516 {
														v522 = ie79f998ce7c151c0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v515, v460);
														v523 = bsl_r(v515, v522, v470);
														(v469, v470, v471, v472, v473) = (v515, v523, v512, v513, v514);
														continue 'l51;
													} else {
														(v476, v477, v478) = (v512, v513, v514);
														break 'b67;
													}
												} else {
													(v476, v477, v478) = (v471, v472, v473);
													break 'b67;
												}
											} else {
												(v476, v477, v478) = (v471, v472, v473);
												break 'b67;
											}
										}
										v479 = bic_r(v450, v476);
										v480 = bsl_r(v479, v477, v478);
										v481 = orr_r(v476, v479);
										(v454, v455, v456) = (v481, v477, v480);
										break 'b46;
									}
								} else {
									(v454, v455, v456) = (v449, v315, v448);
									break 'b46;
								}
							} else {
								(v454, v455, v456) = (v405, v315, v404);
								break 'b46;
							}
						}
						v457 = bic_r(v406, v454);
						v458 = any(&v457);
						if v458 {
							'b68: {
								v526 = v434;
								v527 = and_r(v457, v526);
								v528 = bic_r(v457, v526);
								v529 = any(&v527);
								if v529 {
									v532 = id0f0da11be57cc13(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v527, a0, v422);
									v535 = v532;
									break 'b68;
								} else {
									v535 = splat(v11 as u32);
									break 'b68;
								}
							}
							v536 = bsl_r(v528, v423, v535);
							(v538, v539, v540, v541, v542) = (v457, v423, v454, v455, v456);
							'l75: loop {
								'b92: {
									v543 = any(&v538);
									if v543 {
										v552 = clt_r(v539, v536);
										v553 = and_r(v538, v552);
										v554 = any(&v553);
										if v554 {
											'b109: {
												v557 = ia2dae68cde77209c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v553, a0, v422, v539);
												v558 = ceq_r(v557, R([vdupq_n_u32(0); 2]));
												v559 = v558;
												v560 = bic_r(v553, v559);
												v561 = any(&v560);
												if v561 {
													v564 = i5fbed5ed27298b6c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v560, a0, a1, v43, v422, v539);
													v566 = bsl_r(v560, ceq_r(v564, R([vdupq_n_u32(0); 2])), v558);
													v569 = v566;
													break 'b109;
												} else {
													v569 = v558;
													break 'b109;
												}
											}
											'b118: {
												v570 = v569;
												v571 = bic_r(v553, v570);
												v572 = any(&v571);
												if v572 {
													v574 = ib11795ce68a67d45(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v571, a0, a1, v43, v539, (1i64 as i32));
													v576 = bsl_r(v571, ceq_r(v574, R([vdupq_n_u32(0); 2])), v569);
													v579 = v576;
													break 'b118;
												} else {
													v579 = v569;
													break 'b118;
												}
											}
											'b130: {
												v580 = v579;
												v581 = and_r(v553, v580);
												v582 = bic_r(v553, v581);
												v583 = bic_r(v582, v540);
												v584 = any(&v583);
												if v584 {
													v586 = i9b22bd83ee476282(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v583, splat64(a0 as u64), a1, v539, v433, splat64(a3 as u64), a4, v541);
													v587 = bsl_r(v583, v586, v541);
													if a2 {
														v596 = bsl_r(v583, v586, v542);
														v597 = orr_r(v540, v583);
														(v590, v591, v592) = (v597, v587, v596);
														break 'b130;
													} else {
														(v590, v591, v592) = (v540, v587, v542);
														break 'b130;
													}
												} else {
													(v590, v591, v592) = (v540, v541, v542);
													break 'b130;
												}
											}
											v593 = bic_r(v553, v590);
											v594 = any(&v593);
											if v594 {
												v601 = bsl_r(v593, add_r(v539, splat(1u32 as u32)), v539);
												(v538, v539, v540, v541, v542) = (v593, v601, v590, v591, v592);
												continue 'l75;
											} else {
												(v545, v546, v547) = (v590, v591, v592);
												break 'b92;
											}
										} else {
											(v545, v546, v547) = (v540, v541, v542);
											break 'b92;
										}
									} else {
										(v545, v546, v547) = (v540, v541, v542);
										break 'b92;
									}
								}
								v548 = bic_r(v457, v545);
								v549 = any(&v548);
								if v549 {
									v604 = ceq_r(v416, splat(4294967295u32 as u32));
									v607 = orr_r(v604, ceq_r(v436, R([vdupq_n_u32(0); 2])));
									v608 = and_r(v548, v607);
									v609 = bsl_r(v608, v546, v547);
									v610 = orr_r(v545, v608);
									v611 = bic_r(v548, v610);
									v612 = any(&v611);
									if v612 {
										(v617, v618) = (v611, v422);
										'l115: loop {
											'b127: {
												v619 = any(&v617);
												if v619 {
													v626 = cne_r(v618, splat(4294967295u32 as u32));
													v629 = and_r(v626, cne_r(v618, v416));
													v630 = and_r(v617, v629);
													v631 = any(&v630);
													if v631 {
														v634 = fla((cx.fp as u64).wrapping_add(12032), 80);
														i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v630, a0, v618);
														v636 = fla((cx.fp as u64).wrapping_add(44032), 80);
														cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v630, 80);
														v639 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v640 = bsl_r(v630, v639, v618);
														v641 = bic_r(v630, v610);
														(v617, v618) = (v641, v640);
														continue 'l115;
													} else {
														break 'b127;
													}
												} else {
													break 'b127;
												}
											}
											'b136: {
												v622 = ceq_r(v618, v416);
												v623 = and_r(v611, v622);
												v624 = any(&v623);
												if v624 {
													v644 = bsl_r(v623, v422, v618);
													(v653, v654, v655, v656, v657) = (v623, v644, v610, v546, v609);
													'l135: loop {
														'b143: {
															v658 = any(&v653);
															if v658 {
																v665 = cne_r(v654, v416);
																v666 = and_r(v653, v665);
																v667 = any(&v666);
																if v667 {
																	v670 = fla((cx.fp as u64).wrapping_add(12032), 80);
																	v671 = fla((cx.fp as u64).wrapping_add(14592), 80);
																	i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v666, a0, v654);
																	v673 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v666, 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v666, 80);
																	v676 = i656a630378dcdbc5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v666, v670);
																	(v679, v680, v681, v682, v683) = (v666, splat(0u32 as u32), v655, v656, v657);
																	'l145: loop {
																		'b155: {
																			v684 = any(&v679);
																			if v684 {
																				v695 = clt_r(v680, v676);
																				v696 = and_r(v679, v695);
																				v697 = any(&v696);
																				if v697 {
																					'b161: {
																						v700 = i8841ab1956344e12(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v696, splat64(a0 as u64), v670, v680);
																						v701 = ceq_r(v700, splat(4294967295u32 as u32));
																						v703 = orr_r(v701, cge_r(v700, v423));
																						v704 = v703;
																						v705 = bic_r(v696, v704);
																						v706 = any(&v705);
																						if v706 {
																							v709 = fla((cx.fp as u64).wrapping_add(12084), 80);
																							v710 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																							v711 = ia2dae68cde77209c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v705, a0, v710, v700);
																							v713 = bsl_r(v705, ceq_r(v711, R([vdupq_n_u32(0); 2])), v703);
																							v716 = v713;
																							break 'b161;
																						} else {
																							v716 = v703;
																							break 'b161;
																						}
																					}
																					'b167: {
																						v717 = v716;
																						v718 = bic_r(v696, v717);
																						v719 = any(&v718);
																						if v719 {
																							v721 = i5fbed5ed27298b6c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v718, a0, a1, v43, v416, v700);
																							v723 = bsl_r(v718, ceq_r(v721, R([vdupq_n_u32(0); 2])), v716);
																							v726 = v723;
																							break 'b167;
																						} else {
																							v726 = v716;
																							break 'b167;
																						}
																					}
																					'b173: {
																						v727 = v726;
																						v728 = bic_r(v696, v727);
																						v729 = any(&v728);
																						if v729 {
																							v731 = ib11795ce68a67d45(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v728, a0, a1, v43, v700, (-1i64 as i32));
																							v733 = bsl_r(v728, ceq_r(v731, R([vdupq_n_u32(0); 2])), v726);
																							v736 = v733;
																							break 'b173;
																						} else {
																							v736 = v726;
																							break 'b173;
																						}
																					}
																					'b183: {
																						v737 = v736;
																						v738 = and_r(v696, v737);
																						v739 = bic_r(v696, v738);
																						v740 = bic_r(v739, v681);
																						v741 = any(&v740);
																						if v741 {
																							v743 = i9b22bd83ee476282(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v740, splat64(a0 as u64), a1, v700, v435, splat64(a3 as u64), a4, v682);
																							v744 = bsl_r(v740, v743, v682);
																							if a2 {
																								v753 = bsl_r(v740, v743, v683);
																								v754 = orr_r(v681, v740);
																								(v747, v748, v749) = (v754, v744, v753);
																								break 'b183;
																							} else {
																								(v747, v748, v749) = (v681, v744, v683);
																								break 'b183;
																							}
																						} else {
																							(v747, v748, v749) = (v681, v682, v683);
																							break 'b183;
																						}
																					}
																					v750 = bic_r(v696, v747);
																					v751 = any(&v750);
																					if v751 {
																						v758 = bsl_r(v750, add_r(v680, splat(1u32 as u32)), v680);
																						(v679, v680, v681, v682, v683) = (v750, v758, v747, v748, v749);
																						continue 'l145;
																					} else {
																						(v686, v687, v688) = (v747, v748, v749);
																						break 'b155;
																					}
																				} else {
																					(v686, v687, v688) = (v681, v682, v683);
																					break 'b155;
																				}
																			} else {
																				(v686, v687, v688) = (v681, v682, v683);
																				break 'b155;
																			}
																		}
																		v689 = bic_r(v666, v686);
																		v690 = fla((cx.fp as u64).wrapping_add(12084), 80);
																		v691 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																		v692 = bsl_r(v689, v691, v654);
																		(v653, v654, v655, v656, v657) = (v689, v692, v686, v687, v688);
																		continue 'l135;
																	}
																} else {
																	break 'b143;
																}
															} else {
																break 'b143;
															}
														}
														v660 = bic_r(v623, v655);
														v661 = bsl_r(v660, v656, v657);
														v662 = orr_r(v655, v660);
														(v647, v648, v649) = (v662, v656, v661);
														break 'b136;
													}
												} else {
													(v647, v648, v649) = (v610, v546, v609);
													break 'b136;
												}
											}
											v650 = bic_r(v611, v647);
											v651 = any(&v650);
											if v651 {
												(v763, v764, v765, v766, v767) = (v650, splat(0u32 as u32), v647, v648, v649);
												'l144: loop {
													'b152: {
														v768 = any(&v763);
														if v768 {
															v777 = clt_r(v764, v423);
															v778 = and_r(v763, v777);
															v779 = any(&v778);
															if v779 {
																'b160: {
																	v782 = ia2dae68cde77209c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v778, a0, v416, v764);
																	v783 = ceq_r(v782, R([vdupq_n_u32(0); 2]));
																	v784 = v783;
																	v785 = bic_r(v778, v784);
																	v786 = any(&v785);
																	if v786 {
																		v789 = ia2dae68cde77209c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v785, a0, v422, v764);
																		v790 = bsl_r(v785, v789, v783);
																		v793 = v790;
																		break 'b160;
																	} else {
																		v793 = v783;
																		break 'b160;
																	}
																}
																'b166: {
																	v794 = v793;
																	v795 = bic_r(v778, v794);
																	v796 = any(&v795);
																	if v796 {
																		v798 = i5fbed5ed27298b6c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v795, a0, a1, v43, v416, v764);
																		v800 = bsl_r(v795, ceq_r(v798, R([vdupq_n_u32(0); 2])), v793);
																		v803 = v800;
																		break 'b166;
																	} else {
																		v803 = v793;
																		break 'b166;
																	}
																}
																'b172: {
																	v804 = v803;
																	v805 = bic_r(v778, v804);
																	v806 = any(&v805);
																	if v806 {
																		v808 = ib11795ce68a67d45(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v805, a0, a1, v43, v764, (-1i64 as i32));
																		v810 = bsl_r(v805, ceq_r(v808, R([vdupq_n_u32(0); 2])), v803);
																		v813 = v810;
																		break 'b172;
																	} else {
																		v813 = v803;
																		break 'b172;
																	}
																}
																'b180: {
																	v814 = v813;
																	v815 = and_r(v778, v814);
																	v816 = bic_r(v778, v815);
																	v817 = bic_r(v816, v765);
																	v818 = any(&v817);
																	if v818 {
																		v820 = i9b22bd83ee476282(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v817, splat64(a0 as u64), a1, v764, v435, splat64(a3 as u64), a4, v766);
																		v821 = bsl_r(v817, v820, v766);
																		if a2 {
																			v830 = bsl_r(v817, v820, v767);
																			v831 = orr_r(v765, v817);
																			(v824, v825, v826) = (v831, v821, v830);
																			break 'b180;
																		} else {
																			(v824, v825, v826) = (v765, v821, v767);
																			break 'b180;
																		}
																	} else {
																		(v824, v825, v826) = (v765, v766, v767);
																		break 'b180;
																	}
																}
																v827 = bic_r(v778, v824);
																v828 = any(&v827);
																if v828 {
																	v835 = bsl_r(v827, add_r(v764, splat(1u32 as u32)), v764);
																	(v763, v764, v765, v766, v767) = (v827, v835, v824, v825, v826);
																	continue 'l144;
																} else {
																	(v770, v771, v772) = (v824, v825, v826);
																	break 'b152;
																}
															} else {
																(v770, v771, v772) = (v765, v766, v767);
																break 'b152;
															}
														} else {
															(v770, v771, v772) = (v765, v766, v767);
															break 'b152;
														}
													}
													v773 = bic_r(v650, v770);
													v774 = bsl_r(v773, v771, v772);
													v62 = v774;
													break 'b5;
												}
											} else {
												v62 = v649;
												break 'b5;
											}
										}
									} else {
										v62 = v609;
										break 'b5;
									}
								} else {
									v62 = v547;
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
					v62 = v314;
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

/// `wv_wave`, called.
pub(super) unsafe fn if044ac8f2b96b7b8(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	v1 = k;
	v7 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v9 = add_r(splat(v7 as u32), mul_r(splat(4u32 as u32), a1));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(v12, splat(20u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	return v16;
}

/// `one_level`, called.
pub(super) unsafe fn if0578b63d3db936e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v19: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v86: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v80: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v122: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v115: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v157: R<2>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v179: R<4>;
	let mut v183: R<4>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v210: u64;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v218: R<4>;
	let mut v222: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v233: R<2>;
	let mut v251: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<2>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v15 = false;
		v19 = 0i64;
		v20 = (l64(a0)[first(&v3) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = (l64(a1)[first(&v3) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v3, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = add64(a0, splat64(184u64 as u64));
			v32 = lda_u64(v31, v3);
			v34 = lda_u32(add64(v32, splat64(0u64 as u64)), v3);
			v35 = sub_r(v34, splat(1u32 as u32));
			v36 = lda_u64(a1, v3);
			v37 = add64(a1, splat64(36u64 as u64));
			v38 = lda_u32(v37, v3);
			v43 = lda_u32(add64(v36, cat_w(add_r(v38, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v3);
			v44 = add_r(a2, splat(1u32 as u32));
			v45 = lda_u64(v31, v3);
			v46 = i866f7792fc2cdd67(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v45, v35);
			(v52, v53) = (v3, a2);
			'l3: loop {
				'b9: {
					v54 = any(&v52);
					if v54 {
						'b10: {
							v56 = cgt_r(v53, splat(0u32 as u32));
							v57 = v56;
							v58 = and_r(v52, v57);
							v59 = any(&v58);
							if v59 {
								v62 = lda_u64(a1, v58);
								v63 = lda_u32(v37, v58);
								v69 = lda_u32(add64(v62, cat_w(add_r(v63, mul_r(splat(4u32 as u32), sub_r(v53, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v58);
								v70 = i9039f5d260ac36a3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v58, a0, v46, v35, v69, v43);
								v71 = bsl_r(v58, v70, v56);
								v74 = v71;
								break 'b10;
							} else {
								v74 = v56;
								break 'b10;
							}
						}
						v75 = v74;
						v76 = and_r(v52, v75);
						v77 = any(&v76);
						if v77 {
							v80 = bsl_r(v76, sub_r(v53, splat(1u32 as u32)), v53);
							(v52, v53) = (v76, v80);
							continue 'l3;
						} else {
							(v83, v84, v85) = (v3, v44, splat(v10 as u32));
							break 'b9;
						}
					} else {
						(v83, v84, v85) = (v3, v44, splat(v10 as u32));
						break 'b9;
					}
				}
				'l9: loop {
					'b17: {
						v86 = any(&v83);
						if v86 {
							'b18: {
								v88 = lda_u64(a1, v83);
								v90 = lda_u32(add64(v88, splat64(0u64 as u64)), v83);
								v91 = bsl_r(v83, v90, v85);
								v92 = clt_r(v84, v91);
								v93 = v92;
								v94 = and_r(v83, v93);
								v95 = any(&v94);
								if v95 {
									v98 = lda_u64(a1, v94);
									v99 = lda_u32(v37, v94);
									v104 = lda_u32(add64(v98, cat_w(add_r(v99, mul_r(splat(4u32 as u32), v84)), R([vdupq_n_u32(0); 2]))), v94);
									v105 = i9039f5d260ac36a3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v94, a0, v46, v35, v104, v43);
									v106 = bsl_r(v94, v105, v92);
									v109 = v106;
									break 'b18;
								} else {
									v109 = v92;
									break 'b18;
								}
							}
							v110 = v109;
							v111 = and_r(v83, v110);
							v112 = any(&v111);
							if v112 {
								v115 = bsl_r(v111, add_r(v84, splat(1u32 as u32)), v84);
								(v83, v84, v85) = (v111, v115, v91);
								continue 'l9;
							} else {
								(v118, v119, v120, v121) = (v3, v53, splat(if v15 { u32::MAX } else { 0 }), v7);
								break 'b17;
							}
						} else {
							(v118, v119, v120, v121) = (v3, v53, splat(if v15 { u32::MAX } else { 0 }), v7);
							break 'b17;
						}
					}
					'l17: loop {
						'b25: {
							v122 = any(&v118);
							if v122 {
								v130 = clt_r(v119, v84);
								v131 = and_r(v118, v130);
								v132 = any(&v131);
								if v132 {
									v135 = cne_r(v119, a2);
									v136 = v135;
									v137 = and_r(v131, v136);
									v138 = lda_u64(a1, v137);
									v140 = lda_u32(add64(a1, splat64(40u64 as u64)), v137);
									v145 = lda_u32(add64(v138, cat_w(add_r(v140, mul_r(splat(4u32 as u32), v119)), R([vdupq_n_u32(0); 2]))), v137);
									v148 = and_r(v135, ceq_r(v145, splat(1u32 as u32)));
									v149 = and_r(v131, v148);
									v150 = bsl_r(v149, splat(if false { u32::MAX } else { 0 }), v120);
									v151 = orr_r(v121, v149);
									v152 = bic_r(v131, v151);
									v153 = any(&v152);
									if v153 {
										v157 = bsl_r(v152, add_r(v119, splat(1u32 as u32)), v119);
										(v118, v119, v120, v121) = (v152, v157, v150, v151);
										continue 'l17;
									} else {
										(v124, v125) = (v151, v150);
										break 'b25;
									}
								} else {
									(v124, v125) = (v121, v120);
									break 'b25;
								}
							} else {
								(v124, v125) = (v121, v120);
								break 'b25;
							}
						}
						v126 = bic_r(v3, v124);
						v127 = any(&v126);
						if v127 {
							'b32: {
								v160 = fla((cx.fp as u64).wrapping_add(10240), 352);
								v161 = add64(a0, splat64(200u64 as u64));
								v162 = lda_u32(v161, v126);
								v164 = lda_u64(add64(a0, splat64(176u64 as u64)), v126);
								v165 = fla((cx.fp as u64).wrapping_add(21504), 352);
								v166 = (l64(a0)[first(&v126) & 7] as u64);
								v168 = eq64(a0, splat64(v166 as u64));
								v169 = bic_r(v126, v168);
								v170 = (l64(v164)[first(&v126) & 7] as u64);
								v172 = eq64(v164, splat64(v170 as u64));
								v173 = bic_r(v126, v172);
								v174 = orr_r(v169, v173);
								v175 = any(&v174);
								if v175 {
									i4f7c401147a25dc6(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v126, a0, v162, v164, v43, v46, v35);
									v179 = fla((cx.fp as u64).wrapping_add(64000), 352);
									cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(64000), &v126, 352);
									break 'b32;
								} else {
									ie0404b981a7b6f17(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v126, v166, v162, v170, v43, v46, v35);
									v183 = fla((cx.fp as u64).wrapping_add(64000), 352);
									cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(64000), &v126, 352);
									break 'b32;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(21504), &v126, 352);
							v187 = ie79f998ce7c151c0(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v126, v160);
							(v189, v190, v191, v192, v193) = (v126, v187, splat64(v19 as u64), v124, v125);
							'l33: loop {
								'b38: {
									v194 = any(&v189);
									if v194 {
										v202 = cne_r(v190, splat(4294967295u32 as u32));
										v203 = and_r(v189, v202);
										v204 = any(&v203);
										if v204 {
											'b41: {
												v207 = lda_u32(v161, v203);
												v208 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v203, a0, v207, v190);
												v209 = fla((cx.fp as u64).wrapping_add(40704), 80);
												v210 = (l64(a0)[first(&v203) & 7] as u64);
												v212 = eq64(a0, splat64(v210 as u64));
												v213 = bic_r(v203, v212);
												v214 = any(&v213);
												if v214 {
													i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v203, a0, v208);
													v218 = fla((cx.fp as u64).wrapping_add(52736), 80);
													cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52736), &v203, 80);
													break 'b41;
												} else {
													i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v203, v210, v208);
													v222 = fla((cx.fp as u64).wrapping_add(52736), 80);
													cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52736), &v203, 80);
													break 'b41;
												}
											}
											v225 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v203, v209, v190, v35);
											v226 = bsl_w(v203, v225, v191);
											(v228, v229, v230) = (v203, v53, splat(if false { u32::MAX } else { 0 }));
											'l42: loop {
												'b47: {
													v231 = any(&v228);
													if v231 {
														v243 = clt_r(v229, v84);
														v246 = and_r(v243, ceq_r(v230, R([vdupq_n_u32(0); 2])));
														v247 = and_r(v228, v246);
														v248 = any(&v247);
														if v248 {
															'b52: {
																v251 = lda_u64(a1, v247);
																v253 = lda_u32(add64(a1, splat64(40u64 as u64)), v247);
																v254 = mul_r(splat(4u32 as u32), v229);
																v258 = lda_u32(add64(v251, cat_w(add_r(v253, v254), R([vdupq_n_u32(0); 2]))), v247);
																v259 = cne_r(v258, splat(1u32 as u32));
																v260 = v259;
																v261 = and_r(v247, v260);
																v262 = any(&v261);
																if v262 {
																	v265 = lda_u64(a1, v261);
																	v266 = lda_u32(v37, v261);
																	v270 = lda_u32(add64(v265, cat_w(add_r(v266, v254), R([vdupq_n_u32(0); 2]))), v261);
																	v271 = ic0a31ccb4b6456ba(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v261, a0, v270, v35);
																	v273 = bsl_r(v261, eq64(v271, v226), v259);
																	v276 = v273;
																	break 'b52;
																} else {
																	v276 = v259;
																	break 'b52;
																}
															}
															v277 = bsl_r(v247, v276, v230);
															v278 = bic_r(v247, v192);
															v279 = any(&v278);
															if v279 {
																v282 = bsl_r(v278, add_r(v229, splat(1u32 as u32)), v229);
																(v228, v229, v230) = (v278, v282, v277);
																continue 'l42;
															} else {
																v233 = v277;
																break 'b47;
															}
														} else {
															v233 = v230;
															break 'b47;
														}
													} else {
														v233 = v230;
														break 'b47;
													}
												}
												v234 = bic_r(v203, v192);
												v236 = ceq_r(v233, R([vdupq_n_u32(0); 2]));
												v237 = and_r(v234, v236);
												v238 = bsl_r(v237, splat(if false { u32::MAX } else { 0 }), v193);
												v239 = orr_r(v192, v237);
												v240 = bic_r(v203, v239);
												v241 = any(&v240);
												if v241 {
													v285 = ie79f998ce7c151c0(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v240, v160);
													v286 = bsl_r(v240, v285, v190);
													(v189, v190, v191, v192, v193) = (v240, v286, v226, v239, v238);
													continue 'l33;
												} else {
													(v196, v197) = (v239, v238);
													break 'b38;
												}
											}
										} else {
											(v196, v197) = (v192, v193);
											break 'b38;
										}
									} else {
										(v196, v197) = (v192, v193);
										break 'b38;
									}
								}
								v198 = bic_r(v126, v196);
								v199 = bsl_r(v198, splat(if true { u32::MAX } else { 0 }), v197);
								v50 = v199;
								break 'b4;
							}
						} else {
							v50 = v125;
							break 'b4;
						}
					}
				}
			}
		} else {
			v48 = i9b1d36b1aa61e1db(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, v24, a2);
			v50 = v48;
			break 'b4;
		}
	}
	return v50;
}

/// `fx_own`, called.
pub(super) unsafe fn if0cc618b24a73e89(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v11 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32))));
		v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-3)))), splat(v11 as u32)));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v18, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v7 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `src_item`, called.
pub(super) unsafe fn if104840423a447fd(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v13: i64;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v117: R<4>;
	let mut v121: R<4>;
	let mut v126: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v13 = 0i64;
		v14 = fla((cx.fp as u64).wrapping_add(7424), 80);
		v16 = lda_u32(add64(a0, splat64(192u64 as u64)), v2);
		v17 = fla((cx.fp as u64).wrapping_add(9984), 80);
		v18 = (l64(a0)[first(&v2) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v16);
			v25 = fla((cx.fp as u64).wrapping_add(27136), 80);
			cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(27136), &v2, 80);
			break 'b3;
		} else {
			i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v18, v16);
			v29 = fla((cx.fp as u64).wrapping_add(27136), 80);
			cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(27136), &v2, 80);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v2, 80);
	(v34, v35, v36, v37, v38, v39, v40) = (v2, a1, splat(0u32 as u32), splat(v10 as u32), splat64(v13 as u64), splat(v10 as u32), v8);
	'l4: loop {
		'b9: {
			v41 = fla((cx.fp as u64).wrapping_add(7472), 80);
			v42 = ld_u32(((cx.fp as u64).wrapping_add(7472)) as *const u8, iota(0), 80);
			v43 = fla((cx.fp as u64).wrapping_add(7468), 80);
			v44 = ld_u32(((cx.fp as u64).wrapping_add(7468)) as *const u8, iota(0), 80);
			v45 = sub_r(v42, v44);
			v46 = i17d5ea36d93c24c6(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v34, v14);
			v47 = add_r(v45, v46);
			v48 = clt_r(v35, v47);
			v49 = v48;
			v50 = bic_r(v34, v49);
			v51 = add_r(v36, splat(1u32 as u32));
			v53 = lda_u32(add64(a0, splat64(196u64 as u64)), v50);
			v56 = orr_r(v48, ceq_r(v51, v53));
			v57 = and_r(v34, v56);
			v58 = any(&v57);
			if v58 {
				'b10: {
					sta_u8(a3, v57, and_r(cge_r(v35, v45), splat(1)));
					v62 = cne_r(lda_u8(a3, v57), R([vdupq_n_u32(0); 2]));
					v63 = v62;
					v64 = and_r(v57, v63);
					v65 = bic_r(v57, v63);
					v66 = any(&v64);
					if v66 {
						v76 = fla((cx.fp as u64).wrapping_add(7440), 80);
						v77 = ld_u64(((cx.fp as u64).wrapping_add(7440)) as *const u8, iota(0), 80);
						v78 = ld_u64(((cx.fp as u64).wrapping_add(7440)) as *const u8, iota(0), 80);
						v80 = lda_u32(add64(v78, splat64(8u64 as u64)), v64);
						v81 = bsl_r(v64, v80, v37);
						v84 = i08d9859378a255db(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v64, v77, 0u32, sub_r(add_r(v81, v35), v45), splat(1u32 as u32), 0u64);
						v86 = bsl_w(v64, v84, v38);
						v88 = bsl_r(v64, (lo::<2, 4>(v86)), v39);
						(v91, v92, v93) = (v88, v81, v86);
						break 'b10;
					} else {
						(v91, v92, v93) = (v39, v37, v38);
						break 'b10;
					}
				}
				v94 = ld_u32(((cx.fp as u64).wrapping_add(7468)) as *const u8, iota(0), 80);
				v96 = bsl_r(v65, add_r(v94, v35), v91);
				sta_u32(a2, v57, v96);
				v98 = fla((cx.fp as u64).wrapping_add(15872), 80);
				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(7424), &v57, 80);
				v100 = orr_r(v40, v57);
				(v69, v70, v71, v72) = (v100, v92, v93, v96);
				break 'b9;
			} else {
				(v69, v70, v71, v72) = (v40, v37, v38, v39);
				break 'b9;
			}
		}
		'b15: {
			v73 = bic_r(v34, v69);
			v74 = any(&v73);
			if v74 {
				'b16: {
					v103 = bsl_r(v73, sub_r(v35, v47), v35);
					v104 = fla((cx.fp as u64).wrapping_add(7476), 80);
					v105 = ld_u32(((cx.fp as u64).wrapping_add(7476)) as *const u8, iota(0), 80);
					v106 = fla((cx.fp as u64).wrapping_add(13312), 80);
					v107 = (l64(a0)[first(&v73) & 7] as u64);
					v109 = eq64(a0, splat64(v107 as u64));
					v110 = bic_r(v73, v109);
					v111 = any(&v110);
					if v111 {
						i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, a0, v105);
						v117 = fla((cx.fp as u64).wrapping_add(27136), 80);
						cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(27136), &v73, 80);
						break 'b16;
					} else {
						i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, v107, v105);
						v121 = fla((cx.fp as u64).wrapping_add(27136), 80);
						cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(27136), &v73, 80);
						break 'b16;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(13312), &v73, 80);
				v114 = v103;
				break 'b15;
			} else {
				v114 = v35;
				break 'b15;
			}
		}
		if v74 {
			v126 = bsl_r(v73, v51, v36);
			if v74 {
				(v34, v35, v36, v37, v38, v39, v40) = (v73, v114, v126, v70, v71, v72, v69);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_ranges_items_inner`, called.
pub(super) unsafe fn if11aa48dbd5e0b2a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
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
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ia735a4c70e88f3da(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

