//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wn_gadd`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i2e3c972db9b3647e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v5: R<2>;
	let mut v22: R<4>;
	let mut v97: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v30: R<2>;
	let mut v34: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: R<2>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v55: u32;
	let mut v56: u32;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: u32;
	let mut v65: R<2>;
	let mut v69: u32;
	let mut v70: u32;
	let mut v72: R<2>;
	let mut v76: u32;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: u32;
	let mut v90: u32;
	let mut v92: R<2>;
	v5 = k;
	v22 = fla((fp as u64).wrapping_add(1536), 4);
	v97 = (fp as u64).wrapping_add(1536);
	v23 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64((0i64 as i64) as u64); i5cfea3fa48598f55(cx, fp.wrapping_add(7168), v5[0], v5[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a2[0], a2[1], a4[0], a4[1], false, c2[0], c2[1], c2[2], c2[3], v97) };
	v24 = { let c0: R<4> = splat64(a0 as u64); i868ed44a8ad6548c(cx, fp.wrapping_add(7168), v5[0], v5[1], c0[0], c0[1], c0[2], c0[3], 0u32, a3[0], a3[1], v97, v23[0], v23[1]) };
	v25 = add_r(v24, splat(8u32 as u32));
	v26 = a0.wrapping_add(384u64);
	v27 = (((v26 as u64)) as *const u32).read_unaligned();
	v28 = 8u32.wrapping_mul(v27);
	v30 = add_r(add_r(v25, splat(v28 as u32)), splat(0u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v30, 1, v5, splat(0u32 as u32));
	v34 = (((v26 as u64)) as *const u32).read_unaligned();
	v35 = 8u32.wrapping_mul(v34);
	v37 = add_r(add_r(v25, splat(v35 as u32)), splat(4u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v37, 1, v5, splat(0u32 as u32));
	v41 = (((v26 as u64)) as *const u32).read_unaligned();
	v42 = 8u32.wrapping_mul(v41);
	v44 = add_r(add_r(v25, splat(v42 as u32)), splat(8u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v44, 1, v5, a5);
	v48 = (((v26 as u64)) as *const u32).read_unaligned();
	v49 = 8u32.wrapping_mul(v48);
	v51 = add_r(add_r(v25, splat(v49 as u32)), splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v51, 1, v5, splat(0u32 as u32));
	v55 = (((v26 as u64)) as *const u32).read_unaligned();
	v56 = 8u32.wrapping_mul(v55);
	v58 = add_r(add_r(v25, splat(v56 as u32)), splat(24u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v58, 1, v5, splat(0u32 as u32));
	v62 = (((v26 as u64)) as *const u32).read_unaligned();
	v63 = 8u32.wrapping_mul(v62);
	v65 = add_r(add_r(v25, splat(v63 as u32)), splat(32u32 as u32));
	stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v65, 1, v5, splat64((0i64 as i64) as u64));
	v69 = (((v26 as u64)) as *const u32).read_unaligned();
	v70 = 8u32.wrapping_mul(v69);
	v72 = add_r(add_r(v25, splat(v70 as u32)), splat(40u32 as u32));
	stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v72, 1, v5, splat64((0i64 as i64) as u64));
	v76 = (((v26 as u64)) as *const u32).read_unaligned();
	v77 = 8u32.wrapping_mul(v76);
	v79 = add_r(add_r(v25, splat(v77 as u32)), splat(12u32 as u32));
	v81 = add64(splat64(a0 as u64), cat_w(v79, R([vdupq_n_u32(0); 2])));
	v82 = mul_r(splat(2u32 as u32), a5);
	v83 = v26.wrapping_add(44u64);
	v84 = mul_r(splat(8u32 as u32), v82);
	v85 = { let mut b = bits(&v5); let mut o = [0; 8]; if b != 0 { let a = [(v83 as u64); 8]; let xs = words2(v84);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
	{ let mut b = bits(&v5); if b != 0 { let a = [(v26.wrapping_add(48u64) as u64); 8]; let xs = words2(v84);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v79, 1, v5, v85);
	v89 = (((v26 as u64)) as *const u32).read_unaligned();
	v90 = 8u32.wrapping_mul(v89);
	v92 = add_r(add_r(v25, splat(v90 as u32)), splat(16u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v92, 1, v5, v82);
	return v24;
}

/// `change_rows_header_items_inner`, called.
pub(super) unsafe extern "C" fn i2e699db1b5190974(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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

/// `wv_grp`, called.
pub(super) unsafe extern "C" fn i2ec1c52ed924adfc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v24: u32;
	let mut v30: i64;
	let mut v32: u32;
	let mut v38: i64;
	let mut v62: u32;
	let mut v43: u32;
	let mut v49: i64;
	let mut v51: bool;
	let mut v52: u32;
	let mut v58: i64;
	let mut v59: u32;
	let mut v68: bool;
	let mut v87: u32;
	let mut v73: i64;
	let mut v74: i64;
	let mut v75: bool;
	let mut v78: bool;
	let mut v88: bool;
	let mut v92: u32;
	let mut v93: u32;
	'b3: {
		v4 = k;
		(((a4 as u64)) as *mut u8).write_unaligned((false as u8));
		(((a6 as u64)) as *mut u8).write_unaligned((false as u8));
		(((a8 as u64)) as *mut u8).write_unaligned((false as u8));
		v24 = i25bcf51fd8476c6b(cx, fp.wrapping_add(3584), v4[0], v4[1], a0, a1);
		v30 = (((a0.wrapping_add(((v24.wrapping_add(8u32.wrapping_mul(a2.wrapping_add(4u32))) as u64))) as u64)) as *const i64).read_unaligned();
		(((a5 as u64)) as *mut i64).write_unaligned(v30);
		v32 = i25bcf51fd8476c6b(cx, fp.wrapping_add(3584), v4[0], v4[1], a0, a1);
		v38 = (((a0.wrapping_add(((v32.wrapping_add(8u32.wrapping_mul(a2.wrapping_add(7u32))) as u64))) as u64)) as *const i64).read_unaligned();
		(((a7 as u64)) as *mut i64).write_unaligned(v38);
		if ((a3 == 6u32)) {
			v62 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v43 = i25bcf51fd8476c6b(cx, fp.wrapping_add(3584), v4[0], v4[1], a0, a1);
				v49 = (((a0.wrapping_add(((v43.wrapping_add(8u32.wrapping_mul(a2.wrapping_add(0u32))) as u64))) as u64)) as *const i64).read_unaligned();
				v51 = (((v49 & (2i64 as i64))) != (0i64 as i64));
				v52 = i25bcf51fd8476c6b(cx, fp.wrapping_add(3584), v4[0], v4[1], a0, a1);
				v58 = (((a0.wrapping_add(((v52.wrapping_add(8u32.wrapping_mul(a2.wrapping_add(8u32))) as u64))) as u64)) as *const i64).read_unaligned();
				v59 = (v58 as u32);
				if ((v59 == 1u32)) {
					(((a4 as u64)) as *mut u8).write_unaligned((v51 as u8));
					break 'b6;
				} else {
					if ((v59 == 2u32)) {
						(((a8 as u64)) as *mut u8).write_unaligned((true as u8));
						break 'b6;
					} else {
						'b14: {
							if v51 {
								v73 = (((a5 as u64)) as *const i64).read_unaligned();
								v74 = (((a7 as u64)) as *const i64).read_unaligned();
								v75 = (v73 == v74);
								v78 = v75;
								break 'b14;
							} else {
								v78 = v51;
								break 'b14;
							}
						}
						if ((!v78)) {
							(((a4 as u64)) as *mut u8).write_unaligned((v51 as u8));
							(((a6 as u64)) as *mut u8).write_unaligned((true as u8));
							break 'b6;
						} else {
							break 'b6;
						}
					}
				}
			}
			'b13: {
				v68 = ((((a4 as u64)) as *const u8).read_unaligned() != 0);
				if v68 {
					v87 = 1u32;
					break 'b13;
				} else {
					v87 = 0u32;
					break 'b13;
				}
			}
			'b19: {
				v88 = ((((a6 as u64)) as *const u8).read_unaligned() != 0);
				if v88 {
					v92 = 1u32;
					break 'b19;
				} else {
					v92 = 0u32;
					break 'b19;
				}
			}
			v93 = v87.wrapping_add(v92);
			v62 = v93;
			break 'b3;
		}
	}
	return v62;
}

