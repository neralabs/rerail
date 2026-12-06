//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_sketch_items_n`, called.
pub(super) unsafe extern "C" fn i35453d1fe7a7ac79(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v44: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u32;
	'b3: {
		v3 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(14336);
		i5aa7c7ab235f9096(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, a1, a2, true);
		v13 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v17 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(26112), v3[0], v3[1], v21, v17);
		v24 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			v37 = (fp as u64).wrapping_add(26112);
			core::ptr::copy((v10 as u64) as *const u8, (v37 as u64) as *mut u8, 216);
			v39 = (fp as u64).wrapping_add(26296);
			v40 = (((v39 as u64)) as *const u64).read_unaligned();
			v42 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `rr_next`, called.
pub(super) unsafe extern "C" fn i35808b85f1c592eb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i00809f5489442ba4(cx, fp.wrapping_add(1536), v0[0], v0[1], v8, v9, v10, a2[0], a2[1]);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i5c6927497ad6456b(cx, fp.wrapping_add(1536), v0[0], v0[1], v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `ch_item_reads`, called.
pub(super) unsafe extern "C" fn i35df326d83500e54(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v19: bool;
	let mut v21: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v33: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v48: bool;
	let mut v57: bool;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: R<2>;
	let mut v112: u32;
	let mut v114: u32;
	let mut v117: u32;
	'b3: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v19 = false;
		v21 = 2560u32.wrapping_add(24u32.wrapping_mul(a2));
		v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = (fp as u64).wrapping_add(1792);
		v33 = (((a0.wrapping_add(((v21.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
		(((v29 as u64)) as *mut u32).write_unaligned(v33);
		v36 = (((a0.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(((v21.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v42 = v36.wrapping_add(168u32.wrapping_mul(v40));
		v47 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v24)) as u64))) as u64)) as *const u32).read_unaligned();
		v48 = i3e4d16d68653ff74(cx, fp.wrapping_add(4096), v3[0], v3[1], a0, v47, a3);
		if v48 {
			v57 = true;
			break 'b3;
		} else {
			'b7: {
				v51 = (((v29 as u64)) as *const u32).read_unaligned();
				v52 = i25e6d75e9312c6d2(cx, fp.wrapping_add(4096), v3[0], v3[1], a0, v42, v51);
				v53 = v28.wrapping_sub(v52);
				v54 = (((v29 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v54)) {
					(v59, v60, v61, v62) = (0u32, v53, v11, v19);
					'l6: loop {
						'b13: {
							'b12: {
								v64 = v42.wrapping_add(168u32.wrapping_mul(v59));
								v68 = (((a0.wrapping_add(((v64.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
								v72 = (((a0.wrapping_add(((v64.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v68 > 0u32)) {
									v87 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v24.wrapping_add(v60))) as u64))) as u64)) as *const u32).read_unaligned();
									v88 = i3e4d16d68653ff74(cx, fp.wrapping_add(4096), v3[0], v3[1], a0, v87, a3);
									if v88 {
										v91 = orr_r(v61, v3);
										(v103, v104, v105) = (v91, v60, true);
										break 'b13;
									} else {
										break 'b12;
									}
								} else {
									break 'b12;
								}
							}
							v100 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v24.wrapping_add(v60).wrapping_add(v68))) as u64))) as u64)) as *const u32).read_unaligned();
							v101 = i3e4d16d68653ff74(cx, fp.wrapping_add(4096), v3[0], v3[1], a0, v100, a3);
							if v101 {
								v109 = orr_r(v61, v3);
								(v103, v104, v105) = (v109, v60, true);
								break 'b13;
							} else {
								v112 = v60.wrapping_add(v68.wrapping_add(v72));
								(v103, v104, v105) = (v61, v112, v62);
								break 'b13;
							}
						}
						v106 = bic_r(v3, v103);
						v107 = any(&v106);
						if v107 {
							v114 = v59.wrapping_add(1u32);
							if v107 {
								v117 = (((v29 as u64)) as *const u32).read_unaligned();
								if ((v114 < v117)) {
									(v59, v60, v61, v62) = (v114, v104, v103, v105);
									continue 'l6;
								} else {
									(v75, v76) = (v103, v105);
									break 'b7;
								}
							} else {
								(v75, v76) = (v103, v105);
								break 'b7;
							}
						} else {
							(v75, v76) = (v103, v105);
							break 'b7;
						}
					}
				} else {
					(v75, v76) = (v11, v19);
					break 'b7;
				}
			}
			v77 = bic_r(v3, v75);
			v78 = if any(&v77) { false } else { v76 };
			v57 = v78;
			break 'b3;
		}
	}
	return v57;
}

