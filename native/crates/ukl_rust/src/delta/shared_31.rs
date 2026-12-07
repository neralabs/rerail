//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `clif_rel_get`, called.
pub(super) unsafe extern "C" fn i622b61923f165d35(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<4>;
	let mut v34: R<4>;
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
	let mut v99: R<4>;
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
					v99 = i601c36caffca47c0(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i601c36caffca47c0(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `wave_semi_write`'s chunk of every lane.
pub(super) unsafe fn i6235dbf31f811fac(cx: Cx) {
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
	i1b1c7b57240be8d5(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `ch_fn_entries`, called.
pub(super) unsafe extern "C" fn i6264ad38ec2128f4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: u32;
	v0 = k;
	v13 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1));
	v14 = add_r(v13, splat(4u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v17.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
	(v21, v22) = (1u32, v19);
	'l1: loop {
		'b6: {
			v24 = 4u32.wrapping_mul(1u32.wrapping_add(v21));
			v25 = add_r(v13, splat(v24 as u32));
			v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = cne_r(v28, splat(0u32 as u32));
			v31 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v28.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
			v34 = and_r(v29, cgt_r(v31, v22));
			v35 = and_r(v0, v34);
			v36 = bsl_r(v35, v31, v22);
			v37 = any(&v0);
			if v37 {
				v41 = v21.wrapping_add(1u32);
				if v37 {
					if ((v41 < 3u32)) {
						(v21, v22) = (v41, v36);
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
		return add_r(v36, splat(1u32 as u32));
	}
}

/// `wave_gate_gate_items_inner`, called.
pub(super) unsafe extern "C" fn i62a288319d225b24(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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

/// `house_probe_items_inner`, called.
pub(super) unsafe extern "C" fn i62db31450d9961c8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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

/// `drop_parts_header_items_inner`, called.
pub(super) unsafe extern "C" fn i62eaeb66d6510305(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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

/// `atoms_end`, called.
pub(super) unsafe extern "C" fn i633c54e387ed9dde(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i32;
	let mut v17: i32;
	let mut v19: i32;
	let mut v20: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i32);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v19 = v14.wrapping_add(v17.wrapping_mul((8i64 as i32)));
	v20 = (v19 as u32);
	v22 = add_r(splat(v20 as u32), mul_r(splat(8u32 as u32), a1));
	v25 = ldg_u32_o((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v2, v22), 1);
	return v25;
}

/// `po_rows`, called.
pub(super) unsafe extern "C" fn i63563322ab7b307f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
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
		v7 = fla((fp as u64).wrapping_add(9216), 4);
		v39 = (fp as u64).wrapping_add(9216);
		v8 = fla((fp as u64).wrapping_add(9472), 4);
		v40 = (fp as u64).wrapping_add(9472);
		v9 = { let c0: R<2> = splat(a2 as u32); i128cb029d48885e1(cx, fp.wrapping_add(10752), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v39, v40) };
		v11 = ceq_r(v9, splat(4294967295u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v18 = cne_r(v16, splat(4294967295u32 as u32));
				v19 = and_r(v13, v18);
				v20 = bic_r(v13, v18);
				v21 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v22 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v23 = bsl_r(v20, v22, v21);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v13, v25);
				v27 = any(&v26);
				if v27 {
					v32 = { let c0: R<4> = splat64(0u64 as u64); let c1: R<2> = splat(0u32 as u32); i4ad1f408ea797c29(cx, fp.wrapping_add(10752), v26[0], v26[1], a0[0], a0[1], a0[2], a0[3], v23[0], v23[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1]) };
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

/// `enc_forms`, called.
pub(super) unsafe extern "C" fn i6371e71ecd075e5e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v14 = add64(a0, splat64(68u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = clt_r(a2, v15);
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32(add64(a0, splat64(72u64 as u64)), v18);
			v24 = cne_r(v22, splat(1u32 as u32));
			v25 = bic_r(v18, v24);
			v26 = any(&v25);
			if v26 {
				v34 = lda_u32(v14, v25);
				v35 = i6cbe478da8a9d361(cx, fp.wrapping_add(4608), v25[0], v25[1], a1[0], a1[1], a1[2], a1[3], v34[0], v34[1], a2[0], a2[1]);
				v37 = cne_r(v35, splat(0u32 as u32));
				v38 = bic_r(v25, v37);
				v40 = bsl_r(v25, bsl_r(v38, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
				(v29, v30) = (v18, v40);
				break 'b5;
			} else {
				(v29, v30) = (v18, splat(1u32 as u32));
				break 'b5;
			}
		} else {
			(v29, v30) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v31 = bic_r(v0, v29);
		v32 = any(&v31);
		if v32 {
			v43 = lda_u32(v14, v31);
			v44 = add64(a0, splat64(80u64 as u64));
			v45 = lda_u32(v44, v31);
			v47 = cge_r(a2, add_r(v43, v45));
			v48 = v47;
			v49 = and_r(v31, v48);
			v50 = lda_u32(v14, v49);
			v51 = sub_r(a2, v50);
			v52 = lda_u32(v44, v49);
			v53 = sub_r(v51, v52);
			v55 = lda_u32(add64(a0, splat64(76u64 as u64)), v49);
			v58 = and_r(v47, cge_r(v53, v55));
			v59 = and_r(v31, v58);
			v60 = bsl_r(v59, splat(0u32 as u32), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = bsl_r(v62, splat(1u32 as u32), v60);
			v66 = v63;
			break 'b8;
		} else {
			v66 = v30;
			break 'b8;
		}
	}
	return v66;
}

/// `phase_encplan`, called.
pub(super) unsafe extern "C" fn i6373f9e6403c9580(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v9: R<2>;
	let mut v18: R<2>;
	let mut v36: u32;
	let mut v46: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v74: bool;
	let mut v76: u32;
	let mut v86: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v100: bool;
	let mut v118: u32;
	let mut v121: i64;
	let mut v124: i32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v102: u32;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v247: R<2>;
	let mut v158: u32;
	let mut v161: i64;
	let mut v164: i32;
	let mut v168: u32;
	let mut v244: u32;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v110: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v208: R<2>;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v273: u32;
	let mut v274: u64;
	let mut v276: u64;
	let mut v278: u32;
	let mut v280: u32;
	let mut v281: u32;
	let mut v291: u32;
	let mut v292: u64;
	let mut v294: u64;
	let mut v298: u32;
	let mut v299: R<2>;
	let mut v300: u32;
	let mut v301: u32;
	let mut v302: bool;
	let mut v304: bool;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v308: u32;
	let mut v319: u64;
	let mut v320: u64;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v331: u32;
	let mut v332: u64;
	let mut v334: u64;
	let mut v336: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v342: u64;
	let mut v344: u64;
	let mut v346: u64;
	let mut v349: u64;
	let mut v351: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v364: u64;
	let mut v367: i64;
	let mut v369: i64;
	let mut v370: R<4>;
	let mut v371: R<4>;
	let mut v372: u32;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v229: u32;
	let mut v377: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v721: R<2>;
	let mut v722: u32;
	let mut v723: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v312: u32;
	let mut v380: R<4>;
	let mut v384: bool;
	let mut v433: bool;
	let mut v711: u32;
	let mut v725: u32;
	let mut v726: u32;
	let mut v727: u64;
	let mut v729: u64;
	let mut v730: u32;
	let mut v731: u32;
	let mut v734: u32;
	let mut v735: u64;
	let mut v737: u64;
	let mut v739: u64;
	let mut v741: u64;
	let mut v743: u64;
	let mut v745: u64;
	let mut v747: u64;
	let mut v749: u64;
	let mut v751: bool;
	let mut v221: u32;
	let mut v313: bool;
	let mut v387: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v394: u64;
	let mut v397: u64;
	let mut v399: u64;
	let mut v402: u32;
	let mut v403: u32;
	let mut v409: u32;
	let mut v410: u64;
	let mut v412: u64;
	let mut v414: u64;
	let mut v416: u64;
	let mut v418: u64;
	let mut v420: u64;
	let mut v422: u64;
	let mut v424: u32;
	let mut v682: u32;
	let mut v683: u32;
	let mut v684: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v758: R<2>;
	let mut v762: R<2>;
	let mut v760: bool;
	let mut v316: R<2>;
	let mut v443: u64;
	let mut v436: u64;
	let mut v437: u64;
	let mut v438: u64;
	let mut v439: u64;
	let mut v441: u64;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: bool;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v766: u32;
	let mut v768: u32;
	let mut v779: u64;
	let mut v781: bool;
	let mut v444: u64;
	let mut v445: bool;
	let mut v699: u32;
	let mut v700: u32;
	let mut v701: R<2>;
	let mut v703: R<2>;
	let mut v706: R<2>;
	let mut v818: u32;
	let mut v785: R<2>;
	let mut v447: bool;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v788: u32;
	let mut v790: u32;
	let mut v792: u64;
	let mut v793: u32;
	let mut v794: u64;
	let mut v795: u32;
	let mut v809: u64;
	let mut v811: bool;
	let mut v815: R<2>;
	let mut v453: R<2>;
	let mut v454: u32;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v459: R<2>;
	let mut v457: bool;
	let mut v460: R<2>;
	let mut v461: bool;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v566: u32;
	let mut v567: u32;
	let mut v577: u32;
	let mut v578: bool;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v591: u64;
	let mut v594: R<4>;
	let mut v595: R<2>;
	let mut v597: u32;
	let mut v598: u32;
	let mut v605: u32;
	let mut v613: u64;
	let mut v616: u64;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v475: R<2>;
	let mut v478: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v625: u32;
	let mut v626: u32;
	let mut v633: u32;
	let mut v641: u64;
	let mut v643: R<4>;
	let mut v646: R<4>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v649: bool;
	let mut v650: u64;
	let mut v651: u64;
	let mut v488: u64;
	let mut v490: u32;
	let mut v493: R<4>;
	let mut v494: R<2>;
	let mut v657: u32;
	let mut v658: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v663: u32;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v670: u32;
	let mut v671: R<2>;
	let mut v529: u64;
	let mut v530: u32;
	let mut v522: u64;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v498: u32;
	let mut v499: u64;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<4>;
	let mut v527: R<2>;
	let mut v557: u32;
	let mut v501: u32;
	let mut v502: u32;
	let mut v508: u32;
	let mut v509: u64;
	let mut v512: u64;
	let mut v515: u64;
	let mut v519: u32;
	let mut v544: u64;
	let mut v537: u64;
	let mut v538: u64;
	let mut v539: u64;
	let mut v540: u64;
	let mut v542: u64;
	let mut v546: u64;
	let mut v548: u32;
	let mut v551: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v46 = 0i64;
		v50 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v51 = a0.wrapping_add(248u64);
		v52 = (((v51 as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v52.wrapping_add(((v54 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v52.wrapping_add(((v54.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v74 = (0u32 < v56);
		if v74 {
			v76 = 0u32;
			'l3: loop {
				v86 = 0u32;
				'l5: loop {
					'b16: {
						v87 = (fp as u64).wrapping_add(12800);
						i19111c1204846a3b(cx, fp.wrapping_add(57856), v9[0], v9[1], v51, v76, v86);
						v89 = (fp as u64).wrapping_add(62976);
						core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
						v91 = (fp as u64).wrapping_add(57856);
						core::ptr::copy((v51 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
						v93 = (fp as u64).wrapping_add(57904);
						v94 = (((v93 as u64)) as *const u32).read_unaligned();
						i168f7150e3436946(cx, fp.wrapping_add(57856), v9[0], v9[1], a0, v87, v94.wrapping_add(2u32.wrapping_mul(v76).wrapping_add(v86).wrapping_mul(128u32)));
						v100 = any(&v9);
						if v100 {
							v102 = v86.wrapping_add(1u32);
							if v100 {
								if ((v102 < 2u32)) {
									v86 = v102;
									continue 'l5;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					if v100 {
						v110 = v76.wrapping_add(1u32);
						if v100 {
							if ((v110 < v56)) {
								v76 = v110;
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
			}
		} else {
			break 'b4;
		}
	}
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v58 == 2u32)) {
		v118 = v80.wrapping_add(8u32);
		v121 = (((v118 & ((!3u32)))) as i64);
		v124 = (((a1.wrapping_add(((v118 as u64))) as u64)) as *const i32).read_unaligned();
		v128 = (v121.wrapping_add((((v124 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v60)) {
			(v154, v155) = (0u32, v18);
			'l17: loop {
				'b33: {
					v158 = v128.wrapping_add(v154.wrapping_mul(24u32)).wrapping_add(16u32);
					v161 = (((v158 & ((!7u32)))) as i64);
					v164 = (((a1.wrapping_add(((v158 as u64))) as u64)) as *const i32).read_unaligned();
					v168 = (v161.wrapping_add((((v164 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v62)) {
						(v173, v174) = (0u32, v155);
						'l32: loop {
							'b52: {
								v176 = v168.wrapping_add(v173.wrapping_mul(64u32));
								v177 = (fp as u64).wrapping_add(57856);
								core::ptr::copy((v51 as u64) as *const u8, (v177 as u64) as *mut u8, 104);
								v179 = (fp as u64).wrapping_add(57896);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v181 = (fp as u64).wrapping_add(57952);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v188 = v180.wrapping_add(v154.wrapping_mul(v182).wrapping_add(v173).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v189 = (fp as u64).wrapping_add(68352);
								id0776b9de6be61e1(cx, fp.wrapping_add(73216), v9[0], v9[1], v52, v188);
								v191 = (fp as u64).wrapping_add(76800);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 88);
								v193 = (fp as u64).wrapping_add(60416);
								i5c994cf5b514492b(cx, fp.wrapping_add(73216), v9[0], v9[1], v189, 4294967295u32);
								v195 = (fp as u64).wrapping_add(88576);
								core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 248);
								v197 = (fp as u64).wrapping_add(58368);
								if814e95385c55f29(cx, fp.wrapping_add(73216), v9[0], v9[1], v193);
								v199 = (fp as u64).wrapping_add(86016);
								core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v201 = (fp as u64).wrapping_add(71168);
								core::ptr::copy((v197 as u64) as *const u8, (v201 as u64) as *mut u8, 64);
								v203 = (fp as u64).wrapping_add(13568);
								core::ptr::copy((v201 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = i7d5f79d067ea55f5(cx, fp.wrapping_add(57856), v9[0], v9[1], a1, v51, v176, v203, 0u32, v154, 0u32, v173, a2);
								if ((!v205)) {
									v214 = orr_r(v174, v9);
									v217 = v214;
									break 'b52;
								} else {
									v217 = v174;
									break 'b52;
								}
							}
							v218 = bic_r(v9, v217);
							v219 = any(&v218);
							if v219 {
								v221 = v173.wrapping_add(1u32);
								if v219 {
									if ((v221 < v62)) {
										(v173, v174) = (v221, v217);
										continue 'l32;
									} else {
										v208 = v217;
										break 'b33;
									}
								} else {
									v208 = v217;
									break 'b33;
								}
							} else {
								v208 = v217;
								break 'b33;
							}
						}
					} else {
						v208 = v155;
						break 'b33;
					}
				}
				v209 = bic_r(v9, v208);
				v210 = any(&v209);
				if v210 {
					v229 = v154.wrapping_add(1u32);
					if v210 {
						if ((v229 < v60)) {
							(v154, v155) = (v229, v208);
							continue 'l17;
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
	} else {
		'b19: {
			v131 = v80.wrapping_add(32u32);
			v132 = (!7u32);
			v134 = (((v131 & v132)) as i64);
			v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
			v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v142 = v80.wrapping_add(40u32);
			v144 = (((v142 & v132)) as i64);
			v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
			v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v60)) {
				(v237, v238, v239, v240, v241, v242) = (v9, 0u32, splat(v36 as u32), v18, splat64(v46 as u64), splat64(v46 as u64));
				'l18: loop {
					'b49: {
						v244 = v141.wrapping_add(v238.wrapping_mul(136u32));
						if ((v58 == 3u32)) {
							'b46: {
								v260 = v56.wrapping_add(v238);
								v261 = (fp as u64).wrapping_add(13824);
								v262 = (fp as u64).wrapping_add(57856);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v262 as u64) as *mut u8, 104); }
								v264 = (fp as u64).wrapping_add(57896);
								v265 = (((base_on(&v237, (v264 as u64)) as u64)) as *const u32).read_unaligned();
								v266 = (fp as u64).wrapping_add(57952);
								v267 = (((base_on(&v237, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v273 = v265.wrapping_add(v238.wrapping_mul(v267).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v274 = (fp as u64).wrapping_add(17920);
								id0776b9de6be61e1(cx, fp.wrapping_add(57856), v237[0], v237[1], v52, v273);
								v276 = (fp as u64).wrapping_add(61440);
								if any(&v237) { core::ptr::copy((v276 as u64) as *const u8, (v274 as u64) as *mut u8, 88); }
								v278 = v60.wrapping_add(v260);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v262 as u64) as *mut u8, 104); }
								v280 = (((base_on(&v237, (v264 as u64)) as u64)) as *const u32).read_unaligned();
								v281 = (((base_on(&v237, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v291 = (((base_on(&v237, (v52.wrapping_add(((v280.wrapping_add(v278.wrapping_mul(v281).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v292 = (fp as u64).wrapping_add(15872);
								ibde38c30b1bccb6b(cx, fp.wrapping_add(57856), v237[0], v237[1], v274, v291);
								v294 = (fp as u64).wrapping_add(81408);
								if any(&v237) { core::ptr::copy((v294 as u64) as *const u8, (v292 as u64) as *mut u8, 64); }
								if any(&v237) { core::ptr::copy((v292 as u64) as *const u8, (v261 as u64) as *mut u8, 64); }
								v298 = (((base_on(&v237, (v292.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v299 = bsl_r(v237, splat(v298 as u32), v239);
								v300 = v244.wrapping_add(8u32);
								v301 = v298;
								v302 = (v301 == 5u32);
								if v302 {
									v308 = 2u32;
									break 'b46;
								} else {
									v308 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v302 {
									v312 = v260;
									break 'b67;
								} else {
									v312 = 0u32;
									break 'b67;
								}
							}
							v313 = i7d5f79d067ea55f5(cx, fp.wrapping_add(57856), v237[0], v237[1], a1, v51, v300, v261, v308, v238, v312, 0u32, a2);
							if ((!v313)) {
								v316 = orr_r(v240, v237);
								(v253, v254, v255, v256) = (v316, v299, v241, v242);
								break 'b49;
							} else {
								(v253, v254, v255, v256) = (v240, v299, v241, v242);
								break 'b49;
							}
						} else {
							v304 = any(&v237);
							if v304 {
								'b59: {
									v319 = (fp as u64).wrapping_add(13568);
									v320 = (fp as u64).wrapping_add(57856);
									core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v322 = (fp as u64).wrapping_add(57896);
									v323 = (((v322 as u64)) as *const u32).read_unaligned();
									v324 = (fp as u64).wrapping_add(57952);
									v325 = (((v324 as u64)) as *const u32).read_unaligned();
									v331 = v323.wrapping_add(v238.wrapping_mul(v325).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v332 = (fp as u64).wrapping_add(68352);
									id0776b9de6be61e1(cx, fp.wrapping_add(73216), v237[0], v237[1], v52, v331);
									v334 = (fp as u64).wrapping_add(76800);
									core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
									v336 = (fp as u64).wrapping_add(60416);
									i5c994cf5b514492b(cx, fp.wrapping_add(73216), v237[0], v237[1], v332, 4294967295u32);
									v338 = (fp as u64).wrapping_add(88576);
									core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
									v340 = (fp as u64).wrapping_add(58368);
									if814e95385c55f29(cx, fp.wrapping_add(73216), v237[0], v237[1], v336);
									v342 = (fp as u64).wrapping_add(86016);
									core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
									v344 = (fp as u64).wrapping_add(71168);
									core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
									v346 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v344 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
									core::ptr::copy((v346 as u64) as *const u8, (v319 as u64) as *mut u8, 64);
									v349 = (fp as u64).wrapping_add(17664);
									core::ptr::copy((v319 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
									v351 = (fp as u64).wrapping_add(19712);
									core::ptr::copy((v319 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
									core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v354 = (((v322 as u64)) as *const u32).read_unaligned();
									v355 = (((v324 as u64)) as *const u32).read_unaligned();
									v361 = v354.wrapping_add(v238.wrapping_mul(v355).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v362 = (fp as u64).wrapping_add(25600);
									id0776b9de6be61e1(cx, fp.wrapping_add(57856), v237[0], v237[1], v52, v361);
									v364 = (fp as u64).wrapping_add(61440);
									core::ptr::copy((v364 as u64) as *const u8, (v362 as u64) as *mut u8, 88);
									v367 = (((v362.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v369 = (((v362.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v370 = bsl_w(v237, splat64(v367 as u64), v241);
									v371 = bsl_w(v237, splat64(v369 as u64), v242);
									v372 = iaaddf0f87b8de2b2(cx, fp.wrapping_add(57856), v237[0], v237[1], v50, v60, v238);
									if ((v64 > 16u32)) {
										v377 = (words2(ge64s(v371, v370))[first(&v237) & 7] != 0);
										if v377 {
											v380 = v371;
											v384 = (words2(ge64(sub64(v380, v370), splat64(262144u64 as u64)))[first(&v237) & 7] != 0);
											if v384 {
												'b91: {
													v387 = (fp as u64).wrapping_add(29184);
													core::ptr::write_bytes((v387 as u64) as *mut u8, 0, 12);
													(((v387 as u64)) as *mut u32).write_unaligned(1u32);
													v390 = (fp as u64).wrapping_add(29188);
													(((v390 as u64)) as *mut u32).write_unaligned(3u32);
													v392 = (fp as u64).wrapping_add(29192);
													(((v392 as u64)) as *mut u32).write_unaligned(4u32);
													v394 = (fp as u64).wrapping_add(29696);
													core::ptr::write_bytes((v394 as u64) as *mut u8, 0, 12);
													(((v394 as u64)) as *mut u32).write_unaligned(3u32);
													v397 = (fp as u64).wrapping_add(29700);
													(((v397 as u64)) as *mut u32).write_unaligned(4u32);
													v399 = (fp as u64).wrapping_add(29704);
													(((v399 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v402 = (((v322 as u64)) as *const u32).read_unaligned();
													v403 = (((v324 as u64)) as *const u32).read_unaligned();
													v409 = v402.wrapping_add(v238.wrapping_mul(v403).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v410 = (fp as u64).wrapping_add(40448);
													i1b4d89a63bb5dfa0(cx, fp.wrapping_add(57856), v237[0], v237[1], a0, v238, 0u32, v64, v409);
													v412 = (fp as u64).wrapping_add(80896);
													core::ptr::copy((v412 as u64) as *const u8, (v410 as u64) as *mut u8, 88);
													v414 = (fp as u64).wrapping_add(32512);
													i5c994cf5b514492b(cx, fp.wrapping_add(57856), v237[0], v237[1], v410, 4294967295u32);
													v416 = (fp as u64).wrapping_add(73216);
													core::ptr::copy((v416 as u64) as *const u8, (v414 as u64) as *mut u8, 248);
													v418 = (fp as u64).wrapping_add(30464);
													if814e95385c55f29(cx, fp.wrapping_add(57856), v237[0], v237[1], v414);
													v420 = (fp as u64).wrapping_add(70656);
													core::ptr::copy((v420 as u64) as *const u8, (v418 as u64) as *mut u8, 64);
													v422 = (fp as u64).wrapping_add(57856);
													core::ptr::copy((v418 as u64) as *const u8, (v422 as u64) as *mut u8, 64);
													v424 = (((v422 as u64)) as *const u32).read_unaligned();
													if ((v424 == 0u32)) {
														v443 = 0u64;
														break 'b91;
													} else {
														v436 = (fp as u64).wrapping_add(57904);
														v437 = (((v436 as u64)) as *const u64).read_unaligned();
														v438 = (fp as u64).wrapping_add(57912);
														v439 = (((v438 as u64)) as *const u64).read_unaligned();
														v441 = 8u64.wrapping_mul(v437.wrapping_add(v439));
														v443 = v441;
														break 'b91;
													}
												}
												'b105: {
													v444 = v443.wrapping_add(128u64);
													v445 = (v372 != 0u32);
													if v445 {
														v447 = ib01e37e23d4fb88f(cx, fp.wrapping_add(57856), v237[0], v237[1], a0, v238, v64);
														v448 = bsl_r(v237, splat(if v447 { u32::MAX } else { 0 }), splat(if v445 { u32::MAX } else { 0 }));
														v451 = v448;
														break 'b105;
													} else {
														v451 = splat(if v445 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v304 {
														(v453, v454, v455, v456) = (v237, 0u32, splat64(v444 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v457 = (v454 > 0u32);
																if v457 {
																	v466 = bsl_r(v453, splat(if ((v372 == 0u32)) { u32::MAX } else { 0 }), splat(if v457 { u32::MAX } else { 0 }));
																	v469 = v466;
																	break 'b118;
																} else {
																	v469 = splat(if v457 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v470 = v469;
																v471 = bic_r(v453, v470);
																v472 = (v454 == 1u32);
																if v472 {
																	v475 = bsl_r(v471, splat(if ((v372 != 2u32)) { u32::MAX } else { 0 }), splat(if v472 { u32::MAX } else { 0 }));
																	v478 = v475;
																	break 'b125;
																} else {
																	v478 = splat(if v472 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v481 = orr_r(v469, and_r(v478, v451));
																v482 = and_r(v453, v481);
																v483 = bic_r(v453, v482);
																v484 = bic_r(v483, v240);
																v485 = any(&v484);
																if v485 {
																	'b136: {
																		v488 = ((v454 as u64)).wrapping_mul(4u64);
																		v490 = (((v387.wrapping_add(v488) as u64)) as *const u32).read_unaligned();
																		if v485 {
																			v529 = v394.wrapping_add(v488);
																			v530 = (((v529 as u64)) as *const u32).read_unaligned();
																			if ((v490 < v530)) {
																				(v498, v499) = (v490, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																						v501 = (((v322 as u64)) as *const u32).read_unaligned();
																						v502 = (((v324 as u64)) as *const u32).read_unaligned();
																						v508 = v501.wrapping_add(v238.wrapping_mul(v502).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v498).wrapping_mul(128u32));
																						v509 = (fp as u64).wrapping_add(54272);
																						i1b4d89a63bb5dfa0(cx, fp.wrapping_add(57856), v484[0], v484[1], a0, v238, v498, v64, v508);
																						core::ptr::copy((v412 as u64) as *const u8, (v509 as u64) as *mut u8, 88);
																						v512 = (fp as u64).wrapping_add(46336);
																						i5c994cf5b514492b(cx, fp.wrapping_add(57856), v484[0], v484[1], v509, 4294967295u32);
																						core::ptr::copy((v416 as u64) as *const u8, (v512 as u64) as *mut u8, 248);
																						v515 = (fp as u64).wrapping_add(44288);
																						if814e95385c55f29(cx, fp.wrapping_add(57856), v484[0], v484[1], v512);
																						core::ptr::copy((v420 as u64) as *const u8, (v515 as u64) as *mut u8, 64);
																						core::ptr::copy((v515 as u64) as *const u8, (v422 as u64) as *mut u8, 64);
																						v519 = (((v422 as u64)) as *const u32).read_unaligned();
																						if ((v519 == 0u32)) {
																							v544 = 0u64;
																							break 'b146;
																						} else {
																							v537 = (fp as u64).wrapping_add(57904);
																							v538 = (((v537 as u64)) as *const u64).read_unaligned();
																							v539 = (fp as u64).wrapping_add(57912);
																							v540 = (((v539 as u64)) as *const u64).read_unaligned();
																							v542 = 8u64.wrapping_mul(v538.wrapping_add(v540));
																							v544 = v542;
																							break 'b146;
																						}
																					}
																					v546 = v499.wrapping_add(v544.wrapping_add(128u64));
																					if v485 {
																						v548 = v498.wrapping_add(1u32);
																						if v485 {
																							v551 = (((v529 as u64)) as *const u32).read_unaligned();
																							if ((v548 < v551)) {
																								(v498, v499) = (v548, v546);
																								continue 'l139;
																							} else {
																								v522 = v546;
																								break 'b136;
																							}
																						} else {
																							v522 = v546;
																							break 'b136;
																						}
																					} else {
																						v522 = v546;
																						break 'b136;
																					}
																				}
																			} else {
																				v522 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v522 = 0u64;
																			break 'b136;
																		}
																	}
																	v524 = lt64(splat64(v522 as u64), v455);
																	v525 = and_r(v484, v524);
																	v526 = bsl_w(v525, splat64(v522 as u64), v455);
																	v527 = bsl_r(v525, splat(v454 as u32), v456);
																	(v493, v494) = (v526, v527);
																	break 'b133;
																} else {
																	(v493, v494) = (v455, v456);
																	break 'b133;
																}
															}
															v495 = bic_r(v453, v240);
															v496 = any(&v495);
															if v496 {
																v557 = v454.wrapping_add(1u32);
																if v496 {
																	if ((v557 < 3u32)) {
																		(v453, v454, v455, v456) = (v495, v557, v493, v494);
																		continue 'l112;
																	} else {
																		v459 = v494;
																		break 'b113;
																	}
																} else {
																	v459 = v494;
																	break 'b113;
																}
															} else {
																v459 = v494;
																break 'b113;
															}
														}
													} else {
														v459 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v460 = bic_r(v237, v240);
												v461 = any(&v460);
												if v461 {
													core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v566 = (((v322 as u64)) as *const u32).read_unaligned();
													v567 = (((v324 as u64)) as *const u32).read_unaligned();
													v577 = (((v52.wrapping_add(((v566.wrapping_add(v238.wrapping_mul(v567).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v578 = (v577 != 0u32);
													v579 = clt_r(v459, splat(3u32 as u32));
													v580 = ceq_r(v459, splat(1u32 as u32));
													v586 = and_r(v579, ceq_r(and_r(and_r(v580, splat(if ((v372 != 2u32)) { u32::MAX } else { 0 })), splat(if v578 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v587 = and_r(v460, v586);
													v588 = any(&v587);
													if v588 {
														'b126: {
															v591 = (fp as u64).wrapping_add(43776);
															v594 = add64(splat64(v387 as u64), mul64(cat_w(v459, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v595 = ld_u32((0u64.wrapping_add((v387 as u64))) as *const u8, ix_on(v587, v459), 4);
															core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
															v597 = (((v322 as u64)) as *const u32).read_unaligned();
															v598 = (((v324 as u64)) as *const u32).read_unaligned();
															v605 = (words2(add_r(splat(v597 as u32), mul_r(add_r(splat(v238.wrapping_mul(v598).wrapping_add(0u32).wrapping_mul(6u32) as u32), v595), splat(128u32 as u32))))[first(&v587) & 7] as u32);
															id0776b9de6be61e1(cx, fp.wrapping_add(73216), v587[0], v587[1], v52, v605);
															core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
															i5c994cf5b514492b(cx, fp.wrapping_add(73216), v587[0], v587[1], v332, 4294967295u32);
															core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
															if814e95385c55f29(cx, fp.wrapping_add(73216), v587[0], v587[1], v336);
															core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
															core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
															v613 = (fp as u64).wrapping_add(45824);
															core::ptr::copy((v344 as u64) as *const u8, (v613 as u64) as *mut u8, 64);
															core::ptr::copy((v613 as u64) as *const u8, (v591 as u64) as *mut u8, 64);
															v616 = (fp as u64).wrapping_add(47872);
															v617 = v580;
															v618 = bic_r(v587, v617);
															v619 = any(&v618);
															if v619 {
																v622 = ld_u32((0u64.wrapping_add((v387 as u64))) as *const u8, ix_on(v618, v459), 4);
																v623 = add_r(v622, splat(1u32 as u32));
																core::ptr::copy((v51 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																v625 = (((v322 as u64)) as *const u32).read_unaligned();
																v626 = (((v324 as u64)) as *const u32).read_unaligned();
																v633 = (words2(add_r(splat(v625 as u32), mul_r(add_r(splat(v238.wrapping_mul(v626).wrapping_add(0u32).wrapping_mul(6u32) as u32), v623), splat(128u32 as u32))))[first(&v618) & 7] as u32);
																id0776b9de6be61e1(cx, fp.wrapping_add(73216), v618[0], v618[1], v52, v633);
																core::ptr::copy((v334 as u64) as *const u8, (v332 as u64) as *mut u8, 88);
																i5c994cf5b514492b(cx, fp.wrapping_add(73216), v618[0], v618[1], v332, 4294967295u32);
																core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 248);
																if814e95385c55f29(cx, fp.wrapping_add(73216), v618[0], v618[1], v336);
																core::ptr::copy((v342 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
																core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
																v641 = (fp as u64).wrapping_add(49920);
																core::ptr::copy((v344 as u64) as *const u8, (v641 as u64) as *mut u8, 64);
																v643 = bsl_w(v618, splat64(v641 as u64), splat64(v591 as u64));
																v646 = v643;
																break 'b126;
															} else {
																v646 = splat64(v591 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v646); core::ptr::copy(f[first(&v587) & 7] as *const u8, (v616 as u64) as *mut u8, 64); }
														v649 = (words2(cne_r(v459, splat(1u32 as u32)))[first(&v587) & 7] != 0);
														v650 = ia93eaad00d007efa(cx, fp.wrapping_add(57856), v587[0], v587[1], v591, v616, v649);
														v651 = ia93eaad00d007efa(cx, fp.wrapping_add(57856), v587[0], v587[1], v319, v319, false);
														if ((v650 < v651)) {
															core::ptr::copy((v591 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
															core::ptr::copy((v616 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
															v657 = (words2(bsl_r(v618, splat(18u32 as u32), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v658 = bsl_r(v587, splat(v657 as u32), splat(0u32 as u32));
															v660 = ceq_r(v459, splat(0u32 as u32));
															v661 = bic_r(v587, v660);
															v663 = (words2(bsl_r(v661, splat(1u32 as u32), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v664 = bsl_r(v587, splat(v663 as u32), splat(0u32 as u32));
															v665 = ld_u32((0u64.wrapping_add((v387 as u64))) as *const u8, ix_on(v587, v459), 4);
															v666 = bsl_r(v587, v665, splat(0u32 as u32));
															v667 = ld_u32(base_on(&v618, 0u64.wrapping_add((v387 as u64))), ix_on(v618, v459), 4);
															v670 = (words2(bsl_r(v618, add_r(v667, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v587) & 7] as u32);
															v671 = bsl_r(v587, splat(v670 as u32), splat(0u32 as u32));
															(v428, v429, v430, v431, v432) = (v460, v658, v664, v666, v671);
															break 'b59;
														} else {
															(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v428, v429, v430, v431, v432) = (v460, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v428, v429, v430, v431, v432) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v433 = any(&v428);
								if v433 {
									(((a1.wrapping_add(((v244.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v429)[last(&v428)] as u32));
									(((a1.wrapping_add(((v244.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v430)[last(&v428)] as u32));
									v682 = v244.wrapping_add(8u32);
									v683 = (words2(v431)[first(&v428) & 7] as u32);
									v684 = i4fe55886875024eb(cx, fp.wrapping_add(57856), v428[0], v428[1], a1, v51, v682, v349, 0u32, v238, v683, 0u32, a2);
									v686 = ceq_r(v684, R([vdupq_n_u32(0); 2]));
									v687 = and_r(v428, v686);
									v688 = orr_r(v240, v687);
									v689 = bic_r(v428, v688);
									v690 = any(&v689);
									if v690 {
										'b100: {
											v693 = cne_r(v429, splat(0u32 as u32));
											v694 = v693;
											v695 = and_r(v689, v694);
											v696 = any(&v695);
											if v696 {
												v699 = v244.wrapping_add(72u32);
												v700 = (words2(v432)[first(&v695) & 7] as u32);
												v701 = i4fe55886875024eb(cx, fp.wrapping_add(57856), v695[0], v695[1], a1, v51, v699, v351, 0u32, v238, v700, 0u32, a2);
												v703 = bsl_r(v695, ceq_r(v701, R([vdupq_n_u32(0); 2])), v693);
												v706 = v703;
												break 'b100;
											} else {
												v706 = v693;
												break 'b100;
											}
										}
										v707 = v706;
										v708 = and_r(v689, v707);
										v709 = orr_r(v688, v708);
										(v253, v254, v255, v256) = (v709, v239, v370, v371);
										break 'b49;
									} else {
										(v253, v254, v255, v256) = (v688, v239, v370, v371);
										break 'b49;
									}
								} else {
									(v253, v254, v255, v256) = (v240, v239, v370, v371);
									break 'b49;
								}
							} else {
								(v253, v254, v255, v256) = (v240, v239, v241, v242);
								break 'b49;
							}
						}
					}
					v257 = bic_r(v237, v253);
					v258 = any(&v257);
					if v258 {
						v711 = v238.wrapping_add(1u32);
						if v258 {
							if ((v711 < v60)) {
								(v237, v238, v239, v240, v241, v242) = (v257, v711, v254, v253, v255, v256);
								continue 'l18;
							} else {
								v247 = v253;
								break 'b19;
							}
						} else {
							v247 = v253;
							break 'b19;
						}
					} else {
						v247 = v253;
						break 'b19;
					}
				}
			} else {
				v247 = v18;
				break 'b19;
			}
		}
		v248 = bic_r(v9, v247);
		v249 = any(&v248);
		if v249 {
			if v249 {
				if v74 {
					(v721, v722, v723) = (v248, 0u32, v247);
					'l62: loop {
						'b86: {
							v725 = v151.wrapping_add(v722.wrapping_mul(200u32));
							v726 = v725.wrapping_add(8u32);
							v727 = (fp as u64).wrapping_add(57856);
							if any(&v721) { core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104); }
							v729 = (fp as u64).wrapping_add(57904);
							v730 = (((base_on(&v721, (v729 as u64)) as u64)) as *const u32).read_unaligned();
							v731 = 2u32.wrapping_mul(v722);
							v734 = v730.wrapping_add(v731.wrapping_add(0u32).wrapping_mul(128u32));
							v735 = (fp as u64).wrapping_add(68352);
							id0776b9de6be61e1(cx, fp.wrapping_add(73216), v721[0], v721[1], v52, v734);
							v737 = (fp as u64).wrapping_add(76800);
							if any(&v721) { core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88); }
							v739 = (fp as u64).wrapping_add(60416);
							i5c994cf5b514492b(cx, fp.wrapping_add(73216), v721[0], v721[1], v735, 4294967295u32);
							v741 = (fp as u64).wrapping_add(88576);
							if any(&v721) { core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248); }
							v743 = (fp as u64).wrapping_add(58368);
							if814e95385c55f29(cx, fp.wrapping_add(73216), v721[0], v721[1], v739);
							v745 = (fp as u64).wrapping_add(86016);
							if any(&v721) { core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64); }
							v747 = (fp as u64).wrapping_add(71168);
							if any(&v721) { core::ptr::copy((v743 as u64) as *const u8, (v747 as u64) as *mut u8, 64); }
							v749 = (fp as u64).wrapping_add(13568);
							if any(&v721) { core::ptr::copy((v747 as u64) as *const u8, (v749 as u64) as *mut u8, 64); }
							v751 = i7d5f79d067ea55f5(cx, fp.wrapping_add(57856), v721[0], v721[1], a1, v51, v726, v749, 1u32, v722, 0u32, 0u32, a2);
							if ((!v751)) {
								v758 = orr_r(v723, v721);
								v762 = v758;
								break 'b86;
							} else {
								v760 = any(&v721);
								if v760 {
									v766 = v725.wrapping_add(72u32);
									core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104);
									v768 = (((v729 as u64)) as *const u32).read_unaligned();
									id0776b9de6be61e1(cx, fp.wrapping_add(73216), v721[0], v721[1], v52, v768.wrapping_add(v731.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88);
									i5c994cf5b514492b(cx, fp.wrapping_add(73216), v721[0], v721[1], v735, 4294967295u32);
									core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248);
									if814e95385c55f29(cx, fp.wrapping_add(73216), v721[0], v721[1], v739);
									core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
									core::ptr::copy((v743 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
									v779 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v747 as u64) as *const u8, (v779 as u64) as *mut u8, 64);
									v781 = i7d5f79d067ea55f5(cx, fp.wrapping_add(57856), v721[0], v721[1], a1, v51, v766, v779, 1u32, v722, 1u32, 0u32, a2);
									if ((!v781)) {
										v785 = orr_r(v723, v721);
										v762 = v785;
										break 'b86;
									} else {
										if v760 {
											v788 = v725.wrapping_add(136u32);
											v790 = v60.wrapping_add(v66).wrapping_add(v722);
											core::ptr::copy((v51 as u64) as *const u8, (v727 as u64) as *mut u8, 104);
											v792 = (fp as u64).wrapping_add(57896);
											v793 = (((v792 as u64)) as *const u32).read_unaligned();
											v794 = (fp as u64).wrapping_add(57952);
											v795 = (((v794 as u64)) as *const u32).read_unaligned();
											id0776b9de6be61e1(cx, fp.wrapping_add(73216), v721[0], v721[1], v52, v793.wrapping_add(v790.wrapping_mul(v795).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v737 as u64) as *const u8, (v735 as u64) as *mut u8, 88);
											i5c994cf5b514492b(cx, fp.wrapping_add(73216), v721[0], v721[1], v735, 4294967295u32);
											core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 248);
											if814e95385c55f29(cx, fp.wrapping_add(73216), v721[0], v721[1], v739);
											core::ptr::copy((v745 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
											core::ptr::copy((v743 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
											v809 = (fp as u64).wrapping_add(17664);
											core::ptr::copy((v747 as u64) as *const u8, (v809 as u64) as *mut u8, 64);
											v811 = i7d5f79d067ea55f5(cx, fp.wrapping_add(57856), v721[0], v721[1], a1, v51, v788, v809, 0u32, v790, 0u32, 0u32, a2);
											if ((!v811)) {
												v815 = orr_r(v723, v721);
												v762 = v815;
												break 'b86;
											} else {
												v762 = v723;
												break 'b86;
											}
										} else {
											v762 = v723;
											break 'b86;
										}
									}
								} else {
									v762 = v723;
									break 'b86;
								}
							}
						}
						v763 = bic_r(v721, v762);
						v764 = any(&v763);
						if v764 {
							v818 = v722.wrapping_add(1u32);
							if v764 {
								if ((v818 < v56)) {
									(v721, v722, v723) = (v763, v818, v762);
									continue 'l62;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `house_header_inner`, called.
pub(super) unsafe extern "C" fn i638e03b73115a2b8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v36: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: bool;
	let mut v124: bool;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: R<2>;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v142: u32;
	let mut v143: u64;
	let mut v147: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v158: u32;
	let mut v159: u64;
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
	let mut v284: u32;
	let mut v285: u64;
	let mut v287: u64;
	v36 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v36[0], v36[1]);
	v90 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v94 = (((v88.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v95 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v36[0], v36[1], a27);
	if ((v95 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v99 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v36[0], v36[1], v95);
			v103 = a1.wrapping_add((((v95.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v106 = a2.wrapping_add(((v95.wrapping_mul(v85) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = a4.wrapping_add(v112);
			v114 = a5.wrapping_add(v112);
			v116 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v117 = (v116 != 0u32);
			if v117 {
				v124 = v117;
				break 'b5;
			} else {
				v121 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v122 = (v121 != 0u32);
				v124 = v122;
				break 'b5;
			}
		}
		if v124 {
			return ;
		} else {
			v129 = add_r(splat(a27.wrapping_sub(v99).wrapping_mul(8u32) as u32), a28);
			v134 = (((v113.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v136 = cge_r(v129, splat(v134 as u32));
			v137 = and_r(v36, v136);
			v138 = bic_r(v36, v137);
			v139 = any(&v138);
			if v139 {
				v142 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v142);
				i4cb43fe64da248f5(cx, fp.wrapping_add(20480), v138[0], v138[1], v143, v106.wrapping_add(16u64), 16u32);
				v147 = (((v106.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
				if ((((v147.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v153 = v103.wrapping_add(8u64);
					v154 = (((v153 as u64)) as *const u32).read_unaligned();
					v155 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v154);
					(((v155.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
					v158 = (((v153 as u64)) as *const u32).read_unaligned();
					v159 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v158);
					(((v159.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v162 = (((v153 as u64)) as *const u32).read_unaligned();
					v163 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v162);
					(((v163.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v166 = (((v153 as u64)) as *const u32).read_unaligned();
					v167 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v166);
					(((v167.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v170 = (((v153 as u64)) as *const u32).read_unaligned();
					v171 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v170);
					(((v171.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v174 = (((v153 as u64)) as *const u32).read_unaligned();
					v175 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v174);
					(((v175.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v178 = (((v153 as u64)) as *const u32).read_unaligned();
					v179 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v178);
					(((v179.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v182 = (((v153 as u64)) as *const u32).read_unaligned();
					v183 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v182);
					(((v183.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v186 = (((v153 as u64)) as *const u32).read_unaligned();
					v187 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v186);
					(((v187.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
					v190 = (((v153 as u64)) as *const u32).read_unaligned();
					v191 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v190);
					(((v191.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
					v194 = (((v153 as u64)) as *const u32).read_unaligned();
					v195 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v194);
					(((v195.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v198 = (((v153 as u64)) as *const u32).read_unaligned();
					v199 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v198);
					(((v199.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v202 = (((v153 as u64)) as *const u32).read_unaligned();
					v203 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v202);
					(((v203.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v206 = (((v153 as u64)) as *const u32).read_unaligned();
					v207 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v206);
					(((v207.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
					v210 = (((v153 as u64)) as *const u32).read_unaligned();
					v211 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v210);
					(((v211.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v214 = (((v153 as u64)) as *const u32).read_unaligned();
					v215 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v214);
					(((v215.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v218 = (((v153 as u64)) as *const u32).read_unaligned();
					v219 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v218);
					(((v219.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v222 = (((v153 as u64)) as *const u32).read_unaligned();
					v223 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v222);
					(((v223.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v226 = (((v153 as u64)) as *const u32).read_unaligned();
					v227 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v226);
					(((v227.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v230 = (((v153 as u64)) as *const u32).read_unaligned();
					v231 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v230);
					(((v231.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v234 = (((v153 as u64)) as *const u32).read_unaligned();
					v235 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v234);
					(((v235.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v238 = (((v153 as u64)) as *const u32).read_unaligned();
					v239 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v238);
					(((v239.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v242 = (((v153 as u64)) as *const u32).read_unaligned();
					v243 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v242);
					(((v243.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v246 = (((v153 as u64)) as *const u32).read_unaligned();
					v247 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v246);
					(((v247.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v250 = (((v153 as u64)) as *const u32).read_unaligned();
					v251 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v250);
					(((v251.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v254 = (((v153 as u64)) as *const u32).read_unaligned();
					v255 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v254);
					(((v255.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v258 = (((v153 as u64)) as *const u32).read_unaligned();
					v259 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v258);
					(((v259.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v262 = (((v153 as u64)) as *const u32).read_unaligned();
					v263 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v262);
					(((v263.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v266 = (((v153 as u64)) as *const u32).read_unaligned();
					v267 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v266);
					(((v267.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v270 = (((v153 as u64)) as *const u32).read_unaligned();
					v271 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v270);
					(((v271.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v274 = (((v153 as u64)) as *const u32).read_unaligned();
					v275 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v274);
					(((v275.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v278 = (((v153 as u64)) as *const u32).read_unaligned();
					v279 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v278);
					(((v279.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v282 = (((v153 as u64)) as *const u32).read_unaligned();
					v283 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v138[0], v138[1], v87, v282);
					v284 = (((v153 as u64)) as *const u32).read_unaligned();
					v285 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v138[0], v138[1], v94, v284);
					v287 = (((v285.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20480), v138[0], v138[1], v283, v287);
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

/// `bloom_x`, called.
pub(super) unsafe extern "C" fn i63afc867738b5961(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v24: u32;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v52: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = a0.wrapping_add(24u64);
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18, v19) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v24 = (((base_on(&v15, (a0.wrapping_add(((64u32.wrapping_add(v16.wrapping_mul(16u32)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v25 = (v24 == 16u32);
					if v25 {
						v35 = bsl_r(v15, sub_r(v17, splat(1u32 as u32)), v17);
						v37 = bsl_r(v15, ceq_r(v17, splat(0u32 as u32)), splat(if v25 { u32::MAX } else { 0 }));
						(v40, v41) = (v37, v35);
						break 'b7;
					} else {
						(v40, v41) = (splat(if v25 { u32::MAX } else { 0 }), v17);
						break 'b7;
					}
				}
				v42 = v40;
				v43 = and_r(v15, v42);
				v44 = bsl_r(v43, splat(v16 as u32), v18);
				v45 = orr_r(v19, v43);
				v46 = bic_r(v15, v45);
				v47 = any(&v46);
				if v47 {
					v49 = v16.wrapping_add(1u32);
					if v47 {
						v52 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v49 < v52)) {
							(v15, v16, v17, v18, v19) = (v46, v49, v41, v44, v45);
							continue 'l3;
						} else {
							(v27, v28) = (v45, v44);
							break 'b4;
						}
					} else {
						(v27, v28) = (v45, v44);
						break 'b4;
					}
				} else {
					(v27, v28) = (v45, v44);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v5, splat(v8 as u32));
			break 'b4;
		}
	}
	v29 = bic_r(v1, v27);
	return bsl_r(v29, splat(4294967295u32 as u32), v28);
}

/// `merge_stats_items`'s chunk of every lane.
pub(super) unsafe fn i63b8b2da1e4dd592(cx: Cx) {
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
	ia1bfd71fdc68a422(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `phase_parts`, called.
pub(super) unsafe extern "C" fn i63c7d6fe86076000(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v63: R<4>;
	let mut v67: u32;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: u64;
	let mut v95: u64;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: u32;
	'b3: {
		v1 = k;
		v17 = fla((fp as u64).wrapping_add(13568), 4);
		v18 = (l64(a1)[first(&v1) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			if8d1f9fb1aa878a4(cx, fp.wrapping_add(16896), v1[0], v1[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1]);
			v25 = fla((fp as u64).wrapping_add(19968), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		} else {
			i06bb99b0ca6d4279(cx, fp.wrapping_add(16896), v1[0], v1[1], v18, a4[0], a4[1]);
			v29 = fla((fp as u64).wrapping_add(19968), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(19968), &v1, 24);
			break 'b3;
		}
	}
	v33 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	v35 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	v39 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	v41 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	v43 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	v44 = fla((fp as u64).wrapping_add(14336), 4);
	zrow((fp as u64).wrapping_add(14336), &v1, 48);
	v46 = ia9753d7f4c563c14(cx, fp.wrapping_add(16896), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v33[0], v33[1]);
	{ let v: R<4> = v46; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v48 = fla((fp as u64).wrapping_add(14592), 4);
	v49 = ic4e7c332f69038d1(cx, fp.wrapping_add(16896), v1[0], v1[1], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], v35[0], v35[1]);
	v50 = ic4e7c332f69038d1(cx, fp.wrapping_add(16896), v1[0], v1[1], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], v33[0], v33[1]);
	{ let v: R<4> = sub64(v49, v50); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v54 = fla((fp as u64).wrapping_add(14848), 4);
	{ let v: R<4> = cat_w(v39, R([vdupq_n_u32(0); 2])); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v57 = fla((fp as u64).wrapping_add(15104), 4);
	{ let v: R<4> = cat_w(v41, R([vdupq_n_u32(0); 2])); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v60 = fla((fp as u64).wrapping_add(15360), 4);
	{ let v: R<4> = cat_w(v37, R([vdupq_n_u32(0); 2])); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v63 = fla((fp as u64).wrapping_add(15616), 4);
	{ let v: R<4> = cat_w(v43, R([vdupq_n_u32(0); 2])); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
	v67 = 0u32;
	'l4: loop {
		v69 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v70 = lo::<2, 4>(v69);
		v72 = ((v67 as u64)).wrapping_mul(8u64);
		v95 = v72.wrapping_shl(5u64 as u32);
		v74 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v95 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v95 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		v75 = add_r(v70, splat(40u32 as u32));
		v77 = idc420d2073e9f552(cx, fp.wrapping_add(18944), v1[0], v1[1], a3[0], a3[1], a3[2], a3[3], v75[0], v75[1], a4[0], a4[1], v67, v74[0], v74[1], v74[2], v74[3]);
		v78 = any(&v1);
		if v78 {
			v80 = v67.wrapping_add(1u32);
			if v78 {
				if ((v80 < 6u32)) {
					v67 = v80;
					continue 'l4;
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

/// `ow_hash`, called.
pub(super) unsafe extern "C" fn i64118003fab7742c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<4>;
	let mut v13: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v15: R<4>;
	let mut v23: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v34: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v18 = clt_r(splat(v11 as u32), a3);
				v19 = and_r(v10, v18);
				v20 = any(&v19);
				if v20 {
					v23 = lda_u64(a0, v19);
					v27 = lda_u32(add64(a2, splat64((((v11 as u64)).wrapping_mul(4u64)) as u64)), v19);
					v28 = ieba1a41687b24289(cx, fp.wrapping_add(9728), v19[0], v19[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v27[0], v27[1]);
					v30 = i6a4c51a5461a99c6(cx, fp.wrapping_add(9728), v19[0], v19[1], v23[0], v23[1], v23[2], v23[3], 0u32, v12[0], v12[1], v12[2], v12[3], v28[0], v28[1], v28[2], v28[3]);
					v31 = bsl_w(v19, v30, v12);
					if v20 {
						v34 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v19, v34, v31);
						continue 'l1;
					} else {
						v15 = v31;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return v15;
	}
}

/// `fx_checked_here`, called.
pub(super) unsafe extern "C" fn i64a683c0bfef4bdd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ldg_u32_o(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

/// `k0_relation`, called.
pub(super) unsafe extern "C" fn i64aee9788e77e99f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64, a3: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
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
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = i29a97c5fe0967a2d(cx, fp.wrapping_add(2048), v0[0], v0[1], a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned(a1);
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
			v24 = i4b34ead0bec40856(cx, fp.wrapping_add(2048), v21[0], v21[1], a0, v10[0], v10[1]);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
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

/// `k0_pass_scan`'s chunk of every lane.
pub(super) unsafe fn i64db0df4fe9f763c(cx: Cx) {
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
	id5c70b86cf616e50(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

