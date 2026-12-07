//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_header_items_inner`, called.
pub(super) unsafe extern "C" fn ia3b8e0364655f5e0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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

/// `wv_lost`, called.
pub(super) unsafe extern "C" fn ia3bfba4b16a145eb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: bool;
	let mut v28: bool;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i96c64b0b4e668ba2(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, a3, a4);
			v25 = (v24 == 4294967295u32);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v22;
			break 'b3;
		}
	}
	return v28;
}

/// `sk_page_remove`, called.
pub(super) unsafe extern "C" fn ia4a034bc49016cbe(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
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

/// `unheld_one`, called.
pub(super) unsafe extern "C" fn ia4dc529cf49d7c37(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u32, a5: u32, a6: u64, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a7 = R([a7_0, a7_1]);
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
	let mut v108: u64;
	let mut v109: R<2>;
	let mut v104: R<4>;
	let mut v122: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = i7f093c5eff2fbced(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, a1, a2[0], a2[1]);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = i56aa21fd85eda3c0(cx, fp.wrapping_add(9216), v24[0], v24[1], a0, a1, a2[0], a2[1], a5);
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
								v57 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
								v58 = { let c0: R<2> = splat(0u32 as u32); i543c30cebb7cc633(cx, fp.wrapping_add(9216), v52[0], v52[1], a3, v57[0], v57[1], c0[0], c0[1]) };
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v67 = mul_r(splat(4u32 as u32), v57);
									v72 = ld_u32((0u64.wrapping_add((v66 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v61, v67), 1);
									v74 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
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
											v104 = i56aa21fd85eda3c0(cx, fp.wrapping_add(9216), v47[0], v47[1], a0, a1, a2[0], a2[1], v103);
											i66de3f004b0ce84b(cx, fp.wrapping_add(9216), v47[0], v47[1], a6, a7[0], a7[1], v103, v104[0], v104[1], v104[2], v104[3]);
											if v48 {
												v122 = v103.wrapping_add(1u32);
												if v48 {
													if ((v122 < a4)) {
														v103 = v122;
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
							v108 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v109 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v108 as u64)).wrapping_add((a6 as u64))) as *mut u8, v109, 1, v47, splat((-1i64 as i32) as u32));
							i87b854292e080df3(cx, fp.wrapping_add(10752), v47[0], v47[1], a6, a7[0], a7[1], (-1i64 as i32));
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

/// `house_header_inner`, called.
pub(super) unsafe extern "C" fn ia4e62c303319d666(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v91: R<4>;
	let mut v92: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v100: u32;
	let mut v104: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v125: bool;
	let mut v122: u32;
	let mut v123: bool;
	let mut v130: R<2>;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: u32;
	let mut v144: u64;
	let mut v148: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v283: u32;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v288: u64;
	v36 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v36[0], v36[1], v87.wrapping_sub(v88));
	v91 = fla((fp as u64).wrapping_add(7936), 176);
	v92 = (l64(v91)[first(&v36) & 7] as u64);
	core::ptr::copy((v92 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v95 = (((v87.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v96 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v36[0], v36[1], a27);
	if ((v96 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v100 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v36[0], v36[1], v96);
			v104 = a1.wrapping_add((((v96.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v107 = a2.wrapping_add(((v96.wrapping_mul(v85) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = a4.wrapping_add(v113);
			v115 = a5.wrapping_add(v113);
			v117 = (((v115.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v118 = (v117 != 0u32);
			if v118 {
				v125 = v118;
				break 'b5;
			} else {
				v122 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v123 = (v122 != 0u32);
				v125 = v123;
				break 'b5;
			}
		}
		if v125 {
			return ;
		} else {
			v130 = add_r(splat(a27.wrapping_sub(v100).wrapping_mul(8u32) as u32), a28);
			v135 = (((v114.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v137 = cge_r(v130, splat(v135 as u32));
			v138 = and_r(v36, v137);
			v139 = bic_r(v36, v138);
			v140 = any(&v139);
			if v140 {
				v143 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v143);
				i4cb43fe64da248f5(cx, fp.wrapping_add(20480), v139[0], v139[1], v144, v107.wrapping_add(16u64), 16u32);
				v148 = (((v107.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
				if ((((v148.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v154 = v104.wrapping_add(8u64);
					v155 = (((v154 as u64)) as *const u32).read_unaligned();
					v156 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v155);
					(((v156.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
					v159 = (((v154 as u64)) as *const u32).read_unaligned();
					v160 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v159);
					(((v160.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v163 = (((v154 as u64)) as *const u32).read_unaligned();
					v164 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v163);
					(((v164.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v167 = (((v154 as u64)) as *const u32).read_unaligned();
					v168 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v167);
					(((v168.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v171 = (((v154 as u64)) as *const u32).read_unaligned();
					v172 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v171);
					(((v172.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v175 = (((v154 as u64)) as *const u32).read_unaligned();
					v176 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v175);
					(((v176.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v179 = (((v154 as u64)) as *const u32).read_unaligned();
					v180 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v179);
					(((v180.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v183 = (((v154 as u64)) as *const u32).read_unaligned();
					v184 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v183);
					(((v184.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v187 = (((v154 as u64)) as *const u32).read_unaligned();
					v188 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v187);
					(((v188.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
					v191 = (((v154 as u64)) as *const u32).read_unaligned();
					v192 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v191);
					(((v192.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
					v195 = (((v154 as u64)) as *const u32).read_unaligned();
					v196 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v195);
					(((v196.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v199 = (((v154 as u64)) as *const u32).read_unaligned();
					v200 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v199);
					(((v200.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v203 = (((v154 as u64)) as *const u32).read_unaligned();
					v204 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v203);
					(((v204.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v207 = (((v154 as u64)) as *const u32).read_unaligned();
					v208 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v207);
					(((v208.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
					v211 = (((v154 as u64)) as *const u32).read_unaligned();
					v212 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v211);
					(((v212.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v215 = (((v154 as u64)) as *const u32).read_unaligned();
					v216 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v215);
					(((v216.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v219 = (((v154 as u64)) as *const u32).read_unaligned();
					v220 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v219);
					(((v220.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v223 = (((v154 as u64)) as *const u32).read_unaligned();
					v224 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v223);
					(((v224.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v227 = (((v154 as u64)) as *const u32).read_unaligned();
					v228 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v227);
					(((v228.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v231 = (((v154 as u64)) as *const u32).read_unaligned();
					v232 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v231);
					(((v232.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v235 = (((v154 as u64)) as *const u32).read_unaligned();
					v236 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v235);
					(((v236.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v239 = (((v154 as u64)) as *const u32).read_unaligned();
					v240 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v239);
					(((v240.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v243 = (((v154 as u64)) as *const u32).read_unaligned();
					v244 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v243);
					(((v244.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v247 = (((v154 as u64)) as *const u32).read_unaligned();
					v248 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v247);
					(((v248.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v251 = (((v154 as u64)) as *const u32).read_unaligned();
					v252 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v251);
					(((v252.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v255 = (((v154 as u64)) as *const u32).read_unaligned();
					v256 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v255);
					(((v256.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v259 = (((v154 as u64)) as *const u32).read_unaligned();
					v260 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v259);
					(((v260.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v263 = (((v154 as u64)) as *const u32).read_unaligned();
					v264 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v263);
					(((v264.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v267 = (((v154 as u64)) as *const u32).read_unaligned();
					v268 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v267);
					(((v268.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v271 = (((v154 as u64)) as *const u32).read_unaligned();
					v272 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v271);
					(((v272.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v275 = (((v154 as u64)) as *const u32).read_unaligned();
					v276 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v275);
					(((v276.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v279 = (((v154 as u64)) as *const u32).read_unaligned();
					v280 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v279);
					(((v280.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v283 = (((v154 as u64)) as *const u32).read_unaligned();
					v284 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v87, v283);
					v285 = (((v154 as u64)) as *const u32).read_unaligned();
					v286 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v139[0], v139[1], v95, v285);
					v288 = (((v286.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20480), v139[0], v139[1], v284, v288);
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

/// `key_ix`, called.
pub(super) unsafe extern "C" fn ia51eb65f00ffaab7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: u32;
	let mut v38: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: i32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	'b5: {
		v1 = k;
		v14 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
		v15 = cge_r(splat(a2 as u32), v14);
		v16 = v15;
		v17 = and_r(v1, v16);
		v18 = add64(a1, splat64(4u64 as u64));
		v19 = lda_u32(v18, v17);
		v22 = and_r(v15, clt_r(splat(a2 as u32), v19));
		v23 = and_r(v1, v22);
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			'b8: {
				v27 = lda_u32(v18, v24);
				v29 = clt_r(splat(a2 as u32), v27);
				v30 = bic_r(v24, v29);
				v31 = lda_u32(v18, v30);
				v33 = bsl_r(v30, sub_r(splat(a2 as u32), v31), splat(a2 as u32));
				v35 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if v25 {
					if ((0u32 < v35)) {
						(v40, v41, v42, v43, v44) = (v24, 0u32, v33, splat(4294967295u32 as u32), v23);
						'l9: loop {
							v49 = (((base_on(&v40, (a0.wrapping_add(((64u32.wrapping_add(v41.wrapping_mul(16u32)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v50 = lda_u32(v18, v40);
							v52 = clt_r(splat(a2 as u32), v50);
							v53 = bic_r(v40, v52);
							v55 = (((v49 == 8u32)) as i32);
							v60 = cne_r(bsl_r(v53, splat(((((((v49 & 1u32)) != 0u32)) as i32)) as u32), splat(v55 as u32)), R([vdupq_n_u32(0); 2]));
							v61 = v60;
							v62 = and_r(v40, v61);
							v64 = bsl_r(v62, sub_r(v42, splat(1u32 as u32)), v42);
							v67 = bsl_r(v62, ceq_r(v42, splat(0u32 as u32)), v60);
							v68 = and_r(v40, v67);
							v69 = bsl_r(v68, splat(v41 as u32), v43);
							v70 = orr_r(v44, v68);
							v71 = bic_r(v40, v70);
							v72 = any(&v71);
							if v72 {
								v84 = v41.wrapping_add(1u32);
								if v72 {
									if ((v84 < v35)) {
										(v40, v41, v42, v43, v44) = (v71, v84, v64, v69, v70);
										continue 'l9;
									} else {
										(v74, v75) = (v70, v69);
										break 'b8;
									}
								} else {
									(v74, v75) = (v70, v69);
									break 'b8;
								}
							} else {
								(v74, v75) = (v70, v69);
								break 'b8;
							}
						}
					} else {
						(v74, v75) = (v23, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v74, v75) = (v23, splat(4294967295u32 as u32));
					break 'b8;
				}
			}
			v76 = bic_r(v24, v74);
			v77 = bsl_r(v76, splat(4294967295u32 as u32), v75);
			v38 = v77;
			break 'b5;
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v38;
}

/// `k0_pass_keep`'s chunk of every lane.
pub(super) unsafe fn ia52cde04a8255582(cx: Cx) {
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
	i7a056f763260938b(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `merge_ranks_inner`, called.
pub(super) unsafe extern "C" fn ia550c9ae44c6c876(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v177: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v191: R<4>;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: u64;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<4>;
	let mut v215: u64;
	let mut v216: u64;
	let mut v219: R<4>;
	let mut v220: u64;
	let mut v221: u64;
	let mut v224: R<4>;
	let mut v225: u64;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v230: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(84480);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(67584), v6[0], v6[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(67584), v6[0], v6[1], a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(67584), v6[0], v6[1], v60);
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
					v108 = (fp as u64).wrapping_add(87552);
					i5eb1e57870d622e9(cx, fp.wrapping_add(67584), v103[0], v103[1], v53, v68, v71, false, v107.wrapping_sub(v108));
					v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = ifb64803d849ff25c(cx, fp.wrapping_add(67584), v103[0], v103[1], v53, v114);
					v116 = fla((fp as u64).wrapping_add(33792), 64);
					v117 = (fp as u64).wrapping_add(33792);
					v118 = (fp as u64).wrapping_add(70656);
					i7489e3539928ab5c(cx, fp.wrapping_add(67584), v103[0], v103[1], v115, v112[0], v112[1], v117.wrapping_sub(v118));
					v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v125 = (((v113 as u64)) as *const u32).read_unaligned();
					v126 = ifb64803d849ff25c(cx, fp.wrapping_add(67584), v103[0], v103[1], v53, v125);
					v128 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v129 = ifb64803d849ff25c(cx, fp.wrapping_add(67584), v103[0], v103[1], v53, v128);
					v130 = fla((fp as u64).wrapping_add(67584), 64);
					cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v103, 64);
					v132 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
					v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v103);
					v135 = fla((fp as u64).wrapping_add(38144), 104);
					v136 = (fp as u64).wrapping_add(38144);
					v137 = (fp as u64).wrapping_add(81408);
					{ let c0: R<4> = splat64(v129 as u64); if90de104be2fec94(cx, fp.wrapping_add(67584), v103[0], v103[1], c0[0], c0[1], c0[2], c0[3], v106[0], v106[1], v106[2], v106[3], v134[0], v134[1], v136.wrapping_sub(v137)) };
					v141 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v143 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v145 = lda_u32_o(add64(v122, splat64(20u64 as u64)), v103);
					v147 = clt_r(v94, v145);
					v148 = and_r(v103, v147);
					v149 = any(&v148);
					if v149 {
						{ let c0: R<4> = splat64(v126 as u64); i31974468ce43f3b9(cx, fp.wrapping_add(67584), v148[0], v148[1], v106[0], v106[1], v106[2], v106[3], v116[0], v116[1], v116[2], v116[3], v135[0], v135[1], v135[2], v135[3], c0[0], c0[1], c0[2], c0[3], v94[0], v94[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v103, 64);
					v156 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
					v158 = lda_u32_o(add64(v156, splat64(0u64 as u64)), v103);
					v160 = clt_r(v94, v158);
					v161 = and_r(v103, v160);
					v162 = any(&v161);
					if v162 {
						cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v161, 64);
						v165 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
						v166 = fla((fp as u64).wrapping_add(67608), 64);
						v167 = ld_u32(((fp as u64).wrapping_add(67608)) as *const u8, iota(0), 64);
						v168 = fla((fp as u64).wrapping_add(67628), 64);
						v169 = ld_u32(((fp as u64).wrapping_add(67628)) as *const u8, iota(0), 64);
						v170 = fla((fp as u64).wrapping_add(70144), 16);
						stj_u64(v161, v165, |j| (((fp as u64).wrapping_add(70144).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v161, v167, |j| (((fp as u64).wrapping_add(70144).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v161, v169, |j| (((fp as u64).wrapping_add(70144).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v177 = fla((fp as u64).wrapping_add(44800), 16);
						cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(70144), &v161, 16);
						cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v161, 64);
						v180 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
						v182 = lda_u32_o(add64(v180, splat64(0u64 as u64)), v161);
						v183 = i8511337393f8b868(cx, fp.wrapping_add(67584), v161[0], v161[1], v177[0], v177[1], v177[2], v177[3], v182[0], v182[1], v94[0], v94[1]);
						sta_u32_o(add64(v122, cat_w(add_r(v124, mul_r(splat(4u32 as u32), v183)), R([vdupq_n_u32(0); 2]))), v161, v94);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v191 = fla((fp as u64).wrapping_add(45312), 20);
				v192 = (fp as u64).wrapping_add(45312);
				v193 = (fp as u64).wrapping_add(77312);
				i7d9e44ef9245ee9c(cx, fp.wrapping_add(67584), v103[0], v103[1], v106[0], v106[1], v106[2], v106[3], v192.wrapping_sub(v193));
				v196 = ld_u32(((fp as u64).wrapping_add(45312)) as *const u8, iota(0), 20);
				v197 = fla((fp as u64).wrapping_add(46080), 20);
				v198 = (fp as u64).wrapping_add(46080);
				i7d9e44ef9245ee9c(cx, fp.wrapping_add(67584), v103[0], v103[1], v106[0], v106[1], v106[2], v106[3], v198.wrapping_sub(v193));
				v202 = ld_u32(((fp as u64).wrapping_add(46080).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v203 = add_r(v196, v202);
				cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v103, 64);
				v205 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
				v207 = lda_u32_o(add64(v205, splat64(4u64 as u64)), v103);
				v210 = clt_r(v94, mul_r(v203, v207));
				v211 = and_r(v103, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((fp as u64).wrapping_add(56064), 288);
					v215 = (fp as u64).wrapping_add(56064);
					v216 = (fp as u64).wrapping_add(92672);
					{ let c0: R<4> = splat64(v126 as u64); ib624155ff5af1793(cx, fp.wrapping_add(67584), v211[0], v211[1], v106[0], v106[1], v106[2], v106[3], c0[0], c0[1], c0[2], c0[3], v215.wrapping_sub(v216)) };
					v219 = fla((fp as u64).wrapping_add(46848), 288);
					v220 = (fp as u64).wrapping_add(46848);
					v221 = (fp as u64).wrapping_add(89600);
					{ let c0: R<4> = splat64(v126 as u64); iea53e4a807205d10(cx, fp.wrapping_add(67584), v211[0], v211[1], v135[0], v135[1], v135[2], v135[3], v214[0], v214[1], v214[2], v214[3], c0[0], c0[1], c0[2], c0[3], v220.wrapping_sub(v221)) };
					v224 = fla((fp as u64).wrapping_add(65280), 20);
					v225 = (fp as u64).wrapping_add(65280);
					i7d9e44ef9245ee9c(cx, fp.wrapping_add(67584), v211[0], v211[1], v106[0], v106[1], v106[2], v106[3], v225.wrapping_sub(v193));
					v228 = ld_u32(((fp as u64).wrapping_add(65280)) as *const u8, iota(0), 20);
					v229 = fla((fp as u64).wrapping_add(66048), 20);
					v230 = (fp as u64).wrapping_add(66048);
					i7d9e44ef9245ee9c(cx, fp.wrapping_add(67584), v211[0], v211[1], v106[0], v106[1], v106[2], v106[3], v230.wrapping_sub(v193));
					v234 = ld_u32(((fp as u64).wrapping_add(66048).wrapping_add(8u64)) as *const u8, iota(0), 20);
					v235 = add_r(v228, v234);
					cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v211, 64);
					v237 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
					v239 = lda_u32_o(add64(v237, splat64(4u64 as u64)), v211);
					v241 = { let c0: R<2> = mul_r(v235, v239); if404d155056c3781(cx, fp.wrapping_add(67584), v211[0], v211[1], v219[0], v219[1], v219[2], v219[3], c0[0], c0[1], v94[0], v94[1]) };
					sta_u32_o(add64(v141, cat_w(add_r(v143, mul_r(splat(4u32 as u32), v241)), R([vdupq_n_u32(0); 2]))), v211, v94);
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

/// `wv_run_walk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ia5960e7120519974(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: bool, a5: u64, a6: u32, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v3: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v59: R<2>;
	let mut v50: R<4>;
	let mut v191: u64;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v61: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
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
	let mut v126: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v151: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	'b3: {
		v3 = k;
		v25 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v28 = a0.wrapping_add(200u64);
		v29 = (fp as u64).wrapping_add(13824);
		core::ptr::copy((v28 as u64) as *const u8, (v29 as u64) as *mut u8, 56);
		v31 = (fp as u64).wrapping_add(13876);
		v32 = (((v31 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 2u32);
		if v33 {
			v35 = (fp as u64).wrapping_add(13868);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v37 = (v36 == 1u32);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v33;
			break 'b3;
		}
	}
	'b6: {
		if v40 {
			v42 = (fp as u64).wrapping_add(13864);
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (v43 != 0u32);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v40;
			break 'b6;
		}
	}
	'b9: {
		if v47 {
			v59 = a7;
			break 'b9;
		} else {
			v50 = fla((fp as u64).wrapping_add(10752), 4);
			v191 = (fp as u64).wrapping_add(10752);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v52 = { let c0: R<4> = splat64(a0 as u64); i52b4d3e7f4ad3c54(cx, fp.wrapping_add(13824), v3[0], v3[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], v191) };
			v54 = ceq_r(v52, splat(4294967295u32 as u32));
			v55 = and_r(v3, v54);
			v56 = bic_r(v3, v55);
			v57 = any(&v56);
			if v57 {
				v61 = (fp as u64).wrapping_add(19456);
				core::ptr::copy((v28 as u64) as *const u8, (v61 as u64) as *mut u8, 56);
				v63 = (((v61 as u64)) as *const u64).read_unaligned();
				v64 = (fp as u64).wrapping_add(19488);
				v65 = (((v64 as u64)) as *const u32).read_unaligned();
				v66 = add_r(splat(v65 as u32), a3);
				v70 = ldg_u32_o((0u64.wrapping_add((v63 as u64))) as *const u8, ix_on(v56, v66), 4);
				v71 = if29bf7ac1a461212(cx, fp.wrapping_add(22016), v56[0], v56[1], a0, v70[0], v70[1]);
				v73 = lda_u32(add64(v71, splat64(344u64 as u64)), v56);
				v74 = sub_r(v73, splat(1u32 as u32));
				v75 = i8de33ad058794304(cx, fp.wrapping_add(13824), v56[0], v56[1], a0);
				v78 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v56, v52), 1);
				(v81, v82, v83, v84, v85) = (v56, v78, v55, a7, a7);
				'l12: loop {
					'b17: {
						v86 = any(&v81);
						if v86 {
							v95 = cne_r(v82, splat(0u32 as u32));
							v96 = and_r(v81, v95);
							v97 = any(&v96);
							if v97 {
								'b22: {
									v100 = sub_r(v82, splat(1u32 as u32));
									v101 = { let c0: R<4> = splat64(a0 as u64); i834a3fc37a703dc3(cx, fp.wrapping_add(13824), v96[0], v96[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a2[0], a2[1], v71[0], v71[1], v71[2], v71[3], v100[0], v100[1]) };
									v102 = v101;
									v103 = and_r(v96, v102);
									v104 = any(&v103);
									if v104 {
										if ((v75 != 0u64)) {
											{ let b = bits(&v103); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v75.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
											break 'b22;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								}
								'b27: {
									v111 = lda_u64(add64(v71, splat64(600u64 as u64)), v96);
									v112 = mul_r(splat(4u32 as u32), v100);
									v117 = lda_u32(add64(v71, add64(v111, cat_w(v112, R([vdupq_n_u32(0); 2])))), v96);
									v119 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v117.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v120 = and_r(v96, v119);
									v121 = bic_r(v96, v120);
									v122 = bic_r(v121, v83);
									v123 = any(&v122);
									if v123 {
										'b28: {
											core::ptr::copy((v28 as u64) as *const u8, (v29 as u64) as *mut u8, 56);
											v130 = (((v31 as u64)) as *const u32).read_unaligned();
											v131 = (v130 == 4u32);
											if v131 {
												v140 = (fp as u64).wrapping_add(13868);
												v141 = (((v140 as u64)) as *const u32).read_unaligned();
												v143 = bsl_r(v122, splat(if ((v141 == 1u32)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
												v146 = v143;
												break 'b28;
											} else {
												v146 = splat(if v131 { u32::MAX } else { 0 });
												break 'b28;
											}
										}
										'b33: {
											v147 = v146;
											v148 = and_r(v122, v147);
											v149 = any(&v148);
											if v149 {
												v151 = i6df3337434839141(cx, fp.wrapping_add(13824), v148[0], v148[1], v71[0], v71[1], v71[2], v71[3], v100[0], v100[1], v74[0], v74[1]);
												v154 = bsl_r(v148, lt64s(splat64(((v27 as i64)) as u64), v151), v146);
												v157 = v154;
												break 'b33;
											} else {
												v157 = v146;
												break 'b33;
											}
										}
										v158 = v157;
										v159 = and_r(v122, v158);
										v160 = orr_r(v120, v159);
										v161 = bic_r(v122, v160);
										v162 = bic_r(v161, v83);
										v163 = any(&v162);
										if v163 {
											v165 = { let c0: R<4> = splat64(a0 as u64); i46157579c6427d57(cx, fp.wrapping_add(13824), v162[0], v162[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a2[0], a2[1], v71[0], v71[1], v71[2], v71[3], v100[0], v100[1]) };
											v167 = ceq_r(v165, R([vdupq_n_u32(0); 2]));
											v168 = and_r(v162, v167);
											v169 = orr_r(v160, v168);
											v170 = bic_r(v162, v169);
											v171 = bic_r(v170, v83);
											v172 = any(&v171);
											if v172 {
												v176 = { let c0: R<2> = orr_r(v100, splat(2147483648u32 as u32)); let c1: R<2> = splat((1i64 as i32) as u32); i86c478eee8c49f87(cx, fp.wrapping_add(13824), v171[0], v171[1], a0, a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], c1[0], c1[1], a5, a6, v84[0], v84[1]) };
												v177 = bsl_r(v171, v176, v84);
												if a4 {
													v180 = bsl_r(v171, v176, v85);
													v181 = orr_r(v83, v171);
													(v134, v135, v136) = (v181, v177, v180);
													break 'b27;
												} else {
													(v134, v135, v136) = (v83, v177, v85);
													break 'b27;
												}
											} else {
												(v134, v135, v136) = (v83, v84, v85);
												break 'b27;
											}
										} else {
											(v134, v135, v136) = (v83, v84, v85);
											break 'b27;
										}
									} else {
										(v134, v135, v136) = (v83, v84, v85);
										break 'b27;
									}
								}
								v137 = bic_r(v96, v134);
								v138 = any(&v137);
								if v138 {
									v184 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v185 = add_r(v184, v112);
									v188 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v137, v185), 1);
									(v81, v82, v83, v84, v85) = (v137, v188, v134, v135, v136);
									continue 'l12;
								} else {
									(v88, v89, v90) = (v134, v135, v136);
									break 'b17;
								}
							} else {
								(v88, v89, v90) = (v83, v84, v85);
								break 'b17;
							}
						} else {
							(v88, v89, v90) = (v83, v84, v85);
							break 'b17;
						}
					}
					v91 = bic_r(v56, v88);
					v92 = bsl_r(v91, v89, v90);
					v59 = v92;
					break 'b9;
				}
			} else {
				v59 = a7;
				break 'b9;
			}
		}
	}
	return v59;
}

/// `clif_f17_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn ia5c343e72bbdea7a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = ib888d2b624ca93e4(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
	v6 = ieef993e4cfce3bd6(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3, v5);
	return v6;
}

/// `wave_head_settle`'s chunk of every lane.
pub(super) unsafe fn ia5d0fac493d1692c(cx: Cx) {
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
	iaff4d28fedab3037(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `consolidate_digests_items_inner`, called.
pub(super) unsafe extern "C" fn ia5d48c2953723cec(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
								v143 = i6f6012c039c58c8f(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `clif_f16_column`, called.
pub(super) unsafe extern "C" fn ia5e558a9d3066d08(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v38: R<2>;
	let mut v27: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v36: R<2>;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = mul_r(a4, splat(v16 as u32));
		v18 = ic6f0ddecb3d27bbf(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, a2, 0u32);
		v19 = add_r(v17, splat(v18 as u32));
		if ((a3 == 0u32)) {
			v38 = v19;
			break 'b3;
		} else {
			v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v29 = sub_r(splat(v27 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v31 = clt_r(v29, splat(1024u32 as u32));
			v32 = bic_r(v1, v31);
			v33 = bsl_r(v32, splat(1024u32 as u32), v29);
			v34 = ic6f0ddecb3d27bbf(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, a2, a3);
			v36 = add_r(v19, mul_r(v33, splat(v34 as u32)));
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `house_header`'s chunk of every lane.
pub(super) unsafe fn ia6089f351830cf20(cx: Cx) {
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
	ia4e62c303319d666(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wave_join_write_items_inner`, called.
pub(super) unsafe extern "C" fn ia63d070897e84161(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i8de33ad058794304(cx, fp.wrapping_add(27136), v58[0], v58[1], v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v109[0], v109[1], v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v58[0], v58[1], v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v58[0], v58[1]);
		return ;
	} else {
		return ;
	}
}

/// `refs_header_items`'s chunk of every lane.
pub(super) unsafe fn ia664fb8553718b7e(cx: Cx) {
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
	i7c8b9607bd7875e2(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `extra_col`, called.
pub(super) unsafe extern "C" fn ia67089de23cd3b36(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v42: u8;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: u32;
	let mut v56: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (0u32, a1, v5, v11);
			'l3: loop {
				'b9: {
					v21 = 64u32.wrapping_add(v16.wrapping_mul(16u32));
					v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v24 == 32u32)) {
						v35 = v17.wrapping_sub(1u32);
						if ((v17 == 0u32)) {
							v42 = (((a0.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u8).read_unaligned();
							v43 = (v42 as u32);
							v44 = orr_r(v18, v1);
							(v47, v48, v49) = (v44, v35, v43);
							break 'b9;
						} else {
							(v47, v48, v49) = (v18, v35, v19);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v18, v17, v19);
						break 'b9;
					}
				}
				v50 = bic_r(v1, v47);
				v51 = any(&v50);
				if v51 {
					v53 = v16.wrapping_add(1u32);
					if v51 {
						v56 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v53 < v56)) {
							(v16, v17, v18, v19) = (v53, v48, v47, v49);
							continue 'l3;
						} else {
							(v27, v28, v29) = (v47, v48, v49);
							break 'b4;
						}
					} else {
						(v27, v28, v29) = (v47, v48, v49);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v47, v48, v49);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v5, a1, v11);
			break 'b4;
		}
	}
	v30 = bic_r(v1, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `packed_get`, called.
pub(super) unsafe extern "C" fn ia6a05e61aac27a8e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v11: i64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	'b3: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = i71b77df53d5e168a(cx, fp.wrapping_add(2560), v5[0], v5[1], a0, a2[0], a2[1]);
		v14 = lda_u32(add64(v12, splat64(4u64 as u64)), v5);
		v16 = ceq_r(v14, splat(0u32 as u32));
		v17 = and_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i01b6dd993b2d08c3(cx, fp.wrapping_add(2560), v17[0], v17[1], v12[0], v12[1], v12[2], v12[3], a1[0], a1[1]);
			(v23, v24) = (v17, v20);
			break 'b3;
		} else {
			(v23, v24) = (v10, splat64(v11 as u64));
			break 'b3;
		}
	}
	'b8: {
		v25 = bic_r(v5, v23);
		v26 = any(&v25);
		if v26 {
			v28 = i905d42d9261e2d9f(cx, fp.wrapping_add(2560), v25[0], v25[1], a0, 0u32);
			v29 = i8271b9a2a754403f(cx, fp.wrapping_add(2560), v25[0], v25[1], v28, a1[0], a1[1]);
			v31 = { let c0: R<4> = add64(v12, splat64(8u64 as u64)); i9d95321c1ed2d317(cx, fp.wrapping_add(2560), v25[0], v25[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1]) };
			v33 = lda_u32(add64(v12, splat64(0u64 as u64)), v25);
			v35 = ceq_r(v33, splat(0u32 as u32));
			v36 = and_r(v25, v35);
			v38 = bsl_w(v36, add64(v31, v29), v24);
			v39 = orr_r(v23, v36);
			v40 = bic_r(v25, v39);
			v41 = any(&v40);
			if v41 {
				v47 = { let c0: R<4> = add64(v12, splat64(72u64 as u64)); i9d95321c1ed2d317(cx, fp.wrapping_add(2560), v40[0], v40[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1]) };
				v48 = cat_w(v33, R([vdupq_n_u32(0); 2]));
				v52 = add64(v47, and_r(v29, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v48), splat(63))), splat64((1i64 as i64) as u64))));
				v55 = add64(v31, sarv64(v29, and_r(lo::<2, 4>(v48), splat(63))));
				v57 = shlv64(v55, and_r(lo::<2, 4>(cat_w(v33, R([vdupq_n_u32(0); 2]))), splat(63)));
				v61 = bsl_w(v40, orr_r(v57, v52), v38);
				v44 = v61;
				break 'b8;
			} else {
				v44 = v38;
				break 'b8;
			}
		} else {
			v44 = v24;
			break 'b8;
		}
	}
	return v44;
}

/// `enc_rel`, called.
pub(super) unsafe extern "C" fn ia6c0de985441c539(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v26: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: u8;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: u8;
	let mut v59: u32;
	let mut v64: u32;
	let mut v66: R<2>;
	'b4: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23) = (v14, 0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v24 = any(&v21);
					if v24 {
						v36 = clt_r(a1, splat(8u32 as u32));
						v37 = bic_r(v21, v36);
						v40 = clt_r(splat(v22 as u32), bsl_r(v37, splat(8u32 as u32), a1));
						v41 = and_r(v21, v40);
						v42 = any(&v41);
						if v42 {
							v45 = v23;
							v46 = bic_r(v41, v45);
							v50 = (((base_on(&v46, (a0.wrapping_add(((48u32.wrapping_add(v22) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v54 = bsl_r(v41, orr_r(v23, ceq_r(splat(((v50 as u32)) as u32), a2)), v23);
							v55 = bic_r(v41, v13);
							v56 = any(&v55);
							if v56 {
								v59 = v22.wrapping_add(1u32);
								(v21, v22, v23) = (v55, v59, v54);
								continue 'l3;
							} else {
								v26 = v54;
								break 'b9;
							}
						} else {
							v26 = v23;
							break 'b9;
						}
					} else {
						v26 = v23;
						break 'b9;
					}
				}
				'b14: {
					v28 = ceq_r(v26, R([vdupq_n_u32(0); 2]));
					v29 = bic_r(v14, v28);
					v31 = (((base_on(&v29, (a0.wrapping_add(48u64) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v31 as u32)) == 0u32)) {
						v64 = 1u32;
						break 'b14;
					} else {
						v64 = 0u32;
						break 'b14;
					}
				}
				v66 = bsl_r(v14, bsl_r(v29, splat(v64 as u32), splat(2u32 as u32)), splat(0u32 as u32));
				v19 = v66;
				break 'b4;
			}
		} else {
			v19 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `rr_text`, called.
pub(super) unsafe extern "C" fn ia6cc9af71582808e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v7: R<4>;
	let mut v9: u64;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	v1 = k;
	v7 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	stj_u64(v1, splat64(v9 as u64), |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v11 = fla((fp as u64).wrapping_add(520), 24);
	v12 = a0.wrapping_add(8u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = a0.wrapping_add(40u64);
	v15 = (((v12 as u64)) as *const u64).read_unaligned();
	v16 = i8f4d2eaf870ffd38(cx, fp.wrapping_add(2560), v1[0], v1[1], v13, v14, v15, a1[0], a1[1]);
	stj_u32(v1, v16, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(524), 24);
	v19 = (((v12 as u64)) as *const u64).read_unaligned();
	v20 = (((v12 as u64)) as *const u64).read_unaligned();
	v21 = i9130a61f74e210a1(cx, fp.wrapping_add(2560), v1[0], v1[1], v19, v14, v20, a1[0], a1[1]);
	stj_u32(v1, v21, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `wave_retract_clear_items`'s chunk of every lane.
pub(super) unsafe fn ia6d229a704ff4d6b(cx: Cx) {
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
	if9b5220d5f943d76(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_f16_parent_step`, called.
pub(super) unsafe extern "C" fn ia6e042ad773abe1c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a2 as u64); i07e2febf9a8e2eb6(cx, fp.wrapping_add(4096), v16[0], v16[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a1[2], a1[3], c1[0], c1[1], c1[2], c1[3], 0u32, v19[0], v19[1]) };
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 2])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<2, 4>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 2]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `desc_row`, called.
pub(super) unsafe extern "C" fn ia6fe039ff9eeefd2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}

/// `wave_semi_count_inner`, called.
pub(super) unsafe extern "C" fn ia7026928866415f7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v11: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v118: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: R<2>;
	let mut v161: u32;
	let mut v165: R<2>;
	let mut v167: R<4>;
	v11 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(41984);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(25088), v11[0], v11[1], v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7936), 176);
	v62 = (l64(v61)[first(&v11) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v11[0], v11[1], a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v11[0], v11[1], v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v96 = v72.wrapping_add(24u64);
			v97 = (((v96 as u64)) as *const u32).read_unaligned();
			v98 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v57, v97);
			v100 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v101 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v57, v100);
			v103 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v108 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v57, v107);
			v109 = (fp as u64).wrapping_add(19712);
			v110 = (fp as u64).wrapping_add(28672);
			i03e130c56ffe4eeb(cx, fp.wrapping_add(25088), v11[0], v11[1], v72, v98, v101, 8u32, v103, v105, v108, v109.wrapping_sub(v110));
			v113 = fla((fp as u64).wrapping_add(19712), 56);
			v114 = (l64(v113)[first(&v11) & 7] as u64);
			core::ptr::copy((v114 as u64) as *const u8, (v109 as u64) as *mut u8, 56);
			v118 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v123 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v11, v125);
			v127 = bic_r(v11, v126);
			v128 = any(&v127);
			if v128 {
				v131 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v127[0], v127[1], v57, v131);
				v134 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v127[0], v127[1], v57, v134);
				v136 = v72.wrapping_add(20u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v127[0], v127[1], v57, v137);
				v139 = (((v75 as u64)) as *const u32).read_unaligned();
				v140 = { let c0: R<4> = splat64(v132 as u64); i5361d1fdcd9d73cf(cx, fp.wrapping_add(25088), v127[0], v127[1], c0[0], c0[1], c0[2], c0[3], v138, v135, v118[0], v118[1], v139, 3u32) };
				v142 = ceq_r(v140, splat(4294967295u32 as u32));
				v143 = and_r(v127, v142);
				v144 = orr_r(v126, v143);
				v145 = bic_r(v127, v144);
				v146 = any(&v145);
				if v146 {
					v150 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v151 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v145[0], v145[1], v57, v150);
					v153 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v154 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v145[0], v145[1], v57, v153);
					v155 = (((v136 as u64)) as *const u32).read_unaligned();
					v156 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v145[0], v145[1], v57, v155);
					v157 = (((v96 as u64)) as *const u32).read_unaligned();
					v158 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v145[0], v145[1], v57, v157);
					v159 = { let c0: R<4> = splat64(v57 as u64); let c1: R<4> = splat64(v151 as u64); i5e8ae9c2e01b6130(cx, fp.wrapping_add(25088), v145[0], v145[1], c0[0], c0[1], c0[2], c0[3], v132, c1[0], c1[1], c1[2], c1[3], v154, v156, v158, v109, v135, v118[0], v118[1], v140[0], v140[1], 3u32) };
					v161 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v165 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v161 as u32), v118), splat(3u32 as u32))));
					v167 = add64(splat64(v135 as u64), cat_w(v165, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v135 as u64))) as *mut u8, v165, 1, v145, orr_r(splat(805306368u32 as u32), v159));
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