/// `k0_pass_header_items_inner`, called.
pub(super) unsafe extern "C" fn i35e4a1cd4dc91970(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i8de33ad058794304(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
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

/// `phase_encwords`, called.
pub(super) unsafe extern "C" fn i361ef07aa586b397(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v168: u64;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v116: R<4>;
	let mut v120: R<4>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v159: R<4>;
	let mut v163: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<4>;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	v2 = k;
	v21 = add64(a0, splat64(248u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(308u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32_o(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 2]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v91 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v92 = and_r(v29, v91);
				v93 = any(&v92);
				if v93 {
					v97 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
					v98 = lda_u64(v21, v92);
					v99 = lda_u32(v23, v92);
					v100 = add_r(v99, splat(64u32 as u32));
					v106 = lda_u32(add64(v98, cat_w(add_r(add_r(v100, mul_r(v97, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
					v108 = cle_r(v106, a2);
					v109 = and_r(v92, v108);
					v110 = bic_r(v92, v108);
					v111 = bsl_r(v109, v97, v31);
					v112 = bsl_r(v110, v97, v30);
					(v29, v30, v31) = (v92, v112, v111);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32_o(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 2]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32_o(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32_o(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32_o(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32_o(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32_o(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32_o(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v72 = sub_r(a2, v71);
			v73 = fla((fp as u64).wrapping_add(14592), 4);
			v168 = (fp as u64).wrapping_add(14592);
			v75 = ceq_r(v51, splat(1u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = bsl_r(v76, v56, splat(0u32 as u32));
			v79 = ceq_r(v51, splat(2u32 as u32));
			v80 = bic_r(v2, v79);
			v81 = bsl_r(v80, v61, splat(0u32 as u32));
			v82 = fla((fp as u64).wrapping_add(15616), 4);
			v83 = (l64(v21)[first(&v2) & 7] as u64);
			v85 = eq64(v21, splat64(v83 as u64));
			v86 = bic_r(v2, v85);
			v87 = any(&v86);
			if v87 {
				ia0e134d241124dc3(cx, fp.wrapping_add(18432), v2[0], v2[1], v21[0], v21[1], v21[2], v21[3], v77[0], v77[1], v81[0], v81[1], v66[0], v66[1]);
				v116 = fla((fp as u64).wrapping_add(23552), 4);
				cpyw((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			} else {
				i47740d06f0626428(cx, fp.wrapping_add(18432), v2[0], v2[1], v83, v77[0], v77[1], v81[0], v81[1], v66[0], v66[1]);
				v120 = fla((fp as u64).wrapping_add(23552), 4);
				cpyw((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			}
		}
		'b14: {
			cpyw((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(15616), &v2, 32);
			v124 = and_r(v2, v75);
			v125 = any(&v124);
			if v125 {
				'b15: {
					v127 = fla((fp as u64).wrapping_add(16640), 4);
					v128 = (l64(v21)[first(&v124) & 7] as u64);
					v130 = eq64(v21, splat64(v128 as u64));
					v131 = bic_r(v124, v130);
					v132 = any(&v131);
					if v132 {
						ieaba557a0fc3cdd4(cx, fp.wrapping_add(18432), v124[0], v124[1], v21[0], v21[1], v21[2], v21[3], v56[0], v56[1], v61[0], v61[1]);
						v159 = fla((fp as u64).wrapping_add(23552), 4);
						cpyw((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					} else {
						i23b257954309ade4(cx, fp.wrapping_add(18432), v124[0], v124[1], v128, v56[0], v56[1], v61[0], v61[1]);
						v163 = fla((fp as u64).wrapping_add(23552), 4);
						cpyw((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					}
				}
				cpyw((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(16640), &v124, 32);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v136 = ceq_r(v46, splat(0u32 as u32));
		v137 = bic_r(v2, v136);
		v139 = add_r(v41, bsl_r(v137, splat(56u32 as u32), splat(48u32 as u32)));
		v142 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
		v145 = lda_u32_o(add64(a1, cat_w(v139, R([vdupq_n_u32(0); 2]))), v2);
		v149 = lo::<2, 4>(add64(v142, mul64(sx64(v145), splat64((8i64 as i64) as u64))));
		v153 = add64(a1, cat_w(add_r(v149, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 2])));
		v155 = { let c0: R<2> = bsl_r(v80, splat(0u32 as u32), v61); i181f5ef5f78fd187(cx, fp.wrapping_add(18432), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v41[0], v41[1], v168, v46[0], v46[1], c0[0], c0[1], v72[0], v72[1]) };
		sta_u64_o(v153, v2, v155);
		return ;
	}
}

/// `wave_filter_scan_items_inner`, called.
pub(super) unsafe extern "C" fn i365e98022369f1b1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i8de33ad058794304(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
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

/// `shape_ix_key`, called.
pub(super) unsafe extern "C" fn i3672689afc6cc853(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v29: u32;
	let mut v31: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<4>;
	let mut v50: R<2>;
	let mut v55: u32;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a2)[first(&v0) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
			v27 = lda_u32(add64(a0, splat64(((v23.wrapping_add(4u32) as u64)) as u64)), v0);
			(v33, v34) = (v0, 0u32);
			'l3: loop {
				v35 = any(&v33);
				if v35 {
					v38 = clt_r(splat(v34 as u32), v27);
					v39 = and_r(v33, v38);
					v40 = any(&v39);
					if v40 {
						v45 = add64(a2, splat64((((v34 as u64)).wrapping_mul(4u64)) as u64));
						v50 = lda_u8(add64(a0, splat64(((v23.wrapping_add(8u32).wrapping_add(v34) as u64)) as u64)), v39);
						sta_u32(v45, v39, v50);
						if v40 {
							v55 = v34.wrapping_add(1u32);
							(v33, v34) = (v39, v55);
							continue 'l3;
						} else {
							v31 = v27;
							break 'b4;
						}
					} else {
						v31 = v27;
						break 'b4;
					}
				} else {
					v31 = v27;
					break 'b4;
				}
			}
		} else {
			v29 = i9b022286df6ff2ac(cx, fp.wrapping_add(0), v0[0], v0[1], v11, a1, v15);
			v31 = splat(v29 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `probe_built`, called.
pub(super) unsafe extern "C" fn i36bacb73309a9a06(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: R<4>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v32: R<4>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v42: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v92: R<2>;
	'b3: {
		v2 = k;
		v94 = fla((fp as u64).wrapping_add(0), 4);
		v95 = (fp as u64).wrapping_add(0);
		v96 = a4.wrapping_sub(v95);
		v97 = add64(v94, splat64(v96 as u64));
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v15 = 0u32;
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v18 = ceq_r(a3, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = if26c00aad70d2d82(cx, fp.wrapping_add(12800), v19[0], v19[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			(v25, v26) = (v19, v22);
			break 'b3;
		} else {
			(v25, v26) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v27 = bic_r(v2, v25);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39) = (v27, a1, splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v40 = any(&v34);
					if v40 {
						v45 = cne_r(v35, splat(4294967295u32 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((fp as u64).wrapping_add(7168), 80);
								v51 = fla((fp as u64).wrapping_add(9728), 80);
								v52 = (l64(a0)[first(&v46) & 7] as u64);
								v54 = eq64(a0, splat64(v52 as u64));
								v55 = bic_r(v46, v54);
								v56 = any(&v55);
								if v56 {
									iad622de0e857b3e1(cx, fp.wrapping_add(12800), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], v35[0], v35[1]);
									v60 = fla((fp as u64).wrapping_add(21504), 80);
									cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								} else {
									icca6e903cb52d6e0(cx, fp.wrapping_add(12800), v46[0], v46[1], v52, v35[0], v35[1]);
									v64 = fla((fp as u64).wrapping_add(21504), 80);
									cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(9728), &v46, 80);
								v69 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v71 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v73 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v74 = bsl_r(v46, v69, v36);
								v75 = bsl_r(v46, v71, v37);
								v76 = bsl_r(v46, v73, v38);
								v78 = bsl_w(v46, add64(v39, splat64(1u64 as u64)), v39);
								v79 = i50f054267057617d(cx, fp.wrapping_add(12800), v46[0], v46[1], v50[0], v50[1], v50[2], v50[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
								v81 = ceq_r(v79, R([vdupq_n_u32(0); 2]));
								v82 = and_r(v46, v81);
								v83 = any(&v82);
								if v83 {
									v86 = cat_w(sub_r(v75, v74), R([vdupq_n_u32(0); 2]));
									v87 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									{ let v: R<4> = add64(v87, v86); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v82, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v82, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v92 = bic_r(v46, v25);
							(v34, v35, v36, v37, v38, v39) = (v92, v76, v74, v75, v76, v78);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_w(v27, v39, v26);
				v32 = v42;
				break 'b7;
			}
		} else {
			v32 = v26;
			break 'b7;
		}
	}
	return v32;
}

/// `po_price`, called.
pub(super) unsafe extern "C" fn i36d72526339a37e1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v4: R<2>;
	let mut v15: R<2>;
	let mut v20: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v324: u64;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v318: u64;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v319: u64;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v111: R<4>;
	let mut v320: u64;
	let mut v112: R<4>;
	let mut v321: u64;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v322: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v167: R<4>;
	let mut v168: bool;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v203: R<2>;
	let mut v206: R<4>;
	let mut v209: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v328: u64;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v241: R<2>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v329: u64;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v261: R<4>;
	let mut v274: R<2>;
	let mut v277: R<4>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<4>;
	let mut v262: R<4>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v295: R<4>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	'b3: {
		v4 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v20 = 0u64;
		v28 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a1 as u64)) as *const u64).read_unaligned();
		v32 = fla((fp as u64).wrapping_add(11520), 4);
		v324 = (fp as u64).wrapping_add(11520);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v34 = fla((fp as u64).wrapping_add(11776), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v36 = fla((fp as u64).wrapping_add(12032), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v38 = fla((fp as u64).wrapping_add(12288), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v40 = fla((fp as u64).wrapping_add(12544), 4);
		{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v42 = fla((fp as u64).wrapping_add(12800), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v44 = fla((fp as u64).wrapping_add(12928), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v46 = i2367dac72ab7dc78(cx, fp.wrapping_add(19456), v4[0], v4[1], a0, a1, a2[0], a2[1]);
		v47 = fla((fp as u64).wrapping_add(13312), 4);
		v318 = (fp as u64).wrapping_add(13312);
		v48 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i59c715fd97416def(cx, fp.wrapping_add(19456), v4[0], v4[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v318) };
		v49 = fla((fp as u64).wrapping_add(14080), 4);
		v319 = (fp as u64).wrapping_add(14080);
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v4, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v51 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ief7c1aa594545ee6(cx, fp.wrapping_add(19456), v4[0], v4[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v319) };
		v52 = v30.wrapping_add(1448u32);
		v54 = add_r(splat(v52 as u32), mul_r(splat(4u32 as u32), a2));
		v56 = add64(splat64(v28 as u64), cat_w(v54, R([vdupq_n_u32(0); 2])));
		v57 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v4, v54), 1);
		v58 = ceq_r(v57, v48);
		v59 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v4, v54), 1);
		v61 = cne_r(v51, splat(4294967295u32 as u32));
		v62 = bic_r(v4, v61);
		v65 = ceq_r(v59, orr_r(v48, bsl_r(v62, splat(0u32 as u32), splat(2147483648u32 as u32))));
		v66 = v30.wrapping_add(936u32);
		v68 = add_r(splat(v66 as u32), mul_r(splat(8u32 as u32), a2));
		v71 = ldg_u64_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v4, v68), 1);
		v72 = i148ddf907e37b5dd(cx, fp.wrapping_add(19456), v4[0], v4[1], a0, a1, a2[0], a2[1]);
		v73 = ceq_r(v72, R([vdupq_n_u32(0); 2]));
		v74 = v73;
		v75 = and_r(v4, v74);
		v76 = any(&v75);
		if v76 {
			v78 = ia132ce68718e40fb(cx, fp.wrapping_add(19456), v75[0], v75[1], a0, a1, a2[0], a2[1]);
			v79 = id352736a5760e888(cx, fp.wrapping_add(19456), v75[0], v75[1], v31, v78[0], v78[1], v78[2], v78[3]);
			v80 = bsl_r(v75, v79, v73);
			v83 = v80;
			break 'b3;
		} else {
			v83 = v73;
			break 'b3;
		}
	}
	'b6: {
		v84 = v83;
		v85 = and_r(v4, v84);
		v86 = any(&v85);
		if v86 {
			{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v89 = v58;
			v90 = and_r(v85, v89);
			v91 = bic_r(v85, v89);
			v93 = lt64(v71, splat64(65536u64 as u64));
			v94 = bic_r(v90, v93);
			{ let v: R<4> = bsl_w(v91, splat64(65536u64 as u64), bsl_w(v94, splat64(65536u64 as u64), v71)); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v = orr_r(bsl_r(v91, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v101 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			{ let v: R<4> = v101; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v85, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v103 = fla((fp as u64).wrapping_add(17920), 4);
			cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v85, 48);
			v107 = v85;
			break 'b6;
		} else {
			v107 = v15;
			break 'b6;
		}
	}
	v108 = bic_r(v4, v107);
	v109 = any(&v108);
	if v109 {
		'b11: {
			v111 = fla((fp as u64).wrapping_add(15360), 4);
			v320 = (fp as u64).wrapping_add(15360);
			v112 = fla((fp as u64).wrapping_add(15616), 4);
			v321 = (fp as u64).wrapping_add(15616);
			v113 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); icfee5ea11fbc9ff6(cx, fp.wrapping_add(19456), v108[0], v108[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], v320, v321) };
			v114 = ceq_r(v113, splat(4294967295u32 as u32));
			v115 = v114;
			v116 = and_r(v108, v115);
			v117 = any(&v116);
			if v117 {
				v120 = i07b779c336ed31fb(cx, fp.wrapping_add(19456), v116[0], v116[1], a0, a1, a2[0], a2[1]);
				v121 = i2367dac72ab7dc78(cx, fp.wrapping_add(19456), v116[0], v116[1], a0, a1, a2[0], a2[1]);
				v122 = i89c520f2b19b165a(cx, fp.wrapping_add(19456), v116[0], v116[1], v31, v120[0], v120[1], v120[2], v120[3], v121[0], v121[1]);
				v124 = bsl_r(v116, cne_r(v122, splat(4294967295u32 as u32)), v114);
				v127 = v124;
				break 'b11;
			} else {
				v127 = v114;
				break 'b11;
			}
		}
		v128 = v127;
		v129 = and_r(v108, v128);
		v130 = fla((fp as u64).wrapping_add(17920), 4);
		cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v129, 48);
		v132 = orr_r(v107, v129);
		v133 = bic_r(v108, v132);
		v134 = any(&v133);
		if v134 {
			'b16: {
				v136 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v138 = cne_r(v136, splat(4294967295u32 as u32));
				v139 = and_r(v133, v138);
				v140 = bic_r(v133, v138);
				v141 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v142 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v143 = bsl_r(v140, v142, v141);
				v144 = fla((fp as u64).wrapping_add(13568), 4);
				v322 = (fp as u64).wrapping_add(13568);
				v145 = i1e3e3ceafd9b5f29(cx, fp.wrapping_add(19456), v133[0], v133[1], v46[0], v46[1], v48[0], v48[1], v322);
				{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v133, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v147 = i60ee7c0e99f8bb26(cx, fp.wrapping_add(19456), v133[0], v133[1], a0, v143[0], v143[1], 0u64, 0u32);
				{ let v: R<4> = v147; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v133, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v133, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v149 = and_r(v133, v61);
				v150 = bic_r(v133, v61);
				v151 = any(&v149);
				if v151 {
					v154 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v155 = cat_w(v154, R([vdupq_n_u32(0); 2]));
					v156 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v160 = orr_r(v145, shlv64(v155, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v156), R([vdupq_n_u32(0); 2]))), splat(63))));
					v161 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v162 = add_r(v161, splat(1u32 as u32));
					v163 = add64(v32, splat64(1024u64 as u64));
					v164 = { let c0: R<4> = splat64(a0 as u64); i36bacb73309a9a06(cx, fp.wrapping_add(19456), v149[0], v149[1], c0[0], c0[1], c0[2], c0[3], v143[0], v143[1], v160[0], v160[1], v160[2], v160[3], v162[0], v162[1], v324.wrapping_add(1024u64)) };
					v167 = v164;
					break 'b16;
				} else {
					v167 = splat64(v20 as u64);
					break 'b16;
				}
			}
			'b19: {
				v168 = any(&v150);
				if v168 {
					v170 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v171 = add64(v32, splat64(1024u64 as u64));
					v172 = { let c0: R<4> = splat64(a0 as u64); i36bacb73309a9a06(cx, fp.wrapping_add(19456), v150[0], v150[1], c0[0], c0[1], c0[2], c0[3], v143[0], v143[1], v145[0], v145[1], v145[2], v145[3], v170[0], v170[1], v324.wrapping_add(1024u64)) };
					v173 = bsl_w(v150, v172, v167);
					v176 = v173;
					break 'b19;
				} else {
					v176 = v167;
					break 'b19;
				}
			}
			'b24: {
				{ let v: R<4> = v176; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v133, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v133, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				v178 = i148ddf907e37b5dd(cx, fp.wrapping_add(19456), v133[0], v133[1], a0, a1, a2[0], a2[1]);
				v180 = ceq_r(v178, R([vdupq_n_u32(0); 2]));
				v181 = and_r(v133, v180);
				v182 = any(&v181);
				if v182 {
					'b25: {
						{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v181, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v181, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = splat(5u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v181, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v186 = v58;
						v187 = and_r(v181, v186);
						v188 = any(&v187);
						if v188 {
							v196 = lt64(v71, splat64(65536u64 as u64));
							v197 = bic_r(v187, v196);
							{ let v: R<4> = bsl_w(v197, splat64(65536u64 as u64), v71); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v187, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v187, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							{ let v = splat(7u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v187, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							break 'b25;
						} else {
							break 'b25;
						}
					}
					v203 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					{ let v = orr_r(v203, splat(128u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v181, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v206 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					{ let v: R<4> = v206; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v181, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v181, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v181, 48);
					v209 = orr_r(v132, v181);
					v191 = v209;
					break 'b24;
				} else {
					v191 = v132;
					break 'b24;
				}
			}
			v192 = bic_r(v133, v191);
			v193 = any(&v192);
			if v193 {
				'b32: {
					v211 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					v212 = fla((fp as u64).wrapping_add(16384), 4);
					v328 = (fp as u64).wrapping_add(16384);
					v213 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); ifa9151906b6809a3(cx, fp.wrapping_add(19456), v192[0], v192[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], v143[0], v143[1], v48[0], v48[1], v211[0], v211[1], v211[2], v211[3], v328) };
					v214 = v65;
					v215 = bic_r(v192, v214);
					{ let v: R<4> = bsl_w(v215, v213, v71); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v192, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v192, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v218 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					{ let v = bsl_r(v215, v218, splat(7u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v192, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v221 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v223 = cne_r(v221, splat(0u32 as u32));
					v224 = and_r(v192, v223);
					v225 = any(&v224);
					if v225 {
						'b33: {
							v228 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v230 = lt64(splat64(65536u64 as u64), v228);
							v231 = and_r(v224, v230);
							v232 = any(&v231);
							if v232 {
								{ let v: R<4> = splat64(65536u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v231, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v231, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v241 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						{ let v = orr_r(v241, splat(128u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v224, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b32;
					} else {
						break 'b32;
					}
				}
				'b38: {
					v235 = and_r(v192, v61);
					v236 = any(&v235);
					if v236 {
						v247 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
						v248 = fla((fp as u64).wrapping_add(17152), 4);
						v329 = (fp as u64).wrapping_add(17152);
						v249 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i59c715fd97416def(cx, fp.wrapping_add(19456), v235[0], v235[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v51[0], v51[1], v247[0], v247[1], v247[2], v247[3], v329) };
						v251 = add_r(splat(v52 as u32), mul_r(splat(4u32 as u32), v51));
						v254 = ldg_u32_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v235, v251), 1);
						v256 = ceq_r(v254, v249);
						v257 = and_r(v235, v256);
						v258 = any(&v257);
						if v258 {
							v274 = add_r(splat(v66 as u32), mul_r(splat(8u32 as u32), v51));
							v277 = ldg_u64_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v257, v274), 1);
							v279 = lt64(v277, splat64(65536u64 as u64));
							v280 = bic_r(v257, v279);
							v282 = bsl_w(v257, bsl_w(v280, splat64(65536u64 as u64), v277), splat64(65536u64 as u64));
							v261 = v282;
							break 'b38;
						} else {
							v261 = splat64(65536u64 as u64);
							break 'b38;
						}
					} else {
						v261 = splat64(65536u64 as u64);
						break 'b38;
					}
				}
				'b41: {
					v262 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
					v263 = ge64(splat64(4294967295u64 as u64), v262);
					v266 = and_r(v263, ge64(splat64(4294967295u64 as u64), v261));
					v267 = and_r(v192, v266);
					v269 = shr64(mul64(v262, v261), (16u64 as u32) % 64);
					v270 = bic_r(v192, v267);
					v271 = any(&v270);
					if v271 {
						v286 = ge64(v262, v261);
						v287 = bic_r(v270, v286);
						v288 = bsl_w(v287, v261, v262);
						v289 = bsl_w(v287, v262, v261);
						v291 = { let c0: R<4> = shr64(v288, (16u64 as u32) % 64); i4ff0ee04162d288b(cx, fp.wrapping_add(20992), v270[0], v270[1], c0[0], c0[1], c0[2], c0[3], v289[0], v289[1], v289[2], v289[3]) };
						v292 = bsl_w(v270, v291, v269);
						v295 = v292;
						break 'b41;
					} else {
						v295 = v269;
						break 'b41;
					}
				}
				'b44: {
					{ let v: R<4> = v295; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v192, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v192, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v297 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v299 = cne_r(v297, splat(0u32 as u32));
					v300 = bic_r(v192, v299);
					v301 = any(&v300);
					if v301 {
						v303 = i5769674f6597fec4(cx, fp.wrapping_add(19456), v300[0], v300[1], a0, a1, a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], v213[0], v213[1], v213[2], v213[3]);
						v304 = bsl_w(v300, v303, splat64(18446744073709551615u64 as u64));
						v307 = v304;
						break 'b44;
					} else {
						v307 = splat64(18446744073709551615u64 as u64);
						break 'b44;
					}
				}
				'b47: {
					v309 = ne64(v307, splat64(18446744073709551615u64 as u64));
					v310 = and_r(v192, v309);
					v311 = any(&v310);
					if v311 {
						{ let v: R<4> = v307; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v310, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v310, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						break 'b47;
					} else {
						break 'b47;
					}
				}
				cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v192, 48);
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

/// `k0_pass_keep`'s chunk of every lane.
pub(super) unsafe fn i36e271d2ecbbf27c(cx: Cx) {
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
	i9a8cac3cd0106629(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `wave_retract_write_items`'s chunk of every lane.
pub(super) unsafe fn i374ed565f8c5ad49(cx: Cx) {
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
	ibe168f279ff7b95a(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wave_retract_header_items`'s chunk of every lane.
pub(super) unsafe fn i3794ea9899688c5e(cx: Cx) {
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
	i8e94b2a2d896ed1a(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `k0_pass_stmts_items_inner`, called.
pub(super) unsafe extern "C" fn i379f507e1ba2bc09(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i8de33ad058794304(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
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
								v142 = i3f729db617e2a451(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `clif_rel_key_mix`, called.
pub(super) unsafe extern "C" fn i37a17a5977486fba(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
	v14 = orr_r(v12, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v15 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
	v17 = orr_r(v15, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v27 = eor_r(v23, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v29 = eor_r(v25, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v31 = eor_r(v27, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

/// `wv_end`, called.
pub(super) unsafe extern "C" fn i37db14fe5962d767(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v20: u32;
	let mut v26: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: bool;
	let mut v43: bool;
	let mut v41: bool;
	let mut v50: u32;
	let mut v47: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v87: bool;
	let mut v95: u64;
	let mut v96: u32;
	let mut v100: u32;
	let mut v105: u32;
	let mut v119: u32;
	let mut v130: u32;
	let mut v144: u32;
	let mut v142: u32;
	let mut v156: u32;
	let mut v147: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v26 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = ib7895ca422e7f5ad(cx, fp.wrapping_add(3584), v2[0], v2[1], a0, v33, a4);
		v36 = a0.wrapping_add(((v34 as u64)));
		v37 = (((v36 as u64)) as *const u32).read_unaligned();
		v38 = (v37 == 6u32);
		if v38 {
			v43 = v38;
			break 'b3;
		} else {
			v41 = (v37 == 8u32);
			v43 = v41;
			break 'b3;
		}
	}
	'b6: {
		if ((!v43)) {
			v50 = 4294967295u32;
			break 'b6;
		} else {
			v47 = (((v36 as u64)) as *const u32).read_unaligned();
			if ((v47 == 8u32)) {
				v50 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v53 = a0.wrapping_add(520u64);
					v54 = (((v53 as u64)) as *const u32).read_unaligned();
					v55 = 4u32.wrapping_mul(v33);
					v59 = (((a0.wrapping_add(((v54.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
					v63 = (((a0.wrapping_add(((v59.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v63 == 0u32)) {
						v66 = (((v53 as u64)) as *const u32).read_unaligned();
						v70 = (((a0.wrapping_add(((v66.wrapping_add(v55) as u64))) as u64)) as *const u32).read_unaligned();
						v74 = (((a0.wrapping_add(((v70.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v83, v84, v85, v86) = (v2, v74, v20, 4294967295u32);
						break 'b11;
					} else {
						v79 = (((a0.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v80 = i493c5b8bad199850(cx, fp.wrapping_add(3584), v2[0], v2[1], a1, v79);
						if ((v80 == 4294967295u32)) {
							(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
							break 'b11;
						} else {
							v95 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v80).wrapping_add(4u32))) as u64)));
							v96 = (((v95 as u64)) as *const u32).read_unaligned();
							if ((v96 == 4294967295u32)) {
								(v83, v84, v85, v86) = (v10, v20, 4294967293u32, v80);
								break 'b11;
							} else {
								v100 = (((v95 as u64)) as *const u32).read_unaligned();
								(v83, v84, v85, v86) = (v2, v100, v20, v80);
								break 'b11;
							}
						}
					}
				}
				v87 = any(&v83);
				if v87 {
					'b20: {
						if ((v84 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v84.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v87 {
									'b29: {
										if ((v86 != 4294967295u32)) {
											v119 = (((a0.wrapping_add(((v34.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v119 & 16777216u32)) != 0u32)) {
												'b34: {
													v130 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v86).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 == 4294967295u32)) {
														v144 = 4294967295u32;
														break 'b34;
													} else {
														v142 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v130).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v144 = v142;
														break 'b34;
													}
												}
												'b37: {
													if ((v144 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v144.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v147 = if any(&v83) { 4294967292u32 } else { v85 };
												v50 = v147;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v87 {
										v156 = if any(&v83) { v84.checked_rem(8u32).unwrap_or(0) } else { v85 };
										v50 = v156;
										break 'b6;
									} else {
										v50 = v85;
										break 'b6;
									}
								} else {
									v50 = v85;
									break 'b6;
								}
							}
						}
					}
					v105 = if any(&v83) { 4294967295u32 } else { v85 };
					v50 = v105;
					break 'b6;
				} else {
					v50 = v85;
					break 'b6;
				}
			}
		}
	}
	return v50;
}

/// `sk_varint`, called.
pub(super) unsafe extern "C" fn i37f125c53ea5f8cc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v19: u64;
	let mut v21: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v48: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v58: R<4>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v2) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v2, 0u32, splat64(0u64 as u64), splat64(v10 as u64), v4);
			'l3: loop {
				'b9: {
					v28 = if95332dc8d48f442(cx, fp.wrapping_add(1536), v23[0], v23[1], a0[0], a0[1], a0[2], a0[3]);
					v29 = v28;
					v31 = cat_w(and_r(v29, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
					v32 = (v24 as u64);
					v35 = bsl_w(v23, orr_r(v25, shl64(v31, (v32 as u32) % 64)), v25);
					v38 = ceq_r(and_r(v29, splat(128u32 as u32)), splat(0u32 as u32));
					v39 = and_r(v23, v38);
					v40 = bsl_w(v39, v35, v26);
					v41 = orr_r(v27, v39);
					v42 = bic_r(v23, v41);
					v43 = any(&v42);
					if v43 {
						v48 = v24.wrapping_add(7u32);
						if v43 {
							if ((v48 < 64u32)) {
								(v23, v24, v25, v26, v27) = (v42, v48, v35, v40, v41);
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
				v45 = bic_r(v2, v41);
				v46 = any(&v45);
				if v46 {
					sta_u8_o(add64(a0, splat64(16u64 as u64)), v45, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					v58 = bsl_w(v45, splat64(0u64 as u64), v40);
					v21 = v58;
					break 'b4;
				} else {
					v21 = v40;
					break 'b4;
				}
			}
		} else {
			v19 = i7b9561bbd04a08b0(cx, fp.wrapping_add(0), v2[0], v2[1], v12);
			v21 = splat64(v19 as u64);
			break 'b4;
		}
	}
	return v21;
}

/// `house_clear_items`'s chunk of every lane.
pub(super) unsafe fn i3858eb4e1a0eea39(cx: Cx) {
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
	i4f79283d70c02db0(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_run_walk`, called.
pub(super) unsafe extern "C" fn i389189090fc0dcc7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: bool, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v3: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<4>;
	let mut v193: u64;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v129: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	'b5: {
		v3 = k;
		v23 = add64(a0, splat64(208u64 as u64));
		v24 = fla((fp as u64).wrapping_add(13824), 56);
		cpy(at((fp as u64).wrapping_add(13824), iota(0), 56), l64(v23), &v3, 56);
		v26 = fla((fp as u64).wrapping_add(13876), 56);
		v27 = ld_u32(((fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
		v28 = ceq_r(v27, splat(2u32 as u32));
		v29 = v28;
		v30 = and_r(v3, v29);
		v31 = fla((fp as u64).wrapping_add(13868), 56);
		v32 = ld_u32(((fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
		v34 = and_r(v28, ceq_r(v32, splat(1u32 as u32)));
		v35 = v34;
		v36 = and_r(v3, v35);
		v37 = fla((fp as u64).wrapping_add(13864), 56);
		v38 = ld_u32(((fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
		v41 = and_r(v34, cne_r(v38, splat(0u32 as u32)));
		v42 = and_r(v3, v41);
		v43 = bic_r(v3, v42);
		v44 = any(&v43);
		if v44 {
			v46 = fla((fp as u64).wrapping_add(10752), 4);
			v193 = (fp as u64).wrapping_add(10752);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v43, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v48 = ifb2e3080bed74d6c(cx, fp.wrapping_add(13824), v43[0], v43[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v193);
			v50 = ceq_r(v48, splat(4294967295u32 as u32));
			v51 = and_r(v43, v50);
			v52 = orr_r(v42, v51);
			v53 = bic_r(v43, v52);
			v54 = any(&v53);
			if v54 {
				v60 = lda_u64(add64(a0, splat64(224u64 as u64)), v53);
				v61 = fla((fp as u64).wrapping_add(19456), 56);
				cpy(at((fp as u64).wrapping_add(19456), iota(0), 56), l64(v23), &v53, 56);
				v63 = ld_u64(((fp as u64).wrapping_add(19456)) as *const u8, iota(0), 56);
				v64 = fla((fp as u64).wrapping_add(19488), 56);
				v65 = ld_u32(((fp as u64).wrapping_add(19488)) as *const u8, iota(0), 56);
				v70 = lda_u32_o(add64(v63, mul64(cat_w(add_r(v65, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v53);
				v71 = iac68457e1027d9d1(cx, fp.wrapping_add(22016), v53[0], v53[1], a0[0], a0[1], a0[2], a0[3], v70[0], v70[1]);
				v73 = lda_u32(add64(v71, splat64(344u64 as u64)), v53);
				v74 = sub_r(v73, splat(1u32 as u32));
				v75 = i0946998f55ddd083(cx, fp.wrapping_add(13824), v53[0], v53[1], a0[0], a0[1], a0[2], a0[3]);
				v78 = lda_u32_o(add64(v60, cat_w(v48, R([vdupq_n_u32(0); 2]))), v53);
				(v81, v82, v83, v84, v85) = (v53, v78, v52, a6, a6);
				'l6: loop {
					'b11: {
						v86 = any(&v81);
						if v86 {
							v95 = cne_r(v82, splat(0u32 as u32));
							v96 = and_r(v81, v95);
							v97 = any(&v96);
							if v97 {
								'b16: {
									v100 = sub_r(v82, splat(1u32 as u32));
									v101 = i95a08468feb189b9(cx, fp.wrapping_add(13824), v96[0], v96[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v71[0], v71[1], v71[2], v71[3], v100[0], v100[1]);
									v102 = v101;
									v103 = and_r(v96, v102);
									v104 = any(&v103);
									if v104 {
										v108 = ne64(v75, splat64(0u64 as u64));
										v109 = and_r(v103, v108);
										v110 = any(&v109);
										if v110 {
											{ let mut b = bits(&v109); if b != 0 { let a = l64(add64(v75, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v114 = lda_u64(add64(v71, splat64(600u64 as u64)), v96);
									v115 = mul_r(splat(4u32 as u32), v100);
									v120 = lda_u32(add64(v71, add64(v114, cat_w(v115, R([vdupq_n_u32(0); 2])))), v96);
									v122 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v120.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v123 = and_r(v96, v122);
									v124 = bic_r(v96, v123);
									v125 = bic_r(v124, v83);
									v126 = any(&v125);
									if v126 {
										'b22: {
											cpy(at((fp as u64).wrapping_add(13824), iota(0), 56), l64(v23), &v125, 56);
											v133 = ld_u32(((fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
											v134 = ceq_r(v133, splat(4u32 as u32));
											v135 = v134;
											v136 = and_r(v125, v135);
											v137 = ld_u32(((fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
											v139 = and_r(v134, ceq_r(v137, splat(1u32 as u32)));
											v140 = v139;
											v141 = and_r(v125, v140);
											v142 = any(&v141);
											if v142 {
												v151 = i6df3337434839141(cx, fp.wrapping_add(13824), v141[0], v141[1], v71[0], v71[1], v71[2], v71[3], v100[0], v100[1], v74[0], v74[1]);
												v153 = lda_u32(add64(a0, splat64(256u64 as u64)), v141);
												v156 = bsl_r(v141, lt64s(cat_w(v153, R([vdupq_n_u32(0); 2])), v151), v139);
												v159 = v156;
												break 'b22;
											} else {
												v159 = v139;
												break 'b22;
											}
										}
										v160 = v159;
										v161 = and_r(v125, v160);
										v162 = orr_r(v123, v161);
										v163 = bic_r(v125, v162);
										v164 = bic_r(v163, v83);
										v165 = any(&v164);
										if v165 {
											v167 = i804f76506e182d70(cx, fp.wrapping_add(13824), v164[0], v164[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v71[0], v71[1], v71[2], v71[3], v100[0], v100[1]);
											v169 = ceq_r(v167, R([vdupq_n_u32(0); 2]));
											v170 = and_r(v164, v169);
											v171 = orr_r(v162, v170);
											v172 = bic_r(v164, v171);
											v173 = bic_r(v172, v83);
											v174 = any(&v173);
											if v174 {
												v178 = { let c0: R<2> = orr_r(v100, splat(2147483648u32 as u32)); let c1: R<2> = splat((1i64 as i32) as u32); i9d8e740170d946dc(cx, fp.wrapping_add(13824), v173[0], v173[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1], c1[0], c1[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v84[0], v84[1]) };
												v179 = bsl_r(v173, v178, v84);
												if a3 {
													v182 = bsl_r(v173, v178, v85);
													v183 = orr_r(v83, v173);
													(v145, v146, v147) = (v183, v179, v182);
													break 'b21;
												} else {
													(v145, v146, v147) = (v83, v179, v85);
													break 'b21;
												}
											} else {
												(v145, v146, v147) = (v83, v84, v85);
												break 'b21;
											}
										} else {
											(v145, v146, v147) = (v83, v84, v85);
											break 'b21;
										}
									} else {
										(v145, v146, v147) = (v83, v84, v85);
										break 'b21;
									}
								}
								v148 = bic_r(v96, v145);
								v149 = any(&v148);
								if v149 {
									v186 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v190 = lda_u32(add64(v60, cat_w(add_r(v186, v115), R([vdupq_n_u32(0); 2]))), v148);
									(v81, v82, v83, v84, v85) = (v148, v190, v145, v146, v147);
									continue 'l6;
								} else {
									(v88, v89, v90) = (v145, v146, v147);
									break 'b11;
								}
							} else {
								(v88, v89, v90) = (v83, v84, v85);
								break 'b11;
							}
						} else {
							(v88, v89, v90) = (v83, v84, v85);
							break 'b11;
						}
					}
					v91 = bic_r(v53, v88);
					v92 = bsl_r(v91, v89, v90);
					v57 = v92;
					break 'b5;
				}
			} else {
				v57 = a6;
				break 'b5;
			}
		} else {
			v57 = a6;
			break 'b5;
		}
	}
	return v57;
}