/// `wn_vfind`, called.
pub(super) unsafe extern "C" fn i2ee706f01d0ddb5a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<4>;
	let mut v54: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = lda_u64(add64(a0, splat64(352u64 as u64)), v3);
				v27 = ceq_r(ne64(v25, splat64(0u64 as u64)), R([vdupq_n_u32(0); 2]));
				v28 = v27;
				v29 = bic_r(v3, v28);
				v30 = any(&v29);
				if v30 {
					v37 = lda_u32(add64(a0, splat64(384u64 as u64)), v29);
					v39 = bsl_r(v29, cgt_r(a4, v37), v27);
					v42 = v39;
					break 'b6;
				} else {
					v42 = v27;
					break 'b6;
				}
			}
			v43 = v42;
			v44 = and_r(v3, v43);
			v45 = bic_r(v3, v44);
			v46 = any(&v45);
			if v46 {
				v48 = fla((fp as u64).wrapping_add(1536), 4);
				v54 = (fp as u64).wrapping_add(1536);
				v49 = i5cfea3fa48598f55(cx, fp.wrapping_add(6656), v45[0], v45[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a4[0], a4[1], true, a5[0], a5[1], a5[2], a5[3], v54);
				v50 = ia90345de6df01d57(cx, fp.wrapping_add(6656), v45[0], v45[1], a0[0], a0[1], a0[2], a0[3], 1u32, a3[0], a3[1], v54, v49[0], v49[1]);
				v51 = bsl_r(v45, v50, splat(4294967295u32 as u32));
				v34 = v51;
				break 'b5;
			} else {
				v34 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v32 = i2010317a66a19bb0(cx, fp.wrapping_add(0), v3[0], v3[1], v13, v17, a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a5[0], a5[1], a5[2], a5[3]);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `order_passes`'s chunk of every lane.
pub(super) unsafe fn i2ef9d7c82ab9ebdc(cx: Cx) {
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
	ic17117607768b376(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `merge_xpasses_items_n`, called.
pub(super) unsafe extern "C" fn i2efae386745bf020(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v45: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v73: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(47616);
		i5e64a34832f4e649(cx, fp.wrapping_add(27648), v3[0], v3[1], a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v3[0], v3[1], a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(30720);
		i155a4e818b410361(cx, fp.wrapping_add(27648), v3[0], v3[1], v20, v17, v21.wrapping_sub(v22));
		v26 = (((v21.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v3[0], v3[1], a0, v27);
		v29 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v45 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
				v38 = (((v29 as u64)) as *const u64).read_unaligned();
				v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v42 = (((v26.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v42 < v40)) {
					v49 = v40;
					break 'b6;
				} else {
					v49 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v50 = (fp as u64).wrapping_add(25600);
				v51 = (fp as u64).wrapping_add(37376);
				ib68f0ded0148774c(cx, fp.wrapping_add(27648), v3[0], v3[1], v12, v50.wrapping_sub(v51));
				v54 = (((v50 as u64)) as *const u32).read_unaligned();
				v55 = (fp as u64).wrapping_add(26368);
				ib68f0ded0148774c(cx, fp.wrapping_add(27648), v3[0], v3[1], v12, v55.wrapping_sub(v51));
				v59 = (((v55.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v60 = v54.wrapping_add(v59);
				core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
				v62 = (((v29 as u64)) as *const u64).read_unaligned();
				v64 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v65 = v60.wrapping_mul(v64);
				v67 = (((v26.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v67 < v65)) {
					v72 = v65;
					break 'b9;
				} else {
					v72 = 0u32;
					break 'b9;
				}
			}
			v73 = v49.wrapping_add(v72);
			v45 = v73;
			break 'b3;
		}
	}
	return v45;
}

/// `own_len`, called.
pub(super) unsafe extern "C" fn i2f241aba377c076d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v18: u32;
	let mut v26: u32;
	let mut v24: u32;
	'b3: {
		v1 = k;
		v9 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u32)) {
			v18 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v26 = v18;
			break 'b3;
		} else {
			v24 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `cache_open_open_items`'s chunk of every lane.
pub(super) unsafe fn i2f2fbad421d76854(cx: Cx) {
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
	ib2176587fe5d8ce0(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `text_ascii`, called.
pub(super) unsafe extern "C" fn i2f5fec8e67a63fa3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v16: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v29: u8;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		if ((a1 >= a2)) {
			v16 = a1;
			break 'b3;
		} else {
			'b6: {
				v13 = a2.wrapping_sub(a1);
				if ((a3 < v13)) {
					v20 = a3;
					break 'b6;
				} else {
					v20 = v13;
					break 'b6;
				}
			}
			'b10: {
				v21 = a1.wrapping_add(v20);
				if ((a1 < v21)) {
					(v24, v25, v26) = (a1, v5, v9);
					'l9: loop {
						'b13: {
							v29 = (((a0.wrapping_add(((v24 as u64))) as u64)) as *const u8).read_unaligned();
							if ((((v29 as u32)) >= 128u32)) {
								v40 = orr_r(v25, v0);
								(v43, v44) = (v40, 4294967295u32);
								break 'b13;
							} else {
								(v43, v44) = (v25, v26);
								break 'b13;
							}
						}
						v45 = bic_r(v0, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v24.wrapping_add(1u32);
							if v46 {
								if ((v48 < v21)) {
									(v24, v25, v26) = (v48, v43, v44);
									continue 'l9;
								} else {
									(v33, v34) = (v43, v44);
									break 'b10;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b10;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b10;
						}
					}
				} else {
					(v33, v34) = (v5, v9);
					break 'b10;
				}
			}
			v35 = bic_r(v0, v33);
			v36 = if any(&v35) { v21 } else { v34 };
			v16 = v36;
			break 'b3;
		}
	}
	return v16;
}

/// `merge_xpasses_items_inner`, called.
pub(super) unsafe extern "C" fn i2f654a77ab9279d2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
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
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v143 = i2efae386745bf020(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `anti_rows_clear_items_inner`, called.
pub(super) unsafe extern "C" fn i2f769669ee4cc5ac(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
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
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v143 = i3c22a52955097fdc(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_enc_items`'s chunk of every lane.
pub(super) unsafe fn i2f96fd0a0654f5a0(cx: Cx) {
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
	i762a1078f8593c68(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_rwalk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i2f9751f7a9e58872(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: bool, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1]);
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v357: R<4>;
	let mut v358: R<4>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v366: R<4>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v391: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v400: R<2>;
	let mut v401: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v409: bool;
	let mut v468: R<4>;
	let mut v470: R<4>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<4>;
	let mut v476: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v488: R<4>;
	let mut v489: R<2>;
	let mut v495: R<2>;
	let mut v496: R<4>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v198: u64;
	let mut v199: u64;
	let mut v203: u64;
	let mut v204: u64;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v424: R<4>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v509: R<4>;
	let mut v510: u64;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v517: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: u64;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v432: R<2>;
	let mut v538: u64;
	let mut v539: u64;
	let mut v543: u64;
	let mut v544: u64;
	let mut v518: R<4>;
	let mut v520: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v237: u64;
	let mut v238: u64;
	let mut v242: u64;
	let mut v243: u64;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v444: R<4>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v570: u64;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v256: bool;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v577: u64;
	let mut v578: u64;
	let mut v582: u64;
	let mut v583: u64;
	let mut v652: R<4>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v465: R<2>;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v659: R<2>;
	let mut v660: bool;
	let mut v663: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v595: bool;
	let mut v666: R<4>;
	let mut v667: u64;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: bool;
	let mut v664: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v674: u64;
	let mut v675: u64;
	let mut v679: u64;
	let mut v680: u64;
	let mut v693: bool;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v349: R<2>;
	let mut v352: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v617: R<2>;
	let mut v619: R<2>;
	let mut v622: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v714: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: bool;
	let mut v317: R<4>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v339: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v640: R<2>;
	let mut v643: R<2>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v723: R<2>;
	let mut v725: R<2>;
	let mut v728: R<2>;
	let mut v782: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: bool;
	let mut v789: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v733: R<2>;
	let mut v735: R<2>;
	let mut v738: R<2>;
	let mut v797: R<4>;
	let mut v798: u64;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: bool;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: bool;
	let mut v805: u64;
	let mut v806: u64;
	let mut v810: u64;
	let mut v811: u64;
	let mut v820: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v835: bool;
	let mut v826: R<2>;
	let mut v827: bool;
	let mut v756: R<2>;
	let mut v759: R<2>;
	let mut v752: R<2>;
	let mut v753: bool;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: bool;
	let mut v966: R<2>;
	let mut v967: u32;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v765: R<2>;
	let mut v847: R<4>;
	let mut v848: R<4>;
	let mut v849: u64;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: bool;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v971: bool;
	let mut v856: u64;
	let mut v857: u64;
	let mut v861: u64;
	let mut v862: u64;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: bool;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v872: R<2>;
	let mut v873: u32;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v986: R<2>;
	let mut v987: R<2>;
	let mut v988: bool;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v877: bool;
	let mut v992: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: bool;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: bool;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: bool;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1005: R<2>;
	let mut v898: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1008: bool;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: bool;
	let mut v1010: R<2>;
	let mut v1012: R<2>;
	let mut v1015: R<2>;
	let mut v909: R<2>;
	let mut v911: R<2>;
	let mut v914: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1018: bool;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: bool;
	let mut v1020: R<2>;
	let mut v1022: R<2>;
	let mut v1025: R<2>;
	let mut v919: R<2>;
	let mut v921: R<2>;
	let mut v924: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: bool;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: bool;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v929: R<2>;
	let mut v931: R<2>;
	let mut v934: R<2>;
	let mut v1043: R<2>;
	let mut v1046: R<2>;
	let mut v1039: R<2>;
	let mut v1040: bool;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: bool;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1050: R<2>;
	let mut v1052: u32;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v952: R<2>;
	let mut v955: R<2>;
	let mut v948: R<2>;
	let mut v949: bool;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v961: u32;
	'b5: {
		v3 = k;
		v18 = 0u32;
		v34 = (l64(a0)[first(&v3) & 7] as u64);
		v36 = eq64(a0, splat64(v34 as u64));
		v37 = bic_r(v3, v36);
		v38 = (l64(a4)[first(&v3) & 7] as u64);
		v40 = eq64(a4, splat64(v38 as u64));
		v41 = bic_r(v3, v40);
		v42 = orr_r(v37, v41);
		v43 = any(&v42);
		if v43 {
			'b6: {
				v45 = add64(a0, splat64(184u64 as u64));
				v46 = lda_u64(v45, v3);
				v47 = add64(a0, splat64(176u64 as u64));
				v48 = lda_u64(v47, v3);
				v52 = lda_u32_o(add64(v48, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v53 = id283bf94ed8b0df3(cx, fp.wrapping_add(39424), v3[0], v3[1], v46[0], v46[1], v46[2], v46[3], v52[0], v52[1]);
				if a6 {
					v59 = lda_u64(v47, v3);
					v63 = lda_u32_o(add64(v59, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
					v64 = sub_r(v63, splat(1u32 as u32));
					v67 = v64;
					break 'b6;
				} else {
					v67 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v69 = ceq_r(v53, splat(4294967295u32 as u32));
			v70 = and_r(v3, v69);
			v71 = bic_r(v3, v70);
			v72 = any(&v71);
			if v72 {
				'b13: {
					v74 = lda_u64(v47, v71);
					v76 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v78 = lda_u32_o(add64(v74, v76), v71);
					v82 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v78.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
					v83 = and_r(v71, v82);
					v84 = any(&v83);
					if v84 {
						'b16: {
							v87 = lda_u64(v47, v83);
							v89 = lda_u32_o(add64(v87, v76), v83);
							v91 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v89.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
							v92 = add64(a0, splat64(192u64 as u64));
							v93 = lda_u64(v92, v83);
							v94 = lda_u64(v92, v83);
							v96 = lda_u32_o(add64(v94, splat64(324u64 as u64)), v83);
							v103 = lda_u32_o(add64(v93, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v96, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v83);
							v105 = ia95489696ae03493(cx, fp.wrapping_add(39424), v83[0], v83[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v53[0], v53[1], v91[0], v91[1], v103[0], v103[1]);
							v106 = lda_u64(v45, v83);
							v107 = add64(a0, splat64(200u64 as u64));
							v108 = i1676ee59f066ab98(cx, fp.wrapping_add(39424), v83[0], v83[1], v106[0], v106[1], v106[2], v106[3], v107[0], v107[1], v107[2], v107[3], v53[0], v53[1]);
							v110 = ceq_r(v105, splat(4294967295u32 as u32));
							v111 = and_r(v83, v110);
							v112 = any(&v111);
							if v112 {
								'b19: {
									v122 = cne_r(v108, splat(4294967295u32 as u32));
									v123 = and_r(v111, v122);
									v124 = bic_r(v111, v122);
									v125 = any(&v123);
									if v125 {
										v133 = { let c0: R<2> = splat(0u32 as u32); i59e36837bcc9ff72(cx, fp.wrapping_add(39424), v123[0], v123[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v108[0], v108[1], a3, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], c0[0], c0[1]) };
										v136 = v133;
										break 'b19;
									} else {
										v136 = splat(v18 as u32);
										break 'b19;
									}
								}
								v138 = bsl_r(v111, bsl_r(v124, splat(0u32 as u32), v136), splat(0u32 as u32));
								v139 = orr_r(v70, v111);
								(v128, v129) = (v139, v138);
								break 'b16;
							} else {
								(v128, v129) = (v70, splat(0u32 as u32));
								break 'b16;
							}
						}
						v130 = bic_r(v83, v128);
						v131 = any(&v130);
						if v131 {
							v141 = lda_u64(v47, v130);
							v143 = lda_u32_o(add64(v141, v76), v130);
							v146 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v143.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
							v147 = lda_u64(v45, v130);
							v154 = lda_u32_o(add64(v147, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v53), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v130);
							v155 = ceq_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v146, v155);
							v158 = and_r(v130, v157);
							v159 = bsl_r(v158, splat(0u32 as u32), v129);
							v160 = orr_r(v128, v158);
							v161 = bic_r(v130, v160);
							v162 = any(&v161);
							if v162 {
								'b36: {
									v165 = v146;
									v166 = and_r(v161, v165);
									v167 = bic_r(v161, v165);
									v168 = any(&v166);
									if v168 {
										v171 = v155;
										v172 = bic_r(v166, v171);
										v173 = any(&v172);
										if v173 {
											'b50: {
												v190 = fla((fp as u64).wrapping_add(45312), 80);
												v191 = (l64(a0)[first(&v172) & 7] as u64);
												v193 = eq64(a0, splat64(v191 as u64));
												v194 = bic_r(v172, v193);
												v195 = any(&v194);
												if v195 {
													v198 = (fp as u64).wrapping_add(45312);
													v199 = (fp as u64).wrapping_add(57344);
													ie6602ad39e268666(cx, fp.wrapping_add(48640), v172[0], v172[1], a0[0], a0[1], a0[2], a0[3], v154[0], v154[1], v198.wrapping_sub(v199));
													break 'b50;
												} else {
													v203 = (fp as u64).wrapping_add(45312);
													v204 = (fp as u64).wrapping_add(57344);
													ifb83bfaadca1cf06(cx, fp.wrapping_add(48640), v172[0], v172[1], v191, v154[0], v154[1], v203.wrapping_sub(v204));
													break 'b50;
												}
											}
											v209 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v210 = bsl_r(v172, v209, splat(0u32 as u32));
											v176 = v210;
											break 'b36;
										} else {
											v176 = splat(0u32 as u32);
											break 'b36;
										}
									} else {
										v176 = splat(v18 as u32);
										break 'b36;
									}
								}
								'b51: {
									v177 = bsl_r(v167, splat(0u32 as u32), v176);
									v178 = lda_u64(v45, v161);
									v179 = i1676ee59f066ab98(cx, fp.wrapping_add(39424), v161[0], v161[1], v178[0], v178[1], v178[2], v178[3], v107[0], v107[1], v107[2], v107[3], v53[0], v53[1]);
									v180 = lda_u64(v47, v161);
									v182 = lda_u32_o(add64(v180, v76), v161);
									v185 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v182.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
									v186 = v185;
									v187 = and_r(v161, v186);
									v188 = any(&v187);
									if v188 {
										v212 = lda_u64(v92, v187);
										v213 = lda_u64(v92, v187);
										v215 = lda_u32_o(add64(v213, splat64(324u64 as u64)), v187);
										v222 = lda_u32_o(add64(v212, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v215, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v187);
										v225 = bsl_r(v187, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v222.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v185);
										v228 = v225;
										break 'b51;
									} else {
										v228 = v185;
										break 'b51;
									}
								}
								'b63: {
									v229 = fla((fp as u64).wrapping_add(13568), 384);
									v230 = fla((fp as u64).wrapping_add(25856), 384);
									v231 = (l64(a0)[first(&v161) & 7] as u64);
									v233 = eq64(a0, splat64(v231 as u64));
									v234 = bic_r(v161, v233);
									v235 = any(&v234);
									if v235 {
										v237 = (fp as u64).wrapping_add(25856);
										v238 = (fp as u64).wrapping_add(75776);
										i859989464fc06d7b(cx, fp.wrapping_add(39424), v161[0], v161[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], v105[0], v105[1], v237.wrapping_sub(v238));
										break 'b63;
									} else {
										v242 = (fp as u64).wrapping_add(25856);
										v243 = (fp as u64).wrapping_add(75776);
										i15969cefc38dd5dc(cx, fp.wrapping_add(39424), v161[0], v161[1], v231, a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], v105[0], v105[1], v242.wrapping_sub(v243));
										break 'b63;
									}
								}
								cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(25856), &v161, 384);
								i8e630ae540965135(cx, fp.wrapping_add(39424), v161[0], v161[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v229[0], v229[1], v229[2], v229[3], a2[0], a2[1], v53[0], v53[1], v179[0], v179[1]);
								v249 = i287fc33d2de4e71c(cx, fp.wrapping_add(39424), v161[0], v161[1], v229[0], v229[1], v229[2], v229[3]);
								(v251, v252, v253, v254, v255) = (v161, v249, v160, splat(0u32 as u32), v159);
								'l69: loop {
									'b86: {
										v256 = any(&v251);
										if v256 {
											v265 = cne_r(v252, splat(4294967295u32 as u32));
											v266 = and_r(v251, v265);
											v267 = any(&v266);
											if v267 {
												'b102: {
													v270 = and_r(v266, v165);
													v271 = any(&v270);
													if v271 {
														'b111: {
															v274 = cge_r(v252, v177);
															v275 = v274;
															v276 = bic_r(v270, v275);
															v277 = any(&v276);
															if v277 {
																v287 = i44955e1e9320efe6(cx, fp.wrapping_add(39424), v276[0], v276[1], a0[0], a0[1], a0[2], a0[3], v154[0], v154[1], v252[0], v252[1]);
																v289 = bsl_r(v276, ceq_r(v287, R([vdupq_n_u32(0); 2])), v274);
																v292 = v289;
																break 'b111;
															} else {
																v292 = v274;
																break 'b111;
															}
														}
														v293 = bsl_r(v270, v292, v146);
														v280 = v293;
														break 'b102;
													} else {
														v280 = v146;
														break 'b102;
													}
												}
												'b122: {
													v281 = v280;
													v282 = and_r(v266, v281);
													v283 = bic_r(v266, v282);
													v284 = bic_r(v283, v253);
													v285 = any(&v284);
													if v285 {
														v295 = { let c0: R<2> = splat(4294967295u32 as u32); i88548afb31be7c00(cx, fp.wrapping_add(50688), v284[0], v284[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], v105[0], v105[1], v252[0], v252[1], c0[0], c0[1]) };
														v297 = ceq_r(v295, R([vdupq_n_u32(0); 2]));
														v298 = and_r(v284, v297);
														v299 = orr_r(v282, v298);
														v300 = bic_r(v284, v299);
														v301 = bic_r(v300, v253);
														v302 = any(&v301);
														if v302 {
															'b137: {
																v311 = cne_r(v179, splat(4294967295u32 as u32));
																v312 = v311;
																v313 = and_r(v301, v312);
																v314 = any(&v313);
																if v314 {
																	v317 = lda_u64(v45, v313);
																	v318 = ieb8e8bc77054ea99(cx, fp.wrapping_add(39424), v313[0], v313[1], a0[0], a0[1], a0[2], a0[3], v317[0], v317[1], v317[2], v317[3], v107[0], v107[1], v107[2], v107[3], v53[0], v53[1], v179[0], v179[1], v105[0], v105[1], v252[0], v252[1], v228[0], v228[1]);
																	v320 = bsl_r(v313, ceq_r(v318, R([vdupq_n_u32(0); 2])), v311);
																	v323 = v320;
																	break 'b137;
																} else {
																	v323 = v311;
																	break 'b137;
																}
															}
															v324 = v323;
															v325 = and_r(v301, v324);
															v326 = orr_r(v299, v325);
															v327 = bic_r(v301, v326);
															v328 = bic_r(v327, v253);
															v329 = any(&v328);
															if v329 {
																v331 = { let c0: R<2> = splat((1i64 as i32) as u32); ia1f4bd46dfe54d61(cx, fp.wrapping_add(39424), v328[0], v328[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v252[0], v252[1], c0[0], c0[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v254[0], v254[1]) };
																v332 = bsl_r(v328, v331, v254);
																if a3 {
																	v335 = bsl_r(v328, v331, v255);
																	v336 = orr_r(v253, v328);
																	(v305, v306, v307) = (v336, v332, v335);
																	break 'b122;
																} else {
																	(v305, v306, v307) = (v253, v332, v255);
																	break 'b122;
																}
															} else {
																(v305, v306, v307) = (v253, v254, v255);
																break 'b122;
															}
														} else {
															(v305, v306, v307) = (v253, v254, v255);
															break 'b122;
														}
													} else {
														(v305, v306, v307) = (v253, v254, v255);
														break 'b122;
													}
												}
												v308 = bic_r(v266, v305);
												v309 = any(&v308);
												if v309 {
													v339 = i287fc33d2de4e71c(cx, fp.wrapping_add(39424), v308[0], v308[1], v229[0], v229[1], v229[2], v229[3]);
													(v251, v252, v253, v254, v255) = (v308, v339, v305, v306, v307);
													continue 'l69;
												} else {
													(v258, v259, v260) = (v305, v306, v307);
													break 'b86;
												}
											} else {
												(v258, v259, v260) = (v253, v254, v255);
												break 'b86;
											}
										} else {
											(v258, v259, v260) = (v253, v254, v255);
											break 'b86;
										}
									}
									v261 = bic_r(v161, v258);
									v262 = any(&v261);
									if v262 {
										'b114: {
											v343 = cne_r(v179, splat(4294967295u32 as u32));
											v344 = and_r(v261, v343);
											v345 = bic_r(v261, v343);
											v346 = any(&v344);
											if v346 {
												v349 = i59e36837bcc9ff72(cx, fp.wrapping_add(39424), v344[0], v344[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v179[0], v179[1], a3, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v259[0], v259[1]);
												v352 = v349;
												break 'b114;
											} else {
												v352 = splat(v18 as u32);
												break 'b114;
											}
										}
										v354 = bsl_r(v261, bsl_r(v345, v259, v352), v260);
										v355 = orr_r(v258, v261);
										(v115, v116, v117) = (v355, v354, v259);
										break 'b13;
									} else {
										(v115, v116, v117) = (v258, v260, v259);
										break 'b13;
									}
								}
							} else {
								(v115, v116, v117) = (v160, v159, splat(0u32 as u32));
								break 'b13;
							}
						} else {
							(v115, v116, v117) = (v128, v129, splat(0u32 as u32));
							break 'b13;
						}
					} else {
						(v115, v116, v117) = (v70, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					}
				}
				v118 = bic_r(v71, v115);
				v119 = any(&v118);
				if v119 {
					'b28: {
						v357 = lda_u64(v45, v118);
						v358 = add64(a0, splat64(200u64 as u64));
						v359 = iffb9066a4485eb9e(cx, fp.wrapping_add(39424), v118[0], v118[1], v357[0], v357[1], v357[2], v357[3], v358[0], v358[1], v358[2], v358[3], v53[0], v53[1]);
						v361 = cne_r(v359, splat(4294967295u32 as u32));
						v362 = and_r(v118, v361);
						v363 = any(&v362);
						if v363 {
							v366 = fla((fp as u64).wrapping_add(39424), 56);
							cpy(at((fp as u64).wrapping_add(39424), iota(0), 56), l64(v358), &v362, 56);
							v368 = fla((fp as u64).wrapping_add(39432), 56);
							v369 = ld_u64(((fp as u64).wrapping_add(39432)) as *const u8, iota(0), 56);
							v374 = lda_u32_o(add64(v369, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v359)), R([vdupq_n_u32(0); 2]))), v362);
							v375 = i3c64adfbc7b7519d(cx, fp.wrapping_add(39424), v362[0], v362[1], v358[0], v358[1], v358[2], v358[3], v359[0], v359[1]);
							v377 = cge_r(v374, v375);
							v378 = and_r(v362, v377);
							v379 = bsl_r(v378, splat(0u32 as u32), v116);
							v380 = orr_r(v115, v378);
							v381 = bic_r(v362, v380);
							v382 = any(&v381);
							if v382 {
								v391 = fla((fp as u64).wrapping_add(45056), 56);
								cpy(at((fp as u64).wrapping_add(45056), iota(0), 56), l64(v358), &v381, 56);
								v393 = ld_u64(((fp as u64).wrapping_add(45056)) as *const u8, iota(0), 56);
								v394 = fla((fp as u64).wrapping_add(45088), 56);
								v395 = ld_u32(((fp as u64).wrapping_add(45088)) as *const u8, iota(0), 56);
								v400 = lda_u32_o(add64(v393, mul64(cat_w(add_r(v395, v359), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v381);
								v401 = iac68457e1027d9d1(cx, fp.wrapping_add(47616), v381[0], v381[1], a0[0], a0[1], a0[2], a0[3], v400[0], v400[1]);
								(v404, v405, v406, v407, v408) = (v381, v374, v380, v117, v379);
								'l31: loop {
									'b47: {
										v409 = any(&v404);
										if v409 {
											v419 = clt_r(v405, v375);
											v420 = and_r(v404, v419);
											v421 = any(&v420);
											if v421 {
												'b59: {
													v424 = i0946998f55ddd083(cx, fp.wrapping_add(39424), v420[0], v420[1], a0[0], a0[1], a0[2], a0[3]);
													v426 = ne64(v424, splat64(0u64 as u64));
													v427 = and_r(v420, v426);
													v428 = any(&v427);
													if v428 {
														{ let mut b = bits(&v427); if b != 0 { let a = l64(add64(v424, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
														break 'b59;
													} else {
														break 'b59;
													}
												}
												'b72: {
													v435 = i10f57ebe734ee3be(cx, fp.wrapping_add(39424), v420[0], v420[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v401[0], v401[1], v401[2], v401[3], v405[0], v405[1]);
													v437 = ceq_r(v435, R([vdupq_n_u32(0); 2]));
													v438 = and_r(v420, v437);
													v439 = bic_r(v420, v438);
													v440 = bic_r(v439, v406);
													v441 = any(&v440);
													if v441 {
														v444 = lda_u64(add64(v401, splat64(600u64 as u64)), v440);
														v450 = lda_u32(add64(v401, add64(v444, mul64(splat64(4u64 as u64), cat_w(v405, R([vdupq_n_u32(0); 2]))))), v440);
														v451 = ia1f4bd46dfe54d61(cx, fp.wrapping_add(39424), v440[0], v440[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v405[0], v405[1], v450[0], v450[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v407[0], v407[1]);
														v452 = bsl_r(v440, v451, v407);
														if a3 {
															v461 = bsl_r(v440, v451, v408);
															v462 = orr_r(v406, v440);
															(v455, v456, v457) = (v462, v452, v461);
															break 'b72;
														} else {
															(v455, v456, v457) = (v406, v452, v408);
															break 'b72;
														}
													} else {
														(v455, v456, v457) = (v406, v407, v408);
														break 'b72;
													}
												}
												v458 = bic_r(v420, v455);
												v459 = any(&v458);
												if v459 {
													v465 = add_r(v405, splat(1u32 as u32));
													(v404, v405, v406, v407, v408) = (v458, v465, v455, v456, v457);
													continue 'l31;
												} else {
													(v411, v412, v413) = (v455, v456, v457);
													break 'b47;
												}
											} else {
												(v411, v412, v413) = (v406, v407, v408);
												break 'b47;
											}
										} else {
											(v411, v412, v413) = (v406, v407, v408);
											break 'b47;
										}
									}
									v414 = bic_r(v381, v411);
									v415 = bsl_r(v414, v412, v413);
									v416 = orr_r(v411, v414);
									(v385, v386, v387) = (v416, v415, v412);
									break 'b28;
								}
							} else {
								(v385, v386, v387) = (v380, v379, v117);
								break 'b28;
							}
						} else {
							(v385, v386, v387) = (v115, v116, v117);
							break 'b28;
						}
					}
					v388 = bic_r(v118, v385);
					v389 = any(&v388);
					if v389 {
						v468 = fla((fp as u64).wrapping_add(39424), 56);
						cpy(at((fp as u64).wrapping_add(39424), iota(0), 56), l64(v358), &v388, 56);
						v470 = fla((fp as u64).wrapping_add(39464), 56);
						v471 = ld_u32(((fp as u64).wrapping_add(39464)) as *const u8, iota(0), 56);
						v472 = cle_r(v471, splat(1u32 as u32));
						v473 = v472;
						v474 = bic_r(v388, v473);
						v475 = fla((fp as u64).wrapping_add(39468), 56);
						v476 = ld_u32(((fp as u64).wrapping_add(39468)) as *const u8, iota(0), 56);
						v480 = ceq_r(orr_r(v472, ceq_r(v476, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v481 = and_r(v388, v480);
						v482 = bsl_r(v481, splat(0u32 as u32), v386);
						v483 = orr_r(v385, v481);
						v484 = bic_r(v388, v483);
						v485 = any(&v484);
						if v485 {
							'b56: {
								v488 = lda_u64(v45, v484);
								v489 = mul_r(splat(8u32 as u32), v53);
								v495 = lda_u32_o(add64(v488, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v489, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v484);
								v496 = lda_u64(v45, v484);
								v502 = lda_u32_o(add64(v496, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v489, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v484);
								v503 = ceq_r(v495, splat(4294967295u32 as u32));
								v504 = v503;
								v505 = bic_r(v484, v504);
								v506 = any(&v505);
								if v506 {
									'b60: {
										v509 = fla((fp as u64).wrapping_add(45312), 80);
										v510 = (l64(a0)[first(&v505) & 7] as u64);
										v512 = eq64(a0, splat64(v510 as u64));
										v513 = bic_r(v505, v512);
										v514 = any(&v513);
										if v514 {
											v538 = (fp as u64).wrapping_add(45312);
											v539 = (fp as u64).wrapping_add(57344);
											ie6602ad39e268666(cx, fp.wrapping_add(48640), v505[0], v505[1], a0[0], a0[1], a0[2], a0[3], v495[0], v495[1], v538.wrapping_sub(v539));
											break 'b60;
										} else {
											v543 = (fp as u64).wrapping_add(45312);
											v544 = (fp as u64).wrapping_add(57344);
											ifb83bfaadca1cf06(cx, fp.wrapping_add(48640), v505[0], v505[1], v510, v495[0], v495[1], v543.wrapping_sub(v544));
											break 'b60;
										}
									}
									v549 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v550 = bsl_r(v505, v549, splat(0u32 as u32));
									v517 = v550;
									break 'b56;
								} else {
									v517 = splat(0u32 as u32);
									break 'b56;
								}
							}
							'b68: {
								v518 = lda_u64(v47, v484);
								v520 = lda_u32_o(add64(v518, v76), v484);
								v524 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v520.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
								v525 = bic_r(v484, v524);
								v527 = bsl_r(v525, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v528 = i1826bb29de0b1e65(cx, fp.wrapping_add(39424), v484[0], v484[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
								v529 = v527;
								v530 = ie25edb1e51098161(cx, fp.wrapping_add(39424), v484[0], v484[1], v358[0], v358[1], v358[2], v358[3], v529[0], v529[1], v528[0], v528[1]);
								v531 = sub_r(R([vdupq_n_u32(0); 2]), v529);
								v532 = ie25edb1e51098161(cx, fp.wrapping_add(39424), v484[0], v484[1], v358[0], v358[1], v358[2], v358[3], v531[0], v531[1], v528[0], v528[1]);
								v534 = ceq_r(v502, splat(4294967295u32 as u32));
								v535 = and_r(v484, v534);
								v536 = any(&v535);
								if v536 {
									v554 = orr_r(v503, ceq_r(v532, R([vdupq_n_u32(0); 2])));
									v555 = and_r(v535, v554);
									v556 = bsl_r(v555, splat(0u32 as u32), v482);
									v557 = orr_r(v483, v555);
									v558 = bic_r(v535, v557);
									v559 = any(&v558);
									if v559 {
										'b81: {
											v568 = fla((fp as u64).wrapping_add(13824), 384);
											v569 = fla((fp as u64).wrapping_add(26112), 384);
											v570 = (l64(a0)[first(&v558) & 7] as u64);
											v572 = eq64(a0, splat64(v570 as u64));
											v573 = bic_r(v558, v572);
											v574 = any(&v573);
											if v574 {
												v577 = (fp as u64).wrapping_add(26112);
												v578 = (fp as u64).wrapping_add(57856);
												i0ffc06e7adfb7bb8(cx, fp.wrapping_add(39424), v558[0], v558[1], a0[0], a0[1], a0[2], a0[3], v495[0], v495[1], v577.wrapping_sub(v578));
												break 'b81;
											} else {
												v582 = (fp as u64).wrapping_add(26112);
												v583 = (fp as u64).wrapping_add(57856);
												iff83f045f382973f(cx, fp.wrapping_add(39424), v558[0], v558[1], v570, v495[0], v495[1], v582.wrapping_sub(v583));
												break 'b81;
											}
										}
										cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(26112), &v558, 384);
										v588 = i287fc33d2de4e71c(cx, fp.wrapping_add(39424), v558[0], v558[1], v568[0], v568[1], v568[2], v568[3]);
										(v590, v591, v592, v593, v594) = (v558, v588, v557, v387, v556);
										'l87: loop {
											'b107: {
												v595 = any(&v590);
												if v595 {
													v605 = cne_r(v591, splat(4294967295u32 as u32));
													v606 = and_r(v590, v605);
													v607 = any(&v606);
													if v607 {
														'b123: {
															v610 = i88548afb31be7c00(cx, fp.wrapping_add(39424), v606[0], v606[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], v495[0], v495[1], v591[0], v591[1], v67[0], v67[1]);
															v611 = ceq_r(v610, R([vdupq_n_u32(0); 2]));
															v612 = v611;
															v613 = bic_r(v606, v612);
															v614 = any(&v613);
															if v614 {
																v617 = i21fe5abc3b276471(cx, fp.wrapping_add(39424), v613[0], v613[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], v591[0], v591[1], (-1i64 as i32));
																v619 = bsl_r(v613, ceq_r(v617, R([vdupq_n_u32(0); 2])), v611);
																v622 = v619;
																break 'b123;
															} else {
																v622 = v611;
																break 'b123;
															}
														}
														'b140: {
															v623 = v622;
															v624 = and_r(v606, v623);
															v625 = bic_r(v606, v624);
															v626 = bic_r(v625, v592);
															v627 = any(&v626);
															if v627 {
																'b146: {
																	v629 = ic87f9bc4bfd9c9ea(cx, fp.wrapping_add(39424), v626[0], v626[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], a6, v591[0], v591[1], v531[0], v531[1], v495[0], v495[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v593[0], v593[1]);
																	v630 = bsl_r(v626, v629, v593);
																	if a3 {
																		v640 = bsl_r(v626, cgt_r(v630, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																		v643 = v640;
																		break 'b146;
																	} else {
																		v643 = splat(if a3 { u32::MAX } else { 0 });
																		break 'b146;
																	}
																}
																v644 = v643;
																v645 = and_r(v626, v644);
																v646 = bsl_r(v645, v630, v594);
																v647 = orr_r(v592, v645);
																(v633, v634, v635) = (v647, v630, v646);
																break 'b140;
															} else {
																(v633, v634, v635) = (v592, v593, v594);
																break 'b140;
															}
														}
														v636 = bic_r(v606, v633);
														v637 = any(&v636);
														if v637 {
															v649 = i287fc33d2de4e71c(cx, fp.wrapping_add(39424), v636[0], v636[1], v568[0], v568[1], v568[2], v568[3]);
															(v590, v591, v592, v593, v594) = (v636, v649, v633, v634, v635);
															continue 'l87;
														} else {
															(v597, v598, v599) = (v633, v634, v635);
															break 'b107;
														}
													} else {
														(v597, v598, v599) = (v592, v593, v594);
														break 'b107;
													}
												} else {
													(v597, v598, v599) = (v592, v593, v594);
													break 'b107;
												}
											}
											v600 = bic_r(v558, v597);
											v601 = bsl_r(v600, v598, v599);
											v602 = orr_r(v597, v600);
											(v562, v563, v564) = (v602, v598, v601);
											break 'b68;
										}
									} else {
										(v562, v563, v564) = (v557, v387, v556);
										break 'b68;
									}
								} else {
									(v562, v563, v564) = (v483, v387, v482);
									break 'b68;
								}
							}
							v565 = bic_r(v484, v562);
							v566 = any(&v565);
							if v566 {
								'b90: {
									v652 = i0946998f55ddd083(cx, fp.wrapping_add(39424), v565[0], v565[1], a0[0], a0[1], a0[2], a0[3]);
									v653 = v530;
									v654 = and_r(v565, v653);
									v655 = bic_r(v565, v653);
									v656 = any(&v654);
									if v656 {
										v659 = bic_r(v654, v534);
										v660 = any(&v659);
										if v660 {
											'b108: {
												v666 = fla((fp as u64).wrapping_add(45312), 80);
												v667 = (l64(a0)[first(&v659) & 7] as u64);
												v669 = eq64(a0, splat64(v667 as u64));
												v670 = bic_r(v659, v669);
												v671 = any(&v670);
												if v671 {
													v674 = (fp as u64).wrapping_add(45312);
													v675 = (fp as u64).wrapping_add(57344);
													ie6602ad39e268666(cx, fp.wrapping_add(48640), v659[0], v659[1], a0[0], a0[1], a0[2], a0[3], v502[0], v502[1], v674.wrapping_sub(v675));
													break 'b108;
												} else {
													v679 = (fp as u64).wrapping_add(45312);
													v680 = (fp as u64).wrapping_add(57344);
													ifb83bfaadca1cf06(cx, fp.wrapping_add(48640), v659[0], v659[1], v667, v502[0], v502[1], v679.wrapping_sub(v680));
													break 'b108;
												}
											}
											v685 = ld_u32(((fp as u64).wrapping_add(45312).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v686 = bsl_r(v659, v685, splat(0u32 as u32));
											v663 = v686;
											break 'b90;
										} else {
											v663 = splat(0u32 as u32);
											break 'b90;
										}
									} else {
										v663 = splat(v18 as u32);
										break 'b90;
									}
								}
								v664 = bsl_r(v655, v517, v663);
								(v688, v689, v690, v691, v692) = (v565, v517, v562, v563, v564);
								'l99: loop {
									'b119: {
										v693 = any(&v688);
										if v693 {
											v702 = clt_r(v689, v664);
											v703 = and_r(v688, v702);
											v704 = any(&v703);
											if v704 {
												'b134: {
													v708 = ne64(v652, splat64(0u64 as u64));
													v709 = and_r(v703, v708);
													v710 = any(&v709);
													if v710 {
														{ let mut b = bits(&v709); if b != 0 { let a = l64(add64(v652, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
														break 'b134;
													} else {
														break 'b134;
													}
												}
												'b149: {
													v717 = i44955e1e9320efe6(cx, fp.wrapping_add(39424), v703[0], v703[1], a0[0], a0[1], a0[2], a0[3], v502[0], v502[1], v689[0], v689[1]);
													v718 = ceq_r(v717, R([vdupq_n_u32(0); 2]));
													v719 = v718;
													v720 = bic_r(v703, v719);
													v721 = any(&v720);
													if v721 {
														v723 = i88548afb31be7c00(cx, fp.wrapping_add(39424), v720[0], v720[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], v502[0], v502[1], v689[0], v689[1], v67[0], v67[1]);
														v725 = bsl_r(v720, ceq_r(v723, R([vdupq_n_u32(0); 2])), v718);
														v728 = v725;
														break 'b149;
													} else {
														v728 = v718;
														break 'b149;
													}
												}
												'b159: {
													v729 = v728;
													v730 = bic_r(v703, v729);
													v731 = any(&v730);
													if v731 {
														v733 = i21fe5abc3b276471(cx, fp.wrapping_add(39424), v730[0], v730[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], v689[0], v689[1], (1i64 as i32));
														v735 = bsl_r(v730, ceq_r(v733, R([vdupq_n_u32(0); 2])), v728);
														v738 = v735;
														break 'b159;
													} else {
														v738 = v728;
														break 'b159;
													}
												}
												'b171: {
													v739 = v738;
													v740 = and_r(v703, v739);
													v741 = bic_r(v703, v740);
													v742 = bic_r(v741, v690);
													v743 = any(&v742);
													if v743 {
														'b176: {
															v745 = ic87f9bc4bfd9c9ea(cx, fp.wrapping_add(39424), v742[0], v742[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], a6, v689[0], v689[1], v529[0], v529[1], v502[0], v502[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v691[0], v691[1]);
															v746 = bsl_r(v742, v745, v691);
															if a3 {
																v756 = bsl_r(v742, cgt_r(v746, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																v759 = v756;
																break 'b176;
															} else {
																v759 = splat(if a3 { u32::MAX } else { 0 });
																break 'b176;
															}
														}
														v760 = v759;
														v761 = and_r(v742, v760);
														v762 = bsl_r(v761, v746, v692);
														v763 = orr_r(v690, v761);
														(v749, v750, v751) = (v763, v746, v762);
														break 'b171;
													} else {
														(v749, v750, v751) = (v690, v691, v692);
														break 'b171;
													}
												}
												v752 = bic_r(v703, v749);
												v753 = any(&v752);
												if v753 {
													v765 = add_r(v689, splat(1u32 as u32));
													(v688, v689, v690, v691, v692) = (v752, v765, v749, v750, v751);
													continue 'l99;
												} else {
													(v695, v696, v697) = (v749, v750, v751);
													break 'b119;
												}
											} else {
												(v695, v696, v697) = (v690, v691, v692);
												break 'b119;
											}
										} else {
											(v695, v696, v697) = (v690, v691, v692);
											break 'b119;
										}
									}
									v698 = bic_r(v565, v695);
									v699 = any(&v698);
									if v699 {
										v770 = orr_r(v503, ceq_r(v532, R([vdupq_n_u32(0); 2])));
										v771 = and_r(v698, v770);
										v772 = bsl_r(v771, v696, v697);
										v773 = orr_r(v695, v771);
										v774 = bic_r(v698, v773);
										v775 = any(&v774);
										if v775 {
											(v780, v781) = (v774, v502);
											'l143: loop {
												'b158: {
													v782 = any(&v780);
													if v782 {
														v789 = cne_r(v781, splat(4294967295u32 as u32));
														v792 = and_r(v789, cne_r(v781, v495));
														v793 = and_r(v780, v792);
														v794 = any(&v793);
														if v794 {
															'b166: {
																v797 = fla((fp as u64).wrapping_add(14336), 80);
																v798 = (l64(a0)[first(&v793) & 7] as u64);
																v800 = eq64(a0, splat64(v798 as u64));
																v801 = bic_r(v793, v800);
																v802 = any(&v801);
																if v802 {
																	v805 = (fp as u64).wrapping_add(14336);
																	v806 = (fp as u64).wrapping_add(48128);
																	ie6602ad39e268666(cx, fp.wrapping_add(39424), v793[0], v793[1], a0[0], a0[1], a0[2], a0[3], v781[0], v781[1], v805.wrapping_sub(v806));
																	break 'b166;
																} else {
																	v810 = (fp as u64).wrapping_add(14336);
																	v811 = (fp as u64).wrapping_add(48128);
																	ifb83bfaadca1cf06(cx, fp.wrapping_add(39424), v793[0], v793[1], v798, v781[0], v781[1], v810.wrapping_sub(v811));
																	break 'b166;
																}
															}
															v816 = ld_u32(((fp as u64).wrapping_add(14336).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v817 = bsl_r(v793, v816, v781);
															v818 = bic_r(v793, v773);
															(v780, v781) = (v818, v817);
															continue 'l143;
														} else {
															break 'b158;
														}
													} else {
														break 'b158;
													}
												}
												'b168: {
													v785 = ceq_r(v781, v495);
													v786 = and_r(v774, v785);
													v787 = any(&v786);
													if v787 {
														v820 = bsl_r(v786, v502, v781);
														(v829, v830, v831, v832, v833, v834) = (v786, v820, splat(v18 as u32), v773, v696, v772);
														'l167: loop {
															'b181: {
																v835 = any(&v829);
																if v835 {
																	v842 = cne_r(v830, v495);
																	v843 = and_r(v829, v842);
																	v844 = any(&v843);
																	if v844 {
																		'b187: {
																			v847 = fla((fp as u64).wrapping_add(14336), 80);
																			v848 = fla((fp as u64).wrapping_add(16896), 80);
																			v849 = (l64(a0)[first(&v843) & 7] as u64);
																			v851 = eq64(a0, splat64(v849 as u64));
																			v852 = bic_r(v843, v851);
																			v853 = any(&v852);
																			if v853 {
																				v856 = (fp as u64).wrapping_add(16896);
																				v857 = (fp as u64).wrapping_add(48128);
																				ie6602ad39e268666(cx, fp.wrapping_add(39424), v843[0], v843[1], a0[0], a0[1], a0[2], a0[3], v830[0], v830[1], v856.wrapping_sub(v857));
																				break 'b187;
																			} else {
																				v861 = (fp as u64).wrapping_add(16896);
																				v862 = (fp as u64).wrapping_add(48128);
																				ifb83bfaadca1cf06(cx, fp.wrapping_add(39424), v843[0], v843[1], v849, v830[0], v830[1], v861.wrapping_sub(v862));
																				break 'b187;
																			}
																		}
																		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(16896), &v843, 80);
																		v868 = ld_u32(((fp as u64).wrapping_add(16896).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v869 = bsl_r(v843, v868, v831);
																		v870 = ibdef143e38c1715e(cx, fp.wrapping_add(39424), v843[0], v843[1], v847[0], v847[1], v847[2], v847[3]);
																		(v872, v873, v874, v875, v876) = (v843, 0u32, v832, v833, v834);
																		'l191: loop {
																			'b199: {
																				v877 = any(&v872);
																				if v877 {
																					v886 = clt_r(splat(v873 as u32), v870);
																					v887 = and_r(v872, v886);
																					v888 = any(&v887);
																					if v888 {
																						'b205: {
																							v892 = ne64(v652, splat64(0u64 as u64));
																							v893 = and_r(v887, v892);
																							v894 = any(&v893);
																							if v894 {
																								{ let mut b = bits(&v893); if b != 0 { let a = l64(add64(v652, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																								break 'b205;
																							} else {
																								break 'b205;
																							}
																						}
																						'b211: {
																							v901 = { let c0: R<2> = splat(v873 as u32); i9b8564ce482d98fa(cx, fp.wrapping_add(39424), v887[0], v887[1], a0[0], a0[1], a0[2], a0[3], v847[0], v847[1], v847[2], v847[3], c0[0], c0[1]) };
																							v902 = ceq_r(v901, splat(4294967295u32 as u32));
																							v904 = orr_r(v902, cge_r(v901, v517));
																							v905 = v904;
																							v906 = bic_r(v887, v905);
																							v907 = any(&v906);
																							if v907 {
																								v909 = i44955e1e9320efe6(cx, fp.wrapping_add(39424), v906[0], v906[1], a0[0], a0[1], a0[2], a0[3], v869[0], v869[1], v901[0], v901[1]);
																								v911 = bsl_r(v906, ceq_r(v909, R([vdupq_n_u32(0); 2])), v904);
																								v914 = v911;
																								break 'b211;
																							} else {
																								v914 = v904;
																								break 'b211;
																							}
																						}
																						'b217: {
																							v915 = v914;
																							v916 = bic_r(v887, v915);
																							v917 = any(&v916);
																							if v917 {
																								v919 = i88548afb31be7c00(cx, fp.wrapping_add(39424), v916[0], v916[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], v495[0], v495[1], v901[0], v901[1], v67[0], v67[1]);
																								v921 = bsl_r(v916, ceq_r(v919, R([vdupq_n_u32(0); 2])), v914);
																								v924 = v921;
																								break 'b217;
																							} else {
																								v924 = v914;
																								break 'b217;
																							}
																						}
																						'b225: {
																							v925 = v924;
																							v926 = bic_r(v887, v925);
																							v927 = any(&v926);
																							if v927 {
																								v929 = i21fe5abc3b276471(cx, fp.wrapping_add(39424), v926[0], v926[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], v901[0], v901[1], (-1i64 as i32));
																								v931 = bsl_r(v926, ceq_r(v929, R([vdupq_n_u32(0); 2])), v924);
																								v934 = v931;
																								break 'b225;
																							} else {
																								v934 = v924;
																								break 'b225;
																							}
																						}
																						'b233: {
																							v935 = v934;
																							v936 = and_r(v887, v935);
																							v937 = bic_r(v887, v936);
																							v938 = bic_r(v937, v874);
																							v939 = any(&v938);
																							if v939 {
																								'b234: {
																									v941 = ic87f9bc4bfd9c9ea(cx, fp.wrapping_add(39424), v938[0], v938[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], a6, v901[0], v901[1], v531[0], v531[1], v495[0], v495[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v875[0], v875[1]);
																									v942 = bsl_r(v938, v941, v875);
																									if a3 {
																										v952 = bsl_r(v938, cgt_r(v942, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																										v955 = v952;
																										break 'b234;
																									} else {
																										v955 = splat(if a3 { u32::MAX } else { 0 });
																										break 'b234;
																									}
																								}
																								v956 = v955;
																								v957 = and_r(v938, v956);
																								v958 = bsl_r(v957, v942, v876);
																								v959 = orr_r(v874, v957);
																								(v945, v946, v947) = (v959, v942, v958);
																								break 'b233;
																							} else {
																								(v945, v946, v947) = (v874, v875, v876);
																								break 'b233;
																							}
																						}
																						v948 = bic_r(v887, v945);
																						v949 = any(&v948);
																						if v949 {
																							v961 = v873.wrapping_add(1u32);
																							(v872, v873, v874, v875, v876) = (v948, v961, v945, v946, v947);
																							continue 'l191;
																						} else {
																							(v879, v880, v881) = (v945, v946, v947);
																							break 'b199;
																						}
																					} else {
																						(v879, v880, v881) = (v874, v875, v876);
																						break 'b199;
																					}
																				} else {
																					(v879, v880, v881) = (v874, v875, v876);
																					break 'b199;
																				}
																			}
																			v882 = bic_r(v843, v879);
																			v883 = bsl_r(v882, v869, v830);
																			(v829, v830, v831, v832, v833, v834) = (v882, v883, v869, v879, v880, v881);
																			continue 'l167;
																		}
																	} else {
																		break 'b181;
																	}
																} else {
																	break 'b181;
																}
															}
															v837 = bic_r(v786, v832);
															v838 = bsl_r(v837, v833, v834);
															v839 = orr_r(v832, v837);
															(v823, v824, v825) = (v839, v833, v838);
															break 'b168;
														}
													} else {
														(v823, v824, v825) = (v773, v696, v772);
														break 'b168;
													}
												}
												v826 = bic_r(v774, v823);
												v827 = any(&v826);
												if v827 {
													(v966, v967, v968, v969, v970) = (v826, 0u32, v823, v824, v825);
													'l182: loop {
														'b190: {
															v971 = any(&v966);
															if v971 {
																v980 = clt_r(splat(v967 as u32), v517);
																v981 = and_r(v966, v980);
																v982 = any(&v981);
																if v982 {
																	'b196: {
																		v986 = ne64(v652, splat64(0u64 as u64));
																		v987 = and_r(v981, v986);
																		v988 = any(&v987);
																		if v988 {
																			{ let mut b = bits(&v987); if b != 0 { let a = l64(add64(v652, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																			break 'b196;
																		} else {
																			break 'b196;
																		}
																	}
																	'b204: {
																		v995 = { let c0: R<2> = splat(v967 as u32); i44955e1e9320efe6(cx, fp.wrapping_add(39424), v981[0], v981[1], a0[0], a0[1], a0[2], a0[3], v495[0], v495[1], c0[0], c0[1]) };
																		v996 = ceq_r(v995, R([vdupq_n_u32(0); 2]));
																		v997 = v996;
																		v998 = bic_r(v981, v997);
																		v999 = any(&v998);
																		if v999 {
																			v1001 = { let c0: R<2> = splat(v967 as u32); i44955e1e9320efe6(cx, fp.wrapping_add(39424), v998[0], v998[1], a0[0], a0[1], a0[2], a0[3], v502[0], v502[1], c0[0], c0[1]) };
																			v1002 = bsl_r(v998, v1001, v996);
																			v1005 = v1002;
																			break 'b204;
																		} else {
																			v1005 = v996;
																			break 'b204;
																		}
																	}
																	'b210: {
																		v1006 = v1005;
																		v1007 = bic_r(v981, v1006);
																		v1008 = any(&v1007);
																		if v1008 {
																			v1010 = { let c0: R<2> = splat(v967 as u32); i88548afb31be7c00(cx, fp.wrapping_add(39424), v1007[0], v1007[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], v495[0], v495[1], c0[0], c0[1], v67[0], v67[1]) };
																			v1012 = bsl_r(v1007, ceq_r(v1010, R([vdupq_n_u32(0); 2])), v1005);
																			v1015 = v1012;
																			break 'b210;
																		} else {
																			v1015 = v1005;
																			break 'b210;
																		}
																	}
																	'b216: {
																		v1016 = v1015;
																		v1017 = bic_r(v981, v1016);
																		v1018 = any(&v1017);
																		if v1018 {
																			v1020 = { let c0: R<2> = splat(v967 as u32); i21fe5abc3b276471(cx, fp.wrapping_add(39424), v1017[0], v1017[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], c0[0], c0[1], (-1i64 as i32)) };
																			v1022 = bsl_r(v1017, ceq_r(v1020, R([vdupq_n_u32(0); 2])), v1015);
																			v1025 = v1022;
																			break 'b216;
																		} else {
																			v1025 = v1015;
																			break 'b216;
																		}
																	}
																	'b224: {
																		v1026 = v1025;
																		v1027 = and_r(v981, v1026);
																		v1028 = bic_r(v981, v1027);
																		v1029 = bic_r(v1028, v968);
																		v1030 = any(&v1029);
																		if v1030 {
																			'b226: {
																				v1032 = { let c0: R<2> = splat(v967 as u32); ic87f9bc4bfd9c9ea(cx, fp.wrapping_add(39424), v1029[0], v1029[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v53[0], v53[1], a6, c0[0], c0[1], v531[0], v531[1], v495[0], v495[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v969[0], v969[1]) };
																				v1033 = bsl_r(v1029, v1032, v969);
																				if a3 {
																					v1043 = bsl_r(v1029, cgt_r(v1033, splat(0u32 as u32)), splat(if a3 { u32::MAX } else { 0 }));
																					v1046 = v1043;
																					break 'b226;
																				} else {
																					v1046 = splat(if a3 { u32::MAX } else { 0 });
																					break 'b226;
																				}
																			}
																			v1047 = v1046;
																			v1048 = and_r(v1029, v1047);
																			v1049 = bsl_r(v1048, v1033, v970);
																			v1050 = orr_r(v968, v1048);
																			(v1036, v1037, v1038) = (v1050, v1033, v1049);
																			break 'b224;
																		} else {
																			(v1036, v1037, v1038) = (v968, v969, v970);
																			break 'b224;
																		}
																	}
																	v1039 = bic_r(v981, v1036);
																	v1040 = any(&v1039);
																	if v1040 {
																		v1052 = v967.wrapping_add(1u32);
																		(v966, v967, v968, v969, v970) = (v1039, v1052, v1036, v1037, v1038);
																		continue 'l182;
																	} else {
																		(v973, v974, v975) = (v1036, v1037, v1038);
																		break 'b190;
																	}
																} else {
																	(v973, v974, v975) = (v968, v969, v970);
																	break 'b190;
																}
															} else {
																(v973, v974, v975) = (v968, v969, v970);
																break 'b190;
															}
														}
														v976 = bic_r(v826, v973);
														v977 = bsl_r(v976, v974, v975);
														v57 = v977;
														break 'b5;
													}
												} else {
													v57 = v825;
													break 'b5;
												}
											}
										} else {
											v57 = v772;
											break 'b5;
										}
									} else {
										v57 = v697;
										break 'b5;
									}
								}
							} else {
								v57 = v564;
								break 'b5;
							}
						} else {
							v57 = v482;
							break 'b5;
						}
					} else {
						v57 = v386;
						break 'b5;
					}
				} else {
					v57 = v116;
					break 'b5;
				}
			} else {
				v57 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v55 = ib8d64d8da8a8de81(cx, fp.wrapping_add(0), v3[0], v3[1], v34, a1[0], a1[1], a2[0], a2[1], a3, v38, a5[0], a5[1], a6);
			v57 = v55;
			break 'b5;
		}
	}
	return v57;
}

