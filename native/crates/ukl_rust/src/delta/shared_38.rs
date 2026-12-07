//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_open_items_inner`, called.
pub(super) unsafe extern "C" fn i7900dc12952f07fb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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

/// `wv_head_col`, called.
pub(super) unsafe extern "C" fn i793373c5e8884815(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v58: i64;
	let mut v88: i64;
	let mut v60: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v80: u64;
	let mut v81: i64;
	let mut v86: i64;
	'b3: {
		v2 = k;
		v23 = (((a5.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v24 = a6.wrapping_add(324u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a7).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		v43 = (((a1.wrapping_add(((v39.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v43 != 0u32)) {
			v46 = (fp as u64).wrapping_add(39168);
			iabb595b296e44915(cx, fp.wrapping_add(57856), v2[0], v2[1], a0, a1, a4, a6, a7, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v48 = (fp as u64).wrapping_add(77312);
			core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 288);
			v50 = (fp as u64).wrapping_add(48640);
			core::ptr::copy((v46 as u64) as *const u8, (v50 as u64) as *mut u8, 288);
			v52 = (fp as u64).wrapping_add(9472);
			core::ptr::copy((v50 as u64) as *const u8, (v52 as u64) as *mut u8, 288);
			v58 = i716e024c43ba9734(cx, fp.wrapping_add(30720), v2[0], v2[1], v52, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v88 = v58;
			break 'b3;
		} else {
			v60 = (((v24 as u64)) as *const u32).read_unaligned();
			v67 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v60.wrapping_mul(a7).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v68 = (fp as u64).wrapping_add(18944);
			v69 = (fp as u64).wrapping_add(24576);
			id46ab2ba3184e9b4(cx, fp.wrapping_add(30720), v2[0], v2[1], a0, a2, v67, a3, v23);
			v71 = (fp as u64).wrapping_add(48640);
			core::ptr::copy((v71 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
			core::ptr::copy((v69 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
			v80 = (((a2.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v67).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
			v81 = (v80 as i64);
			v86 = i14b942c1c40d1e8f(cx, fp.wrapping_add(30720), v2[0], v2[1], a1, v68, v81, a6, a7, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v88 = v86;
			break 'b3;
		}
	}
	return v88;
}

/// `clif_tape_first_child`, called.
pub(super) unsafe extern "C" fn i794c757c3b098875(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i1a4ba34c2290b1f4(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i2f335531848140ec(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `cache_is_key`, called.
pub(super) unsafe extern "C" fn i795130e9bf784594(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: u32;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v15);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v34, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v34, v35);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v63 = v33.wrapping_add(1u32);
								if v61 {
									if ((v63 < a3)) {
										(v33, v34, v35) = (v63, v58, v59);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v10, v15);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `square_map_inner`, called.
pub(super) unsafe extern "C" fn i795d17ffb53c56a6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v74: bool;
	let mut v81: bool;
	let mut v78: u32;
	let mut v79: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: R<4>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(21504), v10[0], v10[1]);
	v52 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(21504), v10[0], v10[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(21504), v10[0], v10[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v74 = (v73 != 0u32);
			if v74 {
				v81 = v74;
				break 'b5;
			} else {
				v78 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 0u32);
				v81 = v79;
				break 'b5;
			}
		}
		if v81 {
			return ;
		} else {
			v85 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v86 = add_r(splat(v85 as u32), a28);
			v91 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v86, splat(v91 as u32));
			v94 = and_r(v10, v93);
			v95 = bic_r(v10, v94);
			v96 = any(&v95);
			if v96 {
				v99 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v100 = ie1a04c412fb097b9(cx, fp.wrapping_add(21504), v95[0], v95[1], v49, v99);
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = ie1a04c412fb097b9(cx, fp.wrapping_add(21504), v95[0], v95[1], v49, v102);
				v105 = (((v100.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v106 = v103.wrapping_add(320u64);
				(((v106 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v105)));
				(((v103.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v105);
				v112 = v100.wrapping_add(336u64);
				v114 = mul64(cat_w(v86, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
				v116 = ld_u64((0u64.wrapping_add((v112 as u64))) as *const u8, ix_on(v95, v86), 8);
				v117 = v103.wrapping_add(336u64);
				v118 = add64(splat64(v117 as u64), v114);
				{ let i = words2(v86); stj_u64(v95, mul64(v116, v116), |j| ((0u64.wrapping_add((v117 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `rel_end`, called.
pub(super) unsafe extern "C" fn i7979ce97031ebdec(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v4: u64;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 7] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = idba2a47d9283e500(cx, fp.wrapping_add(0), v2[0], v2[1], v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `ch_step_arg`, called.
pub(super) unsafe extern "C" fn i79da30e81ace3500(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v1: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v71: R<4>;
	let mut v75: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: i64;
	let mut v68: R<2>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	'b3: {
		v1 = k;
		v14 = add64(a0, splat64(180u64 as u64));
		v15 = lda_u32(v14, v1);
		v16 = i110afaa700282902(cx, fp.wrapping_add(27136), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v15[0], v15[1], a4[0], a4[1]);
		v17 = fla((fp as u64).wrapping_add(23808), 80);
		v18 = (l64(a0)[first(&v1) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			i802362869314c037(cx, fp.wrapping_add(27136), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v16[0], v16[1]);
			v25 = fla((fp as u64).wrapping_add(35840), 80);
			cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(35840), &v1, 80);
			break 'b3;
		} else {
			i071bde0aa29679b7(cx, fp.wrapping_add(27136), v1[0], v1[1], v18, v16[0], v16[1]);
			v29 = fla((fp as u64).wrapping_add(35840), 80);
			cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(35840), &v1, 80);
			break 'b3;
		}
	}
	'b6: {
		v32 = { let c0: R<2> = splat(2u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(27136), v1[0], v1[1], v17[0], v17[1], v17[2], v17[3], a4[0], a4[1], c0[0], c0[1]) };
		v33 = lda_u32(v14, v1);
		v34 = i110afaa700282902(cx, fp.wrapping_add(27136), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v33[0], v33[1], a4[0], a4[1]);
		if v22 {
			i802362869314c037(cx, fp.wrapping_add(27136), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v34[0], v34[1]);
			v37 = fla((fp as u64).wrapping_add(35840), 80);
			cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(35840), &v1, 80);
			break 'b6;
		} else {
			i071bde0aa29679b7(cx, fp.wrapping_add(27136), v1[0], v1[1], v18, v34[0], v34[1]);
			v41 = fla((fp as u64).wrapping_add(35840), 80);
			cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(35840), &v1, 80);
			break 'b6;
		}
	}
	'b11: {
		v44 = { let c0: R<2> = splat(3u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(27136), v1[0], v1[1], v17[0], v17[1], v17[2], v17[3], a4[0], a4[1], c0[0], c0[1]) };
		v45 = add_r(a5, splat(1u32 as u32));
		v46 = i9ed2a2c1ed540b44(cx, fp.wrapping_add(9728), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v32[0], v32[1], v32[2], v32[3], v44[0], v44[1], v44[2], v44[3]);
		v47 = ceq_r(v45, v46);
		v48 = v47;
		v49 = and_r(v1, v48);
		v50 = any(&v49);
		if v50 {
			'b12: {
				v52 = lda_u32(v14, v49);
				v53 = i110afaa700282902(cx, fp.wrapping_add(19456), v49[0], v49[1], a0[0], a0[1], a0[2], a0[3], v52[0], v52[1], a4[0], a4[1]);
				v54 = fla((fp as u64).wrapping_add(16128), 80);
				v55 = (l64(a0)[first(&v49) & 7] as u64);
				v57 = eq64(a0, splat64(v55 as u64));
				v58 = bic_r(v49, v57);
				v59 = any(&v58);
				if v59 {
					i802362869314c037(cx, fp.wrapping_add(19456), v49[0], v49[1], a0[0], a0[1], a0[2], a0[3], v53[0], v53[1]);
					v71 = fla((fp as u64).wrapping_add(28160), 80);
					cpyb((fp as u64).wrapping_add(16128), (fp as u64).wrapping_add(28160), &v49, 80);
					break 'b12;
				} else {
					i071bde0aa29679b7(cx, fp.wrapping_add(19456), v49[0], v49[1], v55, v53[0], v53[1]);
					v75 = fla((fp as u64).wrapping_add(28160), 80);
					cpyb((fp as u64).wrapping_add(16128), (fp as u64).wrapping_add(28160), &v49, 80);
					break 'b12;
				}
			}
			v78 = { let c0: R<2> = splat(4u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(19456), v49[0], v49[1], v54[0], v54[1], v54[2], v54[3], a4[0], a4[1], c0[0], c0[1]) };
			v80 = lda_u32_o(add64(a1, splat64(440u64 as u64)), v49);
			v83 = bsl_r(v49, eq64(v78, cat_w(v80, R([vdupq_n_u32(0); 2]))), v47);
			v62 = v83;
			break 'b11;
		} else {
			v62 = v47;
			break 'b11;
		}
	}
	v63 = v62;
	v64 = bic_r(v1, v63);
	v65 = ((-1i64 as i32) as i64);
	v68 = { let c0: R<4> = bsl_w(v64, cat_w(a5, R([vdupq_n_u32(0); 2])), splat64(v65 as u64)); i0d2ff63ee05ee81f(cx, fp.wrapping_add(9728), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v32[0], v32[1], v32[2], v32[3], v44[0], v44[1], v44[2], v44[3], c0[0], c0[1], c0[2], c0[3]) };
	return v68;
}

/// `claim`, called.
pub(super) unsafe extern "C" fn i79e588263760a752(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = { let c0: R<4> = add64(v26, cat_w(a2, R([vdupq_n_u32(0); 2]))); idd8b07a493d32587(cx, fp.wrapping_add(2560), v17[0], v17[1], a0, a1, c0[0], c0[1], c0[2], c0[3]) };
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let mut b = bits(&v35); let mut o = [0; 8]; if b != 0 { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, a2)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `wave_map_scan_items_inner`, called.
pub(super) unsafe extern "C" fn i7a1284f2cfd191f5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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

/// `merge_place_items_n`, called.
pub(super) unsafe extern "C" fn i7a34eb185b5b8b0c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v38: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		i74b7b1a1f67c88e7(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, a1, a2, false);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ie1a04c412fb097b9(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v18);
		v20 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(26112), v2[0], v2[1], v19, v15);
		v22 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v26 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = ie1a04c412fb097b9(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v38 = v26;
			break 'b3;
		}
	}
	return v38;
}

/// `clif_rel_get`, called.
pub(super) unsafe extern "C" fn i7a5619d6731fdf73(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u32;
	let mut v27: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v44: bool;
	let mut v55: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v123: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v17 = (l64(a0)[first(&v3) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			'b8: {
				v23 = (a4 as u32);
				v27 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v31 = cne_r(and_r(ne64(v27, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v32 = and_r(v3, v31);
				v33 = bic_r(v3, v31);
				v34 = any(&v32);
				if v34 {
					'b10: {
						v40 = bsl_r(v32, splat(a1 as u32), splat(0u32 as u32));
						if v34 {
							(v46, v47, v48, v49, v50, v51) = (v32, v40, splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v55 = lda_u32(add64(a0, cat_w(add_r(v47, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
									v59 = lda_u64(add64(a0, cat_w(add_r(v47, splat(144u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
									v60 = bsl_w(v46, v59, v48);
									v62 = and_r(clt_r(a2, v55), splat(1));
									v69 = cne_r(and_r(and_r(v62, and_r(ne64(v60, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v70 = and_r(v46, v69);
									v71 = bic_r(v46, v69);
									v72 = any(&v70);
									if v72 {
										v82 = lda_u32(add64(a0, cat_w(add_r(v47, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
										v85 = cne_r(and_r(v82, splat(64u32 as u32)), splat(0u32 as u32));
										v86 = bic_r(v70, v85);
										v87 = bsl_r(v86, v47, splat(v23 as u32));
										v89 = add_r(v87, (lo::<2, 4>(v60)));
										v93 = lda_u64(add64(a0, cat_w(add_r(v47, splat(152u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
										v97 = lda_u32(add64(a0, cat_w(add_r(v47, splat(160u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
										v99 = and_r(ne64(v93, splat64(0u64 as u64)), splat(1));
										v103 = and_r(and_r(v99, and_r(clt_r(a2, v97), splat(1))), splat(0xff));
										v105 = add_r(v47, (lo::<2, 4>(v93)));
										v108 = cne_r(v103, splat((0i64 as i32) as u32));
										v109 = bic_r(v70, v108);
										v111 = bsl_r(v70, bsl_r(v109, v89, v105), v47);
										v114 = v111;
										break 'b17;
									} else {
										v114 = v47;
										break 'b17;
									}
								}
								v115 = bsl_r(v71, v114, v49);
								v116 = bsl_r(v71, v55, v50);
								v117 = orr_r(v51, v71);
								v118 = bic_r(v46, v117);
								v119 = any(&v118);
								if v119 {
									(v46, v47, v48, v49, v50, v51) = (v118, v114, v60, v115, v116, v117);
									continue 'l9;
								} else {
									(v74, v75) = (v116, v115);
									break 'b10;
								}
							}
						} else {
							(v74, v75) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v34 {
						v123 = sub_r(a2, v74);
						v125 = { let c0: R<2> = add_r(v75, splat(40u32 as u32)); i9f5028923452c466(cx, fp.wrapping_add(8704), v32[0], v32[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], v123[0], v123[1], a3[0], a3[1]) };
						v126 = bsl_w(v32, v125, splat64(0u64 as u64));
						v43 = v126;
						break 'b8;
					} else {
						v43 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v43 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v44 = any(&v33);
			if v44 {
				v132 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v33);
				v133 = sub_r(a2, v132);
				v135 = { let c0: R<2> = splat(a1.wrapping_add(40u32) as u32); i9f5028923452c466(cx, fp.wrapping_add(8704), v33[0], v33[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], v133[0], v133[1], a3[0], a3[1]) };
				v136 = bsl_w(v33, v135, v43);
				v38 = v136;
				break 'b5;
			} else {
				v38 = v43;
				break 'b5;
			}
		} else {
			v36 = i295c02ac955b880b(cx, fp.wrapping_add(0), v3[0], v3[1], v17, a1, a2[0], a2[1], a3[0], a3[1], a4);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `merge_sketch_items_inner`, called.
pub(super) unsafe extern "C" fn i7a5e8020bd62e878(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
								v142 = i889a261c43698622(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `phase_bloom_open`, called.
pub(super) unsafe extern "C" fn i7a80729251e349a6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64) {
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
				v36 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(mul_r(v33, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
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
						v43 = ia93618731c43fd51(cx, fp.wrapping_add(24576), v28[0], v28[1], a3, 1u32, 64u32, 64u32);
						v45 = { let c0: R<2> = mul_r(splat(8u32 as u32), v40); i4ea2373f728da1bc(cx, fp.wrapping_add(24576), v28[0], v28[1], a3, 1u32, c0[0], c0[1], 64u32) };
						v46 = ceq_r(v43, splat(4294967295u32 as u32));
						v49 = orr_r(v46, ceq_r(v45, splat(4294967295u32 as u32)));
						v50 = and_r(v28, v49);
						v51 = orr_r(v23, v50);
						v52 = bic_r(v28, v51);
						v53 = any(&v52);
						if v53 {
							i073ab4f686fe2a4c(cx, fp.wrapping_add(24576), v52[0], v52[1], a1, v43[0], v43[1], v45[0], v45[1], v40[0], v40[1], 8u32);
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

/// `wv_cell`, called.
pub(super) unsafe extern "C" fn i7abb088d15a07739(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: i64, a3: u32, a4: u32, a5: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v35: i64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v48: u32;
	let mut v49: i64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v61: i64;
	let mut v64: bool;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: i64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: i64;
	let mut v89: bool;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v109: u32;
	let mut v119: u32;
	let mut v128: u32;
	let mut v129: i64;
	let mut v112: i64;
	let mut v114: i64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v149: u32;
	let mut v160: u64;
	let mut v165: u32;
	let mut v166: i64;
	let mut v152: i64;
	let mut v154: i64;
	let mut v174: u64;
	let mut v176: bool;
	let mut v179: i64;
	let mut v181: i64;
	let mut v184: u64;
	let mut v191: u32;
	let mut v192: i64;
	'b3: {
		v2 = k;
		if ((a5 == 0u32)) {
			v35 = a2;
			break 'b3;
		} else {
			if ((a3 == 6u32)) {
				'b10: {
					v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					if ((a5 == 1u32)) {
						v45 = 320u32;
						break 'b10;
					} else {
						v45 = 324u32;
						break 'b10;
					}
				}
				v48 = (((v38.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
				v49 = (v48 as i64);
				v35 = v49;
				break 'b3;
			} else {
				'b13: {
					if ((a3 <= 1u32)) {
						if ((a5 == 2u32)) {
							v54 = i615f7ac37c6a6c2e(cx, fp.wrapping_add(3584), v2[0], v2[1], a1, a4);
							v60 = (((a0.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(((v54 & 65535u32)))) as u64))) as u64)) as *const u32).read_unaligned();
							v61 = (v60 as i64);
							v35 = v61;
							break 'b3;
						} else {
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b18: {
					v64 = (a3 == 0u32);
					if v64 {
						if ((a5 == 3u32)) {
							v69 = a1.wrapping_add(8u64);
							v70 = (((v69 as u64)) as *const u64).read_unaligned();
							v71 = a1.wrapping_add(40u64);
							v72 = (((v69 as u64)) as *const u64).read_unaligned();
							v73 = ia0de7d2cbb56467d(cx, fp.wrapping_add(2560), v2[0], v2[1], v70, v71, v72, a4);
							v74 = (v73 as i64);
							v35 = v74;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				'b23: {
					if v64 {
						if ((a5 == 4u32)) {
							v81 = a1.wrapping_add(8u64);
							v82 = (((v81 as u64)) as *const u64).read_unaligned();
							v83 = a1.wrapping_add(40u64);
							v84 = (((v81 as u64)) as *const u64).read_unaligned();
							v85 = i146193d2606d761b(cx, fp.wrapping_add(2560), v2[0], v2[1], v82, v83, v84, a4);
							v86 = (v85 as i64);
							v35 = v86;
							break 'b3;
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				}
				'b31: {
					'b26: {
						v89 = (a3 == 2u32);
						if v89 {
							break 'b26;
						} else {
							if ((a3 == 3u32)) {
								break 'b26;
							} else {
								break 'b31;
							}
						}
					}
					if ((a5 == 1u32)) {
						'b36: {
							v98 = a1.wrapping_add(8u64);
							v99 = (((v98 as u64)) as *const u64).read_unaligned();
							v100 = a1.wrapping_add(40u64);
							v101 = (((v98 as u64)) as *const u64).read_unaligned();
							v102 = i78778ea15d7f7b80(cx, fp.wrapping_add(4096), v2[0], v2[1], v99, v100, v101, a4);
							if ((v102 == 4294967295u32)) {
								v109 = 4294967295u32;
								break 'b36;
							} else {
								v109 = v102;
								break 'b36;
							}
						}
						if ((v109 == 4294967295u32)) {
							v112 = ((-1i64 as i32) as i64);
							v35 = v112;
							break 'b3;
						} else {
							v114 = (v109 as i64);
							v35 = v114;
							break 'b3;
						}
					} else {
						break 'b31;
					}
				}
				'b39: {
					if v89 {
						if ((a5 == 2u32)) {
							v119 = i615f7ac37c6a6c2e(cx, fp.wrapping_add(3584), v2[0], v2[1], a1, a4);
							v128 = (((a0.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(111u32.wrapping_add((((v119 & ((!2147483648u32)))).wrapping_shr(16u32 as u32))))) as u64))) as u64)) as *const u32).read_unaligned();
							v129 = (v128 as i64);
							v35 = v129;
							break 'b3;
						} else {
							break 'b39;
						}
					} else {
						break 'b39;
					}
				}
				'b46: {
					if ((a3 == 3u32)) {
						if ((a5 == 3u32)) {
							'b51: {
								v137 = a1.wrapping_add(8u64);
								v138 = (((v137 as u64)) as *const u64).read_unaligned();
								v139 = a1.wrapping_add(40u64);
								v140 = (((v137 as u64)) as *const u64).read_unaligned();
								v141 = i78778ea15d7f7b80(cx, fp.wrapping_add(4096), v2[0], v2[1], v138, v139, v140, a4);
								if ((v141 == 4294967295u32)) {
									v149 = 4294967295u32;
									break 'b51;
								} else {
									v149 = v141;
									break 'b51;
								}
							}
							if ((v149 == 4294967295u32)) {
								v152 = ((-1i64 as i32) as i64);
								v35 = v152;
								break 'b3;
							} else {
								v154 = ie5d039dce6a8473b(cx, fp.wrapping_add(2560), v2[0], v2[1], a1, v149, a4);
								v35 = v154;
								break 'b3;
							}
						} else {
							break 'b46;
						}
					} else {
						break 'b46;
					}
				}
				'b54: {
					if ((a3 == 4u32)) {
						if ((a5 == 2u32)) {
							v160 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
							v165 = (((v160.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64))) as u64)) as *const u32).read_unaligned();
							v166 = (v165 as i64);
							v35 = v166;
							break 'b3;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b61: {
					if ((a3 == 5u32)) {
						if ((a5 == 2u32)) {
							v174 = (fp as u64).wrapping_add(1536);
							(((v174 as u64)) as *mut i64).write_unaligned((0i64 as i64));
							v176 = ibb461ef451a49f5f(cx, fp.wrapping_add(2560), v2[0], v2[1], a1, a4, v174);
							if v176 {
								v181 = (((v174 as u64)) as *const i64).read_unaligned();
								v35 = v181;
								break 'b3;
							} else {
								v184 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
								v191 = (((v184.wrapping_add((((((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64)).wrapping_add(4u64)) as u64))) as u64)) as *const u32).read_unaligned();
								v192 = (v191 as i64);
								v35 = v192;
								break 'b3;
							}
						} else {
							break 'b61;
						}
					} else {
						break 'b61;
					}
				}
				v179 = (a4 as i64);
				v35 = v179;
				break 'b3;
			}
		}
	}
	return v35;
}

/// `probe_open_below`, called.
pub(super) unsafe extern "C" fn i7acc100cc569c2c2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v9: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v47: R<2>;
	let mut v51: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<4>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v128: bool;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: u32;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v232: bool;
	let mut v156: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v245: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v260: R<4>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v273: R<2>;
	let mut v183: bool;
	let mut v274: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v276: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v292: R<4>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<4>;
	let mut v301: u64;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v311: u32;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v331: bool;
	let mut v407: u32;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v336: R<4>;
	let mut v338: R<2>;
	let mut v339: R<4>;
	let mut v340: R<2>;
	let mut v343: R<4>;
	let mut v346: R<2>;
	let mut v354: R<4>;
	let mut v358: R<2>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v383: R<2>;
	let mut v385: R<4>;
	let mut v387: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	'b4: {
		v9 = k;
		v35 = add64(a0, splat64(352u64 as u64));
		v36 = lda_u32(v35, v9);
		v38 = ceq_r(v36, splat(4294967295u32 as u32));
		v39 = and_r(v9, v38);
		v40 = bic_r(v9, v39);
		v41 = any(&v40);
		if v41 {
			v44 = lda_u32(add64(a0, splat64(304u64 as u64)), v40);
			(v49, v50) = (v40, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v51 = any(&v49);
					if v51 {
						'b10: {
							v75 = clt_r(v50, v44);
							v76 = v75;
							v77 = and_r(v49, v76);
							v79 = lda_u32(add64(a1, splat64(56u64 as u64)), v77);
							v81 = and_r(v75, clt_r(v50, v79));
							v82 = v81;
							v83 = and_r(v49, v82);
							v84 = any(&v83);
							if v84 {
								v88 = lda_u64(add64(a1, splat64(24u64 as u64)), v83);
								v91 = lda_u8(add64(v88, cat_w(v50, R([vdupq_n_u32(0); 2]))), v83);
								v92 = v91;
								v94 = lda_u64(add64(a0, splat64(280u64 as u64)), v83);
								v101 = bsl_r(v83, ceq_r(v92, and_r((lo::<2, 4>(shrv64(v94, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v50), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v81);
								v104 = v101;
								break 'b10;
							} else {
								v104 = v81;
								break 'b10;
							}
						}
						v105 = v104;
						v106 = and_r(v49, v105);
						v107 = any(&v106);
						if v107 {
							v110 = bsl_r(v106, add_r(v50, splat(1u32 as u32)), v50);
							v111 = bic_r(v106, v39);
							(v49, v50) = (v111, v110);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b16: {
					v53 = ceq_r(v50, v44);
					v54 = v53;
					v55 = and_r(v40, v54);
					v57 = lda_u32(add64(a1, splat64(56u64 as u64)), v55);
					v59 = and_r(v53, clt_r(v44, v57));
					v60 = v59;
					v61 = and_r(v40, v60);
					v63 = lda_u64(add64(a1, splat64(24u64 as u64)), v61);
					v66 = lda_u8_o(add64(v63, cat_w(v44, R([vdupq_n_u32(0); 2]))), v61);
					v67 = v66;
					v68 = lda_u32(v35, v61);
					v71 = and_r(v59, ceq_r(v67, v68));
					v72 = and_r(v40, v71);
					v73 = any(&v72);
					if v73 {
						v115 = lda_u32(add64(a1, splat64(44u64 as u64)), v72);
						v116 = add64(a1, splat64(48u64 as u64));
						v117 = lda_u32(v116, v72);
						(v125, v126, v127) = (v72, v115, v117);
						'l15: loop {
							'b23: {
								v128 = any(&v125);
								if v128 {
									v135 = clt_r(v126, v127);
									v136 = and_r(v125, v135);
									v137 = any(&v136);
									if v137 {
										v141 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v126, v127).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
										v142 = i711266419c59dc9b(cx, fp.wrapping_add(5632), v136[0], v136[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v141[0], v141[1], v44[0], v44[1]);
										v144 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v142.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
										v145 = and_r(v136, v144);
										v146 = bic_r(v136, v144);
										v148 = bsl_r(v145, add_r(v141, splat(1u32 as u32)), v126);
										v149 = bsl_r(v146, v141, v127);
										v150 = bic_r(v136, v39);
										(v125, v126, v127) = (v150, v148, v149);
										continue 'l15;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
							v130 = bic_r(v72, v39);
							v131 = lda_u32(v116, v130);
							v132 = bsl_r(v130, v131, v127);
							(v153, v154, v155) = (v130, v126, v132);
							'l25: loop {
								'b35: {
									v156 = any(&v153);
									if v156 {
										v162 = clt_r(v154, v155);
										v163 = and_r(v153, v162);
										v164 = any(&v163);
										if v164 {
											v168 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v154, v155).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
											v169 = i711266419c59dc9b(cx, fp.wrapping_add(5632), v163[0], v163[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v168[0], v168[1], v44[0], v44[1]);
											v171 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v169.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v172 = and_r(v163, v171);
											v173 = bic_r(v163, v171);
											v175 = bsl_r(v172, add_r(v168, splat(1u32 as u32)), v154);
											v176 = bsl_r(v173, v168, v155);
											v177 = bic_r(v163, v39);
											(v153, v154, v155) = (v177, v175, v176);
											continue 'l25;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								}
								v158 = bsl_r(v130, v126, v154);
								v159 = bsl_r(v130, v154, v155);
								(v180, v181, v182) = (v130, v158, v159);
								'l38: loop {
									'b46: {
										v183 = any(&v180);
										if v183 {
											v197 = clt_r(v181, v182);
											v198 = and_r(v180, v197);
											v199 = any(&v198);
											if v199 {
												v203 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v181, v182).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
												v204 = lda_u32(v35, v198);
												v205 = if127705edc45d57b(cx, fp.wrapping_add(5632), v198[0], v198[1], a1[0], a1[1], a1[2], a1[3], v203[0], v203[1], v204[0], v204[1]);
												v207 = lda_u64(add64(a0, splat64(360u64 as u64)), v198);
												v209 = lt64s(v205, v207);
												v210 = and_r(v198, v209);
												v211 = bic_r(v198, v209);
												v213 = bsl_r(v210, add_r(v203, splat(1u32 as u32)), v181);
												v214 = bsl_r(v211, v203, v182);
												v215 = bic_r(v198, v39);
												(v180, v181, v182) = (v215, v213, v214);
												continue 'l38;
											} else {
												break 'b46;
											}
										} else {
											break 'b46;
										}
									}
									sta_u32(add64(a0, splat64(320u64 as u64)), v130, splat(0u32 as u32));
									sta_u32(add64(a0, splat64(336u64 as u64)), v130, v44);
									sta_u32(add64(a0, splat64(328u64 as u64)), v130, v126);
									sta_u32(add64(a0, splat64(332u64 as u64)), v130, v181);
									v193 = bsl_r(v130, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									v194 = orr_r(v39, v130);
									(v120, v121) = (v194, v193);
									break 'b16;
								}
							}
						}
					} else {
						(v120, v121) = (v39, splat(if false { u32::MAX } else { 0 }));
						break 'b16;
					}
				}
				v122 = bic_r(v40, v120);
				v123 = any(&v122);
				if v123 {
					v219 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v122), R([vdupq_n_u32(0); 2]));
					v220 = v219;
					v221 = bic_r(v122, v220);
					v222 = lda_u64(a1, v221);
					v224 = lda_u32_o(add64(v222, splat64(36u64 as u64)), v221);
					v225 = bsl_r(v221, v224, splat(0u32 as u32));
					(v228, v229, v230, v231) = (v122, 0u32, v120, v121);
					'l24: loop {
						'b32: {
							v232 = any(&v228);
							if v232 {
								v240 = clt_r(splat(v229 as u32), v225);
								v241 = and_r(v228, v240);
								v242 = any(&v241);
								if v242 {
									'b39: {
										v245 = i00d608c2da3e21ef(cx, fp.wrapping_add(5632), v241[0], v241[1], a1[0], a1[1], a1[2], a1[3], v229);
										v247 = lda_u32(add64(v245, splat64(4u64 as u64)), v241);
										v248 = ceq_r(v247, splat(2u32 as u32));
										v249 = v248;
										v250 = and_r(v241, v249);
										v252 = lda_u32(add64(v245, splat64(0u64 as u64)), v250);
										v254 = and_r(v248, cgt_r(v252, v44));
										v255 = v254;
										v256 = and_r(v241, v255);
										v257 = any(&v256);
										if v257 {
											v260 = add64(v245, splat64(8u64 as u64));
											v264 = lda_u16(add64(v260, cat_w(mul_r(splat(2u32 as u32), v44), R([vdupq_n_u32(0); 2]))), v256);
											v265 = v264;
											v266 = lda_u32(v35, v256);
											v268 = bsl_r(v256, ceq_r(v265, v266), v254);
											(v271, v272, v273) = (v241, 0u32, v268);
											break 'b39;
										} else {
											(v271, v272, v273) = (v241, 0u32, v254);
											break 'b39;
										}
									}
									'l39: loop {
										'b49: {
											v274 = any(&v271);
											if v274 {
												v287 = and_r(clt_r(splat(v272 as u32), v44), v273);
												v288 = and_r(v271, v287);
												v289 = any(&v288);
												if v289 {
													v292 = add64(v245, splat64(8u64 as u64));
													v296 = lda_u16(add64(v292, splat64(((2u32.wrapping_mul(v272) as u64)) as u64)), v288);
													v297 = v296;
													v299 = lda_u64(add64(a0, splat64(280u64 as u64)), v288);
													v301 = (4u32.wrapping_mul(v272) as u64);
													v306 = bsl_r(v288, ceq_r(v297, and_r((lo::<2, 4>(shr64(v299, (v301 as u32) % 64))), splat(15u32 as u32))), v273);
													v307 = bic_r(v288, v230);
													v308 = any(&v307);
													if v308 {
														v311 = v272.wrapping_add(1u32);
														(v271, v272, v273) = (v307, v311, v306);
														continue 'l39;
													} else {
														v276 = v306;
														break 'b49;
													}
												} else {
													v276 = v273;
													break 'b49;
												}
											} else {
												v276 = v273;
												break 'b49;
											}
										}
										'b56: {
											v277 = bic_r(v241, v230);
											v279 = ceq_r(v276, R([vdupq_n_u32(0); 2]));
											v280 = and_r(v277, v279);
											v281 = bic_r(v277, v280);
											v282 = bic_r(v281, v230);
											v283 = any(&v282);
											if v283 {
												'b57: {
													sta_u32(add64(a0, splat64(320u64 as u64)), v282, splat(4u32 as u32));
													v317 = cne_r(v44, splat(0u32 as u32));
													v318 = and_r(v282, v317);
													v319 = bic_r(v282, v317);
													v320 = any(&v318);
													if v320 {
														i88a5bb145cd2acfe(cx, fp.wrapping_add(5632), v318[0], v318[1], a0[0], a0[1], a0[2], a0[3], v245[0], v245[1], v245[2], v245[3]);
														break 'b57;
													} else {
														break 'b57;
													}
												}
												'b62: {
													v331 = any(&v319);
													if v331 {
														v333 = lda_u64(a1, v319);
														v334 = v245;
														v336 = sub64(v334, v333);
														v338 = lo::<2, 4>(({ let w0 = l64(v336); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
														v339 = add64(a0, splat64(340u64 as u64));
														v340 = add_r(v338, splat(40u32 as u32));
														v343 = cat_w(and_r(v340, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
														v346 = lda_u32(add64(v333, cat_w(v340, R([vdupq_n_u32(0); 2]))), v319);
														sta_u32(v339, v319, (lo::<2, 4>(add64(v343, mul64(sx64(v346), splat64((4i64 as i64) as u64))))));
														sta_u32(add64(a0, splat64(328u64 as u64)), v319, splat(0u32 as u32));
														v354 = add64(a0, splat64(332u64 as u64));
														v358 = lda_u32(add64(v333, cat_w(add_r(v340, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v319);
														sta_u32(v354, v319, v358);
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v363 = lda_u32(add64(a0, splat64(328u64 as u64)), v282);
												v364 = add64(a0, splat64(332u64 as u64));
												v365 = lda_u32(v364, v282);
												(v367, v368, v369) = (v282, v363, v365);
												'l63: loop {
													'b68: {
														v370 = any(&v367);
														if v370 {
															v377 = clt_r(v368, v369);
															v378 = and_r(v367, v377);
															v379 = any(&v378);
															if v379 {
																v383 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v368, v369).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																v385 = lda_u64(add64(a0, splat64(184u64 as u64)), v378);
																v387 = lda_u32(add64(a0, splat64(340u64 as u64)), v378);
																v392 = lda_u32(add64(v385, cat_w(add_r(v387, mul_r(splat(4u32 as u32), v383)), R([vdupq_n_u32(0); 2]))), v378);
																v393 = lda_u32(v35, v378);
																v394 = if127705edc45d57b(cx, fp.wrapping_add(5632), v378[0], v378[1], a1[0], a1[1], a1[2], a1[3], v392[0], v392[1], v393[0], v393[1]);
																v396 = lda_u64(add64(a0, splat64(360u64 as u64)), v378);
																v398 = lt64s(v394, v396);
																v399 = and_r(v378, v398);
																v400 = bic_r(v378, v398);
																v402 = bsl_r(v399, add_r(v383, splat(1u32 as u32)), v368);
																v403 = bsl_r(v400, v383, v369);
																v404 = bic_r(v378, v230);
																(v367, v368, v369) = (v404, v402, v403);
																continue 'l63;
															} else {
																break 'b68;
															}
														} else {
															break 'b68;
														}
													}
													sta_u32(v364, v282, v368);
													v373 = bsl_r(v282, splat(if true { u32::MAX } else { 0 }), v231);
													v374 = orr_r(v230, v282);
													(v323, v324) = (v374, v373);
													break 'b56;
												}
											} else {
												(v323, v324) = (v230, v231);
												break 'b56;
											}
										}
										v325 = bic_r(v241, v323);
										v326 = any(&v325);
										if v326 {
											v407 = v229.wrapping_add(1u32);
											(v228, v229, v230, v231) = (v325, v407, v323, v324);
											continue 'l24;
										} else {
											(v234, v235) = (v323, v324);
											break 'b32;
										}
									}
								} else {
									(v234, v235) = (v230, v231);
									break 'b32;
								}
							} else {
								(v234, v235) = (v230, v231);
								break 'b32;
							}
						}
						v236 = bic_r(v122, v234);
						v237 = bsl_r(v236, splat(if false { u32::MAX } else { 0 }), v235);
						v47 = v237;
						break 'b4;
					}
				} else {
					v47 = v121;
					break 'b4;
				}
			}
		} else {
			v47 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v47;
}

/// `wave_join_scan_inner`, called.
pub(super) unsafe extern "C" fn i7ad305a021d5ed36(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v13: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v137: R<2>;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v155: u32;
	let mut v162: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v195: u32;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v206: u32;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v191: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v212: u32;
	let mut v217: u64;
	let mut v218: bool;
	let mut v227: u64;
	let mut v228: bool;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: R<2>;
	let mut v249: u32;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v271: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v326: u64;
	let mut v327: R<4>;
	let mut v328: u64;
	let mut v289: u32;
	let mut v295: u64;
	let mut v300: R<2>;
	let mut v302: u32;
	let mut v308: u64;
	let mut v313: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v315: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(25088), v13[0], v13[1]);
	v66 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v13[0], v13[1], a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v13[0], v13[1], v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v13, v110);
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				v116 = cne_r(v103, splat(0u32 as u32));
				v117 = and_r(v112, v116);
				v118 = orr_r(v111, v117);
				v119 = bic_r(v112, v118);
				v120 = any(&v119);
				if v120 {
					v124 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v125 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v119[0], v119[1], v63, v124);
					v127 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v128 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v119[0], v119[1], v63, v127);
					v130 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v132 = (((v125.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v133 = 4u32.wrapping_add(v132);
					v134 = (((v80 as u64)) as *const u32).read_unaligned();
					(v137, v138, v139, v140, v141) = (v119, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v142 = any(&v137);
							if v142 {
								v149 = splat(if ((v138 < v130)) { u32::MAX } else { 0 });
								v150 = and_r(v137, v149);
								v151 = any(&v150);
								if v151 {
									'b24: {
										v155 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v162 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v155.wrapping_mul(v138).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v165 = splat(if ((v162.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
										v166 = and_r(v150, v165);
										v167 = bic_r(v150, v166);
										v168 = bic_r(v167, v118);
										v169 = any(&v168);
										if v169 {
											v172 = icd8ea561c97f5fc5(cx, fp.wrapping_add(25088), v168[0], v168[1], v125, v128, v138, v134);
											if v172 {
												v183 = bsl_r(v168, add_r(v139, splat(((v162 & 268435455u32)) as u32)), v139);
												(v175, v176, v177) = (v183, v140, v141);
												break 'b24;
											} else {
												v187 = bsl_r(v168, add_r(v140, splat(((v162 & 268435455u32)) as u32)), v140);
												v189 = bsl_r(v168, add_r(v141, splat(1u32 as u32)), v141);
												(v175, v176, v177) = (v139, v187, v189);
												break 'b24;
											}
										} else {
											(v175, v176, v177) = (v139, v140, v141);
											break 'b24;
										}
									}
									v178 = bic_r(v150, v118);
									v179 = any(&v178);
									if v179 {
										v191 = v138.wrapping_add(1u32);
										(v137, v138, v139, v140, v141) = (v178, v191, v175, v176, v177);
										continue 'l12;
									} else {
										(v144, v145, v146) = (v176, v175, v177);
										break 'b17;
									}
								} else {
									(v144, v145, v146) = (v140, v139, v141);
									break 'b17;
								}
							} else {
								(v144, v145, v146) = (v140, v139, v141);
								break 'b17;
							}
						}
						if v120 {
							'b29: {
								v195 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v195 != 0u32)) {
									v206 = 0u32;
									break 'b29;
								} else {
									v201 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v202 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v119[0], v119[1], v63, v201);
									v204 = (((v202.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v206 = v204;
									break 'b29;
								}
							}
							v207 = v77.wrapping_add(28u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v119[0], v119[1], v63, v208);
							v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v212 = 4u32.wrapping_mul(v133);
							v217 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v206 as u32), v144))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
							v218 = i03eb0679bee478b4(cx, fp.wrapping_add(25088), v119[0], v119[1], v88, 4u32, v217);
							if ((!v218)) {
								return ;
							} else {
								if v120 {
									v227 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v211 as u32), v145))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
									v228 = i03eb0679bee478b4(cx, fp.wrapping_add(25088), v119[0], v119[1], v88, 7u32, v227);
									if ((!v228)) {
										return ;
									} else {
										if v120 {
											v235 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v236 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v119[0], v119[1], v63, v235);
											id06a4bd889818a81(cx, fp.wrapping_add(25088), v119[0], v119[1], v125, v128, v236, v130, v134, 2u32);
											v239 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v240 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v119[0], v119[1], v63, v239);
											v241 = (((v207 as u64)) as *const u32).read_unaligned();
											v242 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v119[0], v119[1], v63, v241);
											v244 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v245 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v119[0], v119[1], v63, v244);
											(v248, v249, v250, v251) = (v119, 0u32, splat(v211 as u32), splat(v206 as u32));
											'l38: loop {
												'b43: {
													v252 = any(&v248);
													if v252 {
														v258 = splat(if ((v249 < v130)) { u32::MAX } else { 0 });
														v259 = and_r(v248, v258);
														v260 = any(&v259);
														if v260 {
															'b50: {
																v263 = v128.wrapping_add(324u64);
																v264 = (((v263 as u64)) as *const u32).read_unaligned();
																v271 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v264.wrapping_mul(v249).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v274 = splat(if ((v271.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
																v275 = and_r(v259, v274);
																v276 = bic_r(v259, v275);
																v277 = bic_r(v276, v118);
																v278 = any(&v277);
																if v278 {
																	v281 = icd8ea561c97f5fc5(cx, fp.wrapping_add(25088), v277[0], v277[1], v125, v128, v249, v134);
																	if v281 {
																		v289 = (((v263 as u64)) as *const u32).read_unaligned();
																		v295 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v289.wrapping_mul(v249).wrapping_add(3u32))) as u64)));
																		(((v295 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v250))[last(&v277)] as u32));
																		v300 = bsl_r(v277, add_r(v250, splat(((v271 & 268435455u32)) as u32)), v250);
																		(v284, v285) = (v300, v251);
																		break 'b50;
																	} else {
																		v302 = (((v263 as u64)) as *const u32).read_unaligned();
																		v308 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v302.wrapping_mul(v249).wrapping_add(3u32))) as u64)));
																		(((v308 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(536870912u32 as u32), v251))[last(&v277)] as u32));
																		v313 = bsl_r(v277, add_r(v251, splat(((v271 & 268435455u32)) as u32)), v251);
																		(v284, v285) = (v250, v313);
																		break 'b50;
																	}
																} else {
																	(v284, v285) = (v250, v251);
																	break 'b50;
																}
															}
															v286 = bic_r(v259, v118);
															v287 = any(&v286);
															if v287 {
																v315 = v249.wrapping_add(1u32);
																(v248, v249, v250, v251) = (v286, v315, v284, v285);
																continue 'l38;
															} else {
																(v254, v255) = (v285, v284);
																break 'b43;
															}
														} else {
															(v254, v255) = (v251, v250);
															break 'b43;
														}
													} else {
														(v254, v255) = (v251, v250);
														break 'b43;
													}
												}
												if v120 {
													(((v240.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v254)[last(&v119)] as u32));
													(((v240.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													(((v242.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v255)[last(&v119)] as u32));
													(((v242.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													v326 = v245.wrapping_add(336u64);
													v327 = cat_w(v146, R([vdupq_n_u32(0); 2]));
													v328 = (((v326 as u64)) as *const u64).read_unaligned();
													(((v326 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v328 as u64), v327))[last(&v119)] as u64));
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

/// `wave_gate_gate_inner`, called.
pub(super) unsafe extern "C" fn i7aded359e7e73215(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v19: R<2>;
	let mut v50: R<2>;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v136: u32;
	let mut v137: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v152: bool;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v164: u32;
	let mut v165: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v364: u32;
	let mut v366: u32;
	let mut v367: u32;
	let mut v369: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v374: u32;
	let mut v375: u64;
	let mut v377: u64;
	let mut v379: u32;
	let mut v380: bool;
	let mut v384: u32;
	let mut v385: bool;
	let mut v388: bool;
	let mut v191: u64;
	let mut v192: u32;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v392: u32;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v206: u32;
	let mut v208: u32;
	let mut v214: u32;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v231: bool;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v237: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v241: bool;
	let mut v286: u32;
	let mut v245: u32;
	let mut v247: u32;
	let mut v251: u32;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v307: R<2>;
	let mut v256: u32;
	let mut v259: u32;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v261: u32;
	let mut v264: u64;
	let mut v265: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v317: u64;
	let mut v318: u32;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v331: u64;
	let mut v328: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v329: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v345: u32;
	let mut v350: R<2>;
	let mut v355: u32;
	v19 = k;
	v50 = R([vdupq_n_u32(0); 2]);
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (fp as u64).wrapping_add(7936);
	v76 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(24064), v19[0], v19[1]);
	v78 = (fp as u64).wrapping_add(40960);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = i21caf6f2fed31640(cx, fp.wrapping_add(24064), v19[0], v19[1], a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v85 = i7ae4700ab417ae6a(cx, fp.wrapping_add(24064), v19[0], v19[1], v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v101 = v100.wrapping_add(360u64);
			v102 = (((v101 as u64)) as *const u32).read_unaligned();
			v103 = (v102 != 0u32);
			if v103 {
				v110 = v103;
				break 'b5;
			} else {
				v107 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v108 = (v107 != 0u32);
				v110 = v108;
				break 'b5;
			}
		}
		if v110 {
			return ;
		} else {
			v115 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v120 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v115, splat(v120 as u32));
			v123 = and_r(v19, v122);
			v124 = bic_r(v19, v123);
			v125 = any(&v124);
			if v125 {
				v128 = cne_r(v115, splat(0u32 as u32));
				v129 = and_r(v124, v128);
				v130 = orr_r(v123, v129);
				v131 = bic_r(v124, v130);
				v132 = any(&v131);
				if v132 {
					'b20: {
						'b19: {
							'b14: {
								v136 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v137 = (((v92 as u64)) as *const u32).read_unaligned();
								if ((v137 == 4u32)) {
									break 'b14;
								} else {
									if ((v137 == 3u32)) {
										break 'b14;
									} else {
										break 'b19;
									}
								}
							}
							v145 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v146 = ie1a04c412fb097b9(cx, fp.wrapping_add(24064), v131[0], v131[1], v75, v145);
							v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v152 = i03eb0679bee478b4(cx, fp.wrapping_add(24064), v131[0], v131[1], v100, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v148)) as u64)));
							if ((!v152)) {
								break 'b20;
							} else {
								if v132 {
									v164 = (((v89.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v165 = ie1a04c412fb097b9(cx, fp.wrapping_add(24064), v131[0], v131[1], v75, v164);
									(((v165.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
									if ((v137 == 3u32)) {
										break 'b20;
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
						}
						if v132 {
							v174 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v175 = ie1a04c412fb097b9(cx, fp.wrapping_add(24064), v131[0], v131[1], v75, v174);
							v177 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v178 = ie1a04c412fb097b9(cx, fp.wrapping_add(24064), v131[0], v131[1], v75, v177);
							v179 = v178.wrapping_add(352u64);
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							if ((v180 == 0u32)) {
								break 'b20;
							} else {
								v185 = v178.wrapping_add(356u64);
								v186 = (((v185 as u64)) as *const u32).read_unaligned();
								if ((v186 != 0u32)) {
									break 'b20;
								} else {
									if v132 {
										v191 = v178.wrapping_add(324u64);
										v192 = (((v191 as u64)) as *const u32).read_unaligned();
										if ((v192 != 0u32)) {
											(((v185 as u64)) as *mut u32).write_unaligned(1u32);
											break 'b20;
										} else {
											if v132 {
												'b47: {
													if v132 {
														(v201, v202, v203, v204) = (v131, 0u32, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
														'l46: loop {
															'b52: {
																v206 = v136.wrapping_mul(8u32).wrapping_add(v202);
																v208 = (((base_on(&v201, (v175.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
																v214 = (((base_on(&v201, (v175.wrapping_add(((v208.wrapping_add(128u32.wrapping_mul(v206)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																if ((!((v214 != 0u32)))) {
																	(v225, v226) = (v203, v204);
																	break 'b52;
																} else {
																	v231 = any(&v201);
																	if v231 {
																		'b67: {
																			v237 = (((v89.wrapping_add((((2u32.wrapping_add(v202) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v238 = ie1a04c412fb097b9(cx, fp.wrapping_add(24064), v201[0], v201[1], v75, v237);
																			v240 = (((v238.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																			v241 = (v240 == 810440018u32);
																			if v241 {
																				v245 = (((v238.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
																				v247 = (((v238.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																				if ((v245 < v247)) {
																					v251 = v245;
																					break 'b67;
																				} else {
																					v251 = v247;
																					break 'b67;
																				}
																			} else {
																				v251 = 0u32;
																				break 'b67;
																			}
																		}
																		'b75: {
																			if v241 {
																				v256 = (((v238.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
																				v259 = v256;
																				break 'b75;
																			} else {
																				v259 = 0u32;
																				break 'b75;
																			}
																		}
																		'b82: {
																			v261 = 384u32.wrapping_add(8u32.wrapping_mul(v202));
																			v264 = v178.wrapping_add(((v261.wrapping_add(4u32) as u64)));
																			v265 = (((v264 as u64)) as *const u32).read_unaligned();
																			if ((v259 > 0u32)) {
																				v268 = bsl_r(v201, splat(if true { u32::MAX } else { 0 }), v203);
																				v271 = v268;
																				break 'b82;
																			} else {
																				v271 = v203;
																				break 'b82;
																			}
																		}
																		'b91: {
																			if ((v251 > v265)) {
																				v274 = bsl_r(v201, splat(if true { u32::MAX } else { 0 }), v204);
																				v277 = v274;
																				break 'b91;
																			} else {
																				v277 = v204;
																				break 'b91;
																			}
																		}
																		if ((v137 == 2u32)) {
																			(((v178.wrapping_add(((v261 as u64))) as u64)) as *mut u32).write_unaligned(v265);
																			(((v264 as u64)) as *mut u32).write_unaligned(v251);
																			(v225, v226) = (v271, v277);
																			break 'b52;
																		} else {
																			(v225, v226) = (v271, v277);
																			break 'b52;
																		}
																	} else {
																		(v225, v226) = (v203, v204);
																		break 'b52;
																	}
																}
															}
															v227 = bic_r(v201, v130);
															v228 = any(&v227);
															if v228 {
																v286 = v202.wrapping_add(1u32);
																if v228 {
																	if ((v286 < 8u32)) {
																		(v201, v202, v203, v204) = (v227, v286, v225, v226);
																		continue 'l46;
																	} else {
																		(v218, v219) = (v225, v226);
																		break 'b47;
																	}
																} else {
																	(v218, v219) = (v225, v226);
																	break 'b47;
																}
															} else {
																(v218, v219) = (v225, v226);
																break 'b47;
															}
														}
													} else {
														(v218, v219) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
														break 'b47;
													}
												}
												v220 = bic_r(v131, v130);
												v221 = any(&v220);
												if v221 {
													if ((v137 == 2u32)) {
														break 'b20;
													} else {
														if v221 {
															'b74: {
																v299 = v218;
																v300 = and_r(v220, v299);
																v301 = any(&v300);
																if v301 {
																	(((v185 as u64)) as *mut u32).write_unaligned(2u32);
																	v307 = v300;
																	break 'b74;
																} else {
																	v307 = v50;
																	break 'b74;
																}
															}
															v308 = bic_r(v220, v307);
															v309 = bic_r(v308, v130);
															v310 = any(&v309);
															if v310 {
																'b89: {
																	v312 = v178.wrapping_add(364u64);
																	v313 = (((v312 as u64)) as *const u32).read_unaligned();
																	if ((v313 == 1u32)) {
																		v317 = v178.wrapping_add(372u64);
																		v318 = (((v317 as u64)) as *const u32).read_unaligned();
																		(((v317 as u64)) as *mut u32).write_unaligned(0u32);
																		if ((v318 != 0u32)) {
																			v331 = v178.wrapping_add(368u64);
																			(((v331 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v318));
																			v328 = v309;
																			break 'b89;
																		} else {
																			(((v312 as u64)) as *mut u32).write_unaligned(2u32);
																			v328 = v309;
																			break 'b89;
																		}
																	} else {
																		'b90: {
																			(((v312 as u64)) as *mut u32).write_unaligned(0u32);
																			v324 = ceq_r(v219, R([vdupq_n_u32(0); 2]));
																			v325 = and_r(v309, v324);
																			v326 = any(&v325);
																			if v326 {
																				(((v185 as u64)) as *mut u32).write_unaligned(1u32);
																				v338 = orr_r(v307, v325);
																				v341 = v338;
																				break 'b90;
																			} else {
																				v341 = v307;
																				break 'b90;
																			}
																		}
																		v342 = bic_r(v309, v341);
																		v343 = bic_r(v342, v130);
																		v328 = v343;
																		break 'b89;
																	}
																}
																v329 = any(&v328);
																if v329 {
																	v345 = (((v179 as u64)) as *const u32).read_unaligned();
																	if ((v345 >= 1024u32)) {
																		(((v185 as u64)) as *mut u32).write_unaligned(1u32);
																		{ let mut b = bits(&v328); if b != 0 { let a = [(v191 as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
																		(((v101 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 6u32)));
																		break 'b20;
																	} else {
																		if v329 {
																			v355 = (((v179 as u64)) as *const u32).read_unaligned();
																			(((v179 as u64)) as *mut u32).write_unaligned(v355.wrapping_add(1u32));
																			break 'b20;
																		} else {
																			break 'b20;
																		}
																	}
																} else {
																	break 'b20;
																}
															} else {
																break 'b20;
															}
														} else {
															break 'b20;
														}
													}
												} else {
													break 'b20;
												}
											} else {
												break 'b20;
											}
										}
									} else {
										break 'b20;
									}
								}
							}
						} else {
							break 'b20;
						}
					}
					v141 = bic_r(v131, v130);
					v142 = any(&v141);
					if v142 {
						v361 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v362 = ie1a04c412fb097b9(cx, fp.wrapping_add(24064), v141[0], v141[1], v75, v361);
						v364 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v366 = 320u32.wrapping_add(4u32.wrapping_mul(v364));
						v367 = v366.wrapping_add(4u32);
						v369 = (((v100.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						if ((v367 <= v369)) {
							'b39: {
								v374 = (((v89.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v375 = ie1a04c412fb097b9(cx, fp.wrapping_add(24064), v141[0], v141[1], v75, v374);
								v377 = v375.wrapping_add(((v366 as u64)));
								v379 = (((v362.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v380 = (v379 != 0u32);
								if v380 {
									v384 = (((v362.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									v385 = (v384 == 0u32);
									v388 = v385;
									break 'b39;
								} else {
									v388 = v380;
									break 'b39;
								}
							}
							v389 = splat(if v388 { u32::MAX } else { 0 });
							v390 = bic_r(v141, v389);
							v392 = (words2(bsl_r(v390, splat(0u32 as u32), splat(1u32 as u32)))[first(&v141) & 7] as u32);
							(((v377 as u64)) as *mut u32).write_unaligned(v392);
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
			} else {
				return ;
			}
		}
	}
}

/// `delta_first`, called.
pub(super) unsafe extern "C" fn i7ae4700ab417ae6a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `merge_encwords_items_n`, called.
pub(super) unsafe extern "C" fn i7b0159872e47f301(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u64;
	let mut v53: u32;
	let mut v59: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		i74b7b1a1f67c88e7(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, a1, a2, false);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(32768), v2[0], v2[1], v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v30);
		v33 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		ieb1dad3b55a1a739(cx, fp.wrapping_add(32768), v2[0], v2[1], v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v47 = (((v40.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v51 = (((v35 as u64)) as *const u64).read_unaligned();
		v53 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v53 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			if ((v49 != 0u32)) {
				v64 = (((v45.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v59 = v64;
				break 'b3;
			} else {
				v59 = 0u32;
				break 'b3;
			}
		}
	}
	return v59;
}

