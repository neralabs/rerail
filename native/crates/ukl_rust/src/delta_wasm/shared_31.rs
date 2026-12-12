//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55b02ebd707150bd(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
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
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `ch_ctx_var`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55d1865abe0c00f7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v29: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v31: R<2>;
	let mut v55: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v45: R<4>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v20 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
			(v26, v27, v28) = (v0, 0u32, v20);
			'l3: loop {
				'b9: {
					v29 = any(&v26);
					if v29 {
						v48 = clt_r(splat(v27 as u32), a2);
						v49 = and_r(v26, v48);
						v50 = any(&v49);
						if v50 {
							v55 = bsl_r(v49, and_r(v28, sub_r(v28, splat(1u32 as u32))), v28);
							if v50 {
								v58 = v27.wrapping_add(1u32);
								(v26, v27, v28) = (v49, v58, v55);
								continue 'l3;
							} else {
								v31 = v55;
								break 'b9;
							}
						} else {
							v31 = v28;
							break 'b9;
						}
					} else {
						v31 = v28;
						break 'b9;
					}
				}
				v33 = ceq_r(v31, splat(0u32 as u32));
				v34 = bic_r(v0, v33);
				v37 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vclzq_u32(and_r(v31, sub_r(splat(0u32 as u32), v31)).0[r]); r += 1; } R(_o) };
				v39 = bsl_r(v34, sub_r(splat(31u32 as u32), v37), splat(32u32 as u32));
				v40 = add_r(a1, splat(56u32 as u32));
				v45 = lda_u64_o(add64(a0, cat_w(add_r(v40, mul_r(splat(8u32 as u32), v39)), R([vdupq_n_u32(0); 2]))), v0);
				v24 = v45;
				break 'b4;
			}
		} else {
			v22 = i46ef72c5638b9514(cx, fp.wrapping_add(0), v0, v11, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `ch_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i55f97227e989f508(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v53: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v1, splat(12u32 as u32), splat(v14 as u32), v6);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v36 = clt_r(v27, a2);
						v37 = and_r(v26, v36);
						v38 = any(&v37);
						if v38 {
							v46 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v27, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
							(v49, v50, v51, v52) = (v37, 0u32, v28, v29);
							'l10: loop {
								'b15: {
									v53 = any(&v49);
									if v53 {
										v64 = clt_r(splat(v50 as u32), v46);
										v65 = and_r(v49, v64);
										v66 = any(&v65);
										if v66 {
											'b20: {
												v69 = add_r(v27, splat(8u32 as u32));
												v71 = add_r(v69, splat(4u32.wrapping_mul(v50) as u32));
												v73 = cge_r(v71, a2);
												v74 = and_r(v65, v73);
												v75 = bsl_r(v74, splat(4294967295u32 as u32), v51);
												v76 = orr_r(v52, v74);
												v77 = bic_r(v65, v76);
												v78 = any(&v77);
												if v78 {
													'b21: {
														v85 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v71)), R([vdupq_n_u32(0); 2]))), v77);
														v86 = ceq_r(v85, splat(1u32 as u32));
														v87 = v86;
														v88 = and_r(v77, v87);
														v89 = any(&v88);
														if v89 {
															v99 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v71, splat(2u32 as u32))));
															v102 = lda_u32(add64(a0, cat_w(v99, R([vdupq_n_u32(0); 2]))), v88);
															v103 = cat_w(v102, R([vdupq_n_u32(0); 2]));
															v107 = lda_u32(add64(a0, cat_w(add_r(v99, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v88);
															v113 = bsl_r(v88, eq64(orr_r(v103, shl64(cat_w(v107, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), a3), v86);
															v116 = v113;
															break 'b21;
														} else {
															v116 = v86;
															break 'b21;
														}
													}
													v117 = v116;
													v118 = and_r(v77, v117);
													v119 = bsl_r(v118, v71, v75);
													v120 = orr_r(v76, v118);
													(v92, v93) = (v120, v119);
													break 'b20;
												} else {
													(v92, v93) = (v76, v75);
													break 'b20;
												}
											}
											v94 = bic_r(v65, v92);
											v95 = any(&v94);
											if v95 {
												v122 = v50.wrapping_add(1u32);
												(v49, v50, v51, v52) = (v94, v122, v93, v92);
												continue 'l10;
											} else {
												(v55, v56) = (v92, v93);
												break 'b15;
											}
										} else {
											(v55, v56) = (v52, v51);
											break 'b15;
										}
									} else {
										(v55, v56) = (v52, v51);
										break 'b15;
									}
								}
								v57 = bic_r(v37, v55);
								v61 = bsl_r(v57, add_r(v27, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v46))), v27);
								(v26, v27, v28, v29) = (v57, v61, v56, v55);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v32 = bic_r(v1, v29);
				v33 = bsl_r(v32, splat(4294967295u32 as u32), v28);
				v24 = v33;
				break 'b4;
			}
		} else {
			v22 = ibf9ea962ff9eab33(cx, fp.wrapping_add(0), v1, v15, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `ranged_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i56193cc0f3194663(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v13: R<2>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: i64;
	let mut v39: R<2>;
	let mut v45: R<4>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: u32;
	let mut v70: R<4>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<2, 4>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
		v46 = a1.wrapping_shr(12u32 as u32);
		v47 = (a1 & 4095u32);
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = i5bb09f19d4fa3ece(cx, fp.wrapping_add(3072), v52, add64(v45, splat64(((v46.wrapping_mul(64u32) as u64)) as u64)), splat(v47 as u32));
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = 2u32.wrapping_mul(v46);
			v70 = i5bb09f19d4fa3ece(cx, fp.wrapping_add(3072), v63, add64(v45, splat64(((v66.wrapping_mul(64u32) as u64)) as u64)), splat(v47 as u32));
			v75 = i5bb09f19d4fa3ece(cx, fp.wrapping_add(3072), v63, add64(v45, splat64(((v66.wrapping_add(1u32).wrapping_mul(64u32) as u64)) as u64)), splat(v47 as u32));
			v77 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v79 = cge_r(v77, splat(64u32 as u32));
			v80 = bic_r(v63, v79);
			v81 = v70;
			v83 = shlv64(v81, and_r(lo::<2, 4>(cat_w(v77, R([vdupq_n_u32(0); 2]))), splat(63)));
			v88 = bsl_w(v63, bsl_w(v80, orr_r(v83, v75), v70), v62);
			v91 = v88;
			break 'b6;
		} else {
			v91 = v62;
			break 'b6;
		}
	}
	return v91;
}

/// `wv_ent_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i563033081979e3a7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v27: R<4>;
	v3 = k;
	v11 = sub_r(a1, splat(1u32 as u32));
	v13 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
	v15 = 384u32.wrapping_add(16u32.wrapping_mul(v13));
	v17 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v18 = 8u32.wrapping_mul(v17);
	v20 = add_r(splat(v15 as u32), mul_r(splat(v18 as u32), v11));
	v24 = add_r(v20, mul_r(splat(8u32 as u32), add_r(add_r(a2, splat(1u32 as u32)), splat(0u32 as u32))));
	v27 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	return (lo::<2, 4>(v27));
}

/// `rl_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5632a03a308c1e49(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v17: u32;
	let mut v30: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v30 = a2;
			break 'b3;
		} else {
			v22 = ceq_r(a2, splat(0u32 as u32));
			v23 = bic_r(v0, v22);
			v25 = ceq_r(a2, splat(1u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = bsl_r(v23, bsl_r(v26, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v30 = v28;
			break 'b3;
		}
	}
	return v30;
}

/// `drop_parts_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i56396dc1b1e576ac(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u64;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v58 = (((v50.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v5, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v5, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v48) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v5, v100);
			v102 = bic_r(v5, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v112 = v67.wrapping_add(8u64);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v102, v50, v113);
					v116 = (((v70.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v118 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v102, v50, ((v116 as u32)));
					i98a7ebda611b083b(cx, fp.wrapping_add(20480), v102, v114, v118);
					v120 = (((v112 as u64)) as *const u32).read_unaligned();
					v121 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v102, v50, v120);
					v122 = (((v112 as u64)) as *const u32).read_unaligned();
					v123 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v102, v58, v122);
					v125 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20480), v102, v121, v125);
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

/// `order_passes_again`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i564ddc0504ab2463(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	icd9c2e43db6cc0db(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `text_unicode`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i568e41557433c1b9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v91: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8_o(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 2]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 2]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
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
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = i6ac0138037dc3821(cx, fp.wrapping_add(3584), v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v8);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = icb6c3d977d87e3a7(cx, fp.wrapping_add(3584), v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = lda_u32(v32, v129);
						v132 = and_r(v127, clt_r(v108, v130));
						v133 = v132;
						v134 = and_r(v121, v133);
						v135 = lda_u32(v32, v134);
						v138 = and_r(v132, cgt_r(sub_r(v135, v108), splat(1u32 as u32)));
						v139 = v138;
						v140 = and_r(v121, v139);
						v141 = lda_u64(a0, v140);
						v144 = lda_u8_o(add64(v141, cat_w(v108, R([vdupq_n_u32(0); 2]))), v140);
						v147 = and_r(v138, ceq_r(v144, splat((92i64 as i32) as u32)));
						v148 = v147;
						v149 = and_r(v121, v148);
						v150 = lda_u64(a0, v149);
						v154 = lda_u8_o(add64(v150, cat_w(add_r(v108, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))), v149);
						v158 = and_r(v147, ceq_r(v154, splat((117i64 as i32) as u32)));
						v159 = and_r(v121, v158);
						v160 = any(&v159);
						if v160 {
							'b27: {
								v163 = lda_u64(a0, v159);
								v164 = add_r(v108, splat(2u32 as u32));
								v165 = lda_u32(v32, v159);
								v166 = i6ac0138037dc3821(cx, fp.wrapping_add(3584), v159, v163, v164, v165, 4u32);
								v168 = ceq_r(v166, splat(4294967295u32 as u32));
								v169 = bic_r(v159, v168);
								v170 = any(&v169);
								if v170 {
									v178 = lda_u64(a0, v169);
									v179 = icb6c3d977d87e3a7(cx, fp.wrapping_add(3584), v169, v178, v164, v166);
									v180 = bsl_r(v169, v179, splat(4294967295u32 as u32));
									v183 = v180;
									break 'b27;
								} else {
									v183 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v184 = cge_r(v183, splat(56320u32 as u32));
							v187 = and_r(v184, clt_r(v183, splat(57344u32 as u32)));
							v188 = and_r(v159, v187);
							v189 = any(&v188);
							if v189 {
								sta_u32(a1, v188, v166);
								v194 = add_r(splat(65536u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
								v197 = bsl_r(v188, add_r(v194, sub_r(v183, splat(56320u32 as u32))), v119);
								v198 = orr_r(v120, v188);
								(v173, v174) = (v198, v197);
								break 'b26;
							} else {
								(v173, v174) = (v120, v119);
								break 'b26;
							}
						} else {
							(v173, v174) = (v120, v119);
							break 'b26;
						}
					}
					v175 = bic_r(v121, v173);
					v176 = any(&v175);
					if v176 {
						v201 = clt_r(v114, splat(55296u32 as u32));
						v202 = cge_r(v114, splat(57344u32 as u32));
						v206 = orr_r(v201, and_r(v202, cle_r(v114, splat(1114111u32 as u32))));
						v207 = bic_r(v175, v206);
						v209 = bsl_r(v175, bsl_r(v207, splat(4294967295u32 as u32), v114), v174);
						v51 = v209;
						break 'b5;
					} else {
						v51 = v174;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = i56b95db8ec4f5aae(cx, fp.wrapping_add(0), v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `text_unicode`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i56b95db8ec4f5aae(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v1: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v29: u8;
	let mut v34: u32;
	let mut v35: bool;
	let mut v24: u32;
	let mut v53: u8;
	let mut v55: bool;
	let mut v58: bool;
	let mut v84: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v46: bool;
	let mut v62: u32;
	let mut v79: u32;
	let mut v119: bool;
	let mut v65: bool;
	let mut v141: bool;
	let mut v139: bool;
	let mut v70: u8;
	let mut v72: bool;
	let mut v75: bool;
	let mut v101: u8;
	let mut v143: bool;
	let mut v109: u8;
	let mut v114: u32;
	let mut v115: u32;
	let mut v124: u32;
	let mut v122: u32;
	let mut v133: u32;
	let mut v135: u32;
	'b11: {
		'b12: {
			'b5: {
				v1 = k;
				v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v20 = (((a0 as u64)) as *const u64).read_unaligned();
				v21 = (((a1 as u64)) as *const u32).read_unaligned();
				if ((v21 < v19)) {
					v29 = (((v20.wrapping_add(((v21 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v29 as i32)) == (123i64 as i32))) {
						'b10: {
							v34 = v21.wrapping_add(1u32);
							v35 = (v34 < v19);
							if v35 {
								v53 = (((v20.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
								v55 = (((v53 as i32)) != (125i64 as i32));
								v58 = v55;
								break 'b10;
							} else {
								v58 = v35;
								break 'b10;
							}
						}
						'b18: {
							if v58 {
								v45 = v34;
								'l17: loop {
									v46 = any(&v1);
									if v46 {
										v62 = v45.wrapping_add(1u32);
										if v46 {
											'b41: {
												v65 = (v62 < v19);
												if v65 {
													v70 = (((v20.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
													v72 = (((v70 as i32)) != (125i64 as i32));
													v75 = v72;
													break 'b41;
												} else {
													v75 = v65;
													break 'b41;
												}
											}
											if v75 {
												v45 = v62;
												continue 'l17;
											} else {
												v48 = v62;
												break 'b18;
											}
										} else {
											v48 = v62;
											break 'b18;
										}
									} else {
										v48 = v45;
										break 'b18;
									}
								}
							} else {
								v48 = v34;
								break 'b18;
							}
						}
						if ((v48 < v19)) {
							v79 = v48.wrapping_add(1u32);
							(v38, v39, v40) = (v34, v48, v79);
							break 'b12;
						} else {
							(v38, v39, v40) = (v34, v48, v48);
							break 'b12;
						}
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			}
			v24 = ieca2c148171d6d67(cx, fp.wrapping_add(3584), v1, v20, v21, v19, 4u32);
			if ((v24 == 4294967295u32)) {
				v84 = 4294967295u32;
				break 'b11;
			} else {
				(v38, v39, v40) = (v21, v24, v24);
				break 'b12;
			}
		}
		v41 = ibfcfce43adfc8433(cx, fp.wrapping_add(3584), v1, v20, v38, v39);
		(((a1 as u64)) as *mut u32).write_unaligned(v40);
		if ((v41 == 4294967295u32)) {
			v84 = 4294967295u32;
			break 'b11;
		} else {
			'b27: {
				if ((v41 >= 55296u32)) {
					if ((v41 < 56320u32)) {
						if ((v40 < v19)) {
							if ((v19.wrapping_sub(v40) > 1u32)) {
								v101 = (((v20.wrapping_add(((v40 as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v101 as i32)) == (92i64 as i32))) {
									v109 = (((v20.wrapping_add(((v40.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
									if ((((v109 as i32)) == (117i64 as i32))) {
										'b52: {
											v114 = v40.wrapping_add(2u32);
											v115 = ieca2c148171d6d67(cx, fp.wrapping_add(3584), v1, v20, v114, v19, 4u32);
											if ((v115 == 4294967295u32)) {
												v124 = 4294967295u32;
												break 'b52;
											} else {
												v122 = ibfcfce43adfc8433(cx, fp.wrapping_add(3584), v1, v20, v114, v115);
												v124 = v122;
												break 'b52;
											}
										}
										if ((v124 >= 56320u32)) {
											if ((v124 < 57344u32)) {
												(((a1 as u64)) as *mut u32).write_unaligned(v115);
												v133 = 65536u32.wrapping_add(v41.wrapping_sub(55296u32).wrapping_shl(10u32 as u32));
												v135 = v133.wrapping_add(v124.wrapping_sub(56320u32));
												v84 = v135;
												break 'b11;
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					} else {
						break 'b27;
					}
				} else {
					break 'b27;
				}
			}
			'b38: {
				v119 = (v41 < 55296u32);
				if v119 {
					v141 = v119;
					break 'b38;
				} else {
					v139 = (v41 >= 57344u32);
					if v139 {
						v143 = (v41 <= 1114111u32);
						v141 = v143;
						break 'b38;
					} else {
						v141 = v139;
						break 'b38;
					}
				}
			}
			if v141 {
				v84 = v41;
				break 'b11;
			} else {
				v84 = 4294967295u32;
				break 'b11;
			}
		}
	}
	return v84;
}

/// `wv_rhead`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i56d1215936816878(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a2);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(200u64);
				v44 = (fp as u64).wrapping_add(11264);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 56);
				v46 = (fp as u64).wrapping_add(11304);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (fp as u64).wrapping_add(11308);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = ie915e581677ec3ef(cx, fp.wrapping_add(11264), v40, v17, a2, a3, a4);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `bloom_x`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i56dee4decd6a28aa(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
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

/// `wv_known_mask`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i570f1de959a28ca5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v15: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v46: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v17 = add_r(a1, splat(8u32 as u32));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v10, v17), 1);
				v22 = clt_r(splat(v11 as u32), v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v29 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v11)));
					v30 = add_r(a1, splat(v29 as u32));
					v33 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v30), 1);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, splat(1u32.wrapping_shl(v11 as u32) as u32)), v12);
					if v24 {
						v46 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v23, v46, v43);
						continue 'l1;
					} else {
						v15 = v43;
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

/// `wv_port`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i572d74854ba9e0a4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	'b3: {
		v1 = k;
		v15 = i4c0efb99a3a39508(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3, a4, a5);
		v16 = a2.wrapping_add(324u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(0u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v25 = i7ee742356a8b8fcc(cx, fp.wrapping_add(3072), v1, a0, v24, a4);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v30 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v26 as u32), a3), splat(2u32 as u32))));
		v33 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v30), 1);
		v35 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v33.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
		v36 = v35;
		v37 = and_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			v40 = iffa1d7d609ed7688(cx, fp.wrapping_add(3072), v37, a0, a1, a2, a3, a4);
			v42 = bsl_r(v37, ceq_r(v40, splat(4294967295u32 as u32)), v35);
			v45 = v42;
			break 'b3;
		} else {
			v45 = v35;
			break 'b3;
		}
	}
	'b6: {
		v46 = v45;
		v47 = and_r(v1, v46);
		v48 = any(&v47);
		if v48 {
			v50 = ifaafedcbd5a19246(cx, fp.wrapping_add(3072), v47, a0, v25);
			v52 = bsl_r(v47, ceq_r(v50, R([vdupq_n_u32(0); 2])), v45);
			v55 = v52;
			break 'b6;
		} else {
			v55 = v45;
			break 'b6;
		}
	}
	'b9: {
		v56 = v55;
		v57 = and_r(v1, v56);
		v58 = any(&v57);
		if v58 {
			v60 = if513babfa8717c30(cx, fp.wrapping_add(3072), v57, a0, v25);
			v62 = bsl_r(v57, ceq_r(v60, R([vdupq_n_u32(0); 2])), v55);
			v65 = v62;
			break 'b9;
		} else {
			v65 = v55;
			break 'b9;
		}
	}
	v66 = v65;
	v67 = bic_r(v1, v66);
	return orr_r(v15, bsl_r(v67, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i575000d512658dab(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64, a3: R<2>) -> R<4> {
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
			v20 = i3907c1585cd9e5e6(cx, fp.wrapping_add(4096), v16, splat64(a0 as u64), a1, splat64(a2 as u64), 0u32, v19);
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

/// `phase_encplan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5789909238ab0c35(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v18: R<2>;
	let mut v36: u32;
	let mut v45: i64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v85: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v99: bool;
	let mut v117: u32;
	let mut v120: i64;
	let mut v123: i32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: i64;
	let mut v136: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: i64;
	let mut v146: i32;
	let mut v150: u32;
	let mut v101: u32;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v240: R<2>;
	let mut v241: u32;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v250: R<2>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v247: u32;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v211: R<2>;
	let mut v263: u32;
	let mut v264: u64;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u32;
	let mut v275: u32;
	let mut v276: u64;
	let mut v277: u64;
	let mut v280: u32;
	let mut v282: u32;
	let mut v283: u32;
	let mut v293: u32;
	let mut v294: u64;
	let mut v295: u64;
	let mut v299: u32;
	let mut v300: R<2>;
	let mut v301: u32;
	let mut v302: u32;
	let mut v303: bool;
	let mut v305: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v197: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: u64;
	let mut v206: u64;
	let mut v208: bool;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v309: u32;
	let mut v320: u64;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v331: u32;
	let mut v332: u64;
	let mut v333: u64;
	let mut v334: u64;
	let mut v336: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v341: u64;
	let mut v342: u64;
	let mut v344: u64;
	let mut v346: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v352: u64;
	let mut v355: u32;
	let mut v356: u32;
	let mut v362: u32;
	let mut v363: u64;
	let mut v364: u64;
	let mut v368: i64;
	let mut v370: i64;
	let mut v371: R<4>;
	let mut v372: R<4>;
	let mut v373: u32;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v232: u32;
	let mut v378: bool;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v715: R<2>;
	let mut v716: u32;
	let mut v717: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v313: u32;
	let mut v381: R<4>;
	let mut v385: bool;
	let mut v424: bool;
	let mut v705: u32;
	let mut v719: u32;
	let mut v720: u32;
	let mut v721: u64;
	let mut v723: u64;
	let mut v724: u32;
	let mut v725: u32;
	let mut v728: u32;
	let mut v729: u64;
	let mut v730: u64;
	let mut v731: u64;
	let mut v733: u64;
	let mut v735: u64;
	let mut v737: u64;
	let mut v738: u64;
	let mut v739: u64;
	let mut v741: u64;
	let mut v743: u64;
	let mut v745: u64;
	let mut v747: u64;
	let mut v749: bool;
	let mut v224: u32;
	let mut v314: bool;
	let mut v389: u32;
	let mut v390: u32;
	let mut v396: u32;
	let mut v397: u64;
	let mut v398: u64;
	let mut v401: u64;
	let mut v403: u64;
	let mut v405: u64;
	let mut v406: u64;
	let mut v407: u64;
	let mut v409: u64;
	let mut v411: u64;
	let mut v413: u64;
	let mut v415: u32;
	let mut v676: u32;
	let mut v677: u32;
	let mut v678: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v756: R<2>;
	let mut v760: R<2>;
	let mut v758: bool;
	let mut v317: R<2>;
	let mut v434: u64;
	let mut v427: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v430: u64;
	let mut v432: u64;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v761: R<2>;
	let mut v762: bool;
	let mut v764: u32;
	let mut v766: u32;
	let mut v777: u64;
	let mut v779: bool;
	let mut v435: u64;
	let mut v436: bool;
	let mut v693: u32;
	let mut v694: u32;
	let mut v695: R<2>;
	let mut v697: R<2>;
	let mut v700: R<2>;
	let mut v816: u32;
	let mut v783: R<2>;
	let mut v438: bool;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v786: u32;
	let mut v788: u32;
	let mut v790: u64;
	let mut v791: u32;
	let mut v792: u64;
	let mut v793: u32;
	let mut v807: u64;
	let mut v809: bool;
	let mut v813: R<2>;
	let mut v444: R<2>;
	let mut v445: u32;
	let mut v446: R<4>;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v448: bool;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v563: u32;
	let mut v564: u32;
	let mut v574: u32;
	let mut v575: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v594: u32;
	let mut v596: u32;
	let mut v597: u64;
	let mut v599: u32;
	let mut v600: u32;
	let mut v613: u64;
	let mut v615: u64;
	let mut v618: u64;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v623: u32;
	let mut v625: u32;
	let mut v626: u32;
	let mut v640: u64;
	let mut v642: R<4>;
	let mut v645: R<4>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v648: bool;
	let mut v649: u64;
	let mut v650: u64;
	let mut v478: bool;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v656: u32;
	let mut v657: R<2>;
	let mut v659: u32;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v664: u32;
	let mut v665: R<2>;
	let mut v488: u32;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v554: u32;
	let mut v494: u32;
	let mut v522: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<4>;
	let mut v527: R<2>;
	let mut v501: u32;
	let mut v502: u32;
	let mut v508: u32;
	let mut v509: u64;
	let mut v516: u64;
	let mut v519: u32;
	let mut v542: u64;
	let mut v535: u64;
	let mut v536: u64;
	let mut v537: u64;
	let mut v538: u64;
	let mut v540: u64;
	let mut v544: u64;
	let mut v546: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v45 = 0i64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(248u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (fp as u64).wrapping_add(12800);
						v87 = (fp as u64).wrapping_add(49152);
						i106026b0b5d73570(cx, fp.wrapping_add(44032), v9, v50, v75, v85, v86.wrapping_sub(v87));
						v90 = (fp as u64).wrapping_add(44032);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (fp as u64).wrapping_add(44080);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						i7f05ddec677bec76(cx, fp.wrapping_add(44032), v9, a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
						v99 = any(&v9);
						if v99 {
							v101 = v85.wrapping_add(1u32);
							if v99 {
								if ((v101 < 2u32)) {
									v85 = v101;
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
					if v99 {
						v109 = v75.wrapping_add(1u32);
						if v99 {
							if ((v109 < v55)) {
								v75 = v109;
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
	v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v79 = (v78 as u32);
	if ((v57 == 2u32)) {
		v117 = v79.wrapping_add(8u32);
		v120 = (((v117 & ((!3u32)))) as i64);
		v123 = (((a1.wrapping_add(((v117 as u64))) as u64)) as *const i32).read_unaligned();
		v127 = (v120.wrapping_add((((v123 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v153, v154) = (0u32, v18);
			'l17: loop {
				'b33: {
					v157 = v127.wrapping_add(v153.wrapping_mul(24u32)).wrapping_add(16u32);
					v160 = (((v157 & ((!7u32)))) as i64);
					v163 = (((a1.wrapping_add(((v157 as u64))) as u64)) as *const i32).read_unaligned();
					v167 = (v160.wrapping_add((((v163 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v61)) {
						(v172, v173) = (0u32, v154);
						'l32: loop {
							'b52: {
								v175 = v167.wrapping_add(v172.wrapping_mul(64u32));
								v176 = (fp as u64).wrapping_add(44032);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (fp as u64).wrapping_add(44072);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (fp as u64).wrapping_add(44128);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (fp as u64).wrapping_add(46592);
								v189 = (fp as u64).wrapping_add(55296);
								ib87985ef3efc3eef(cx, fp.wrapping_add(51712), v9, v51, v187, v188.wrapping_sub(v189));
								v192 = (fp as u64).wrapping_add(51712);
								core::ptr::copy((v188 as u64) as *const u8, (v192 as u64) as *mut u8, 88);
								v194 = (fp as u64).wrapping_add(54528);
								i161d0c627018c62f(cx, fp.wrapping_add(66560), v9, v192, 4294967295u32, v194);
								v196 = (fp as u64).wrapping_add(62464);
								v197 = (fp as u64).wrapping_add(79360);
								i06d2b97f709fdc4a(cx, fp.wrapping_add(66560), v9, v194, v196.wrapping_sub(v197));
								v200 = (fp as u64).wrapping_add(64512);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (fp as u64).wrapping_add(44544);
								core::ptr::copy((v196 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = (fp as u64).wrapping_add(49664);
								core::ptr::copy((v196 as u64) as *const u8, (v204 as u64) as *mut u8, 64);
								v206 = (fp as u64).wrapping_add(13568);
								core::ptr::copy((v196 as u64) as *const u8, (v206 as u64) as *mut u8, 64);
								v208 = i256bb79fefdde228(cx, fp.wrapping_add(44032), v9, a1, v50, v175, v206, 0u32, v153, 0u32, v172, a2);
								if ((!v208)) {
									v217 = orr_r(v173, v9);
									v220 = v217;
									break 'b52;
								} else {
									v220 = v173;
									break 'b52;
								}
							}
							v221 = bic_r(v9, v220);
							v222 = any(&v221);
							if v222 {
								v224 = v172.wrapping_add(1u32);
								if v222 {
									if ((v224 < v61)) {
										(v172, v173) = (v224, v220);
										continue 'l32;
									} else {
										v211 = v220;
										break 'b33;
									}
								} else {
									v211 = v220;
									break 'b33;
								}
							} else {
								v211 = v220;
								break 'b33;
							}
						}
					} else {
						v211 = v154;
						break 'b33;
					}
				}
				v212 = bic_r(v9, v211);
				v213 = any(&v212);
				if v213 {
					v232 = v153.wrapping_add(1u32);
					if v213 {
						if ((v232 < v59)) {
							(v153, v154) = (v232, v211);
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
			v130 = v79.wrapping_add(32u32);
			v131 = (!7u32);
			v133 = (((v130 & v131)) as i64);
			v136 = (((a1.wrapping_add(((v130 as u64))) as u64)) as *const i32).read_unaligned();
			v140 = (v133.wrapping_add((((v136 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v141 = v79.wrapping_add(40u32);
			v143 = (((v141 & v131)) as i64);
			v146 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
			v150 = (v143.wrapping_add((((v146 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v240, v241, v242, v243, v244, v245) = (v9, 0u32, splat(v36 as u32), v18, splat64(v45 as u64), splat64(v45 as u64));
				'l18: loop {
					'b49: {
						v247 = v140.wrapping_add(v241.wrapping_mul(136u32));
						if ((v57 == 3u32)) {
							'b46: {
								v263 = v55.wrapping_add(v241);
								v264 = (fp as u64).wrapping_add(44032);
								if any(&v240) { core::ptr::copy((v50 as u64) as *const u8, (v264 as u64) as *mut u8, 104); }
								v266 = (fp as u64).wrapping_add(44072);
								v267 = (((base_on(&v240, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v268 = (fp as u64).wrapping_add(44128);
								v269 = (((base_on(&v240, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v275 = v267.wrapping_add(v241.wrapping_mul(v269).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v276 = (fp as u64).wrapping_add(17920);
								v277 = (fp as u64).wrapping_add(47616);
								ib87985ef3efc3eef(cx, fp.wrapping_add(44032), v240, v51, v275, v276.wrapping_sub(v277));
								v280 = v59.wrapping_add(v263);
								if any(&v240) { core::ptr::copy((v50 as u64) as *const u8, (v264 as u64) as *mut u8, 104); }
								v282 = (((base_on(&v240, (v266 as u64)) as u64)) as *const u32).read_unaligned();
								v283 = (((base_on(&v240, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v293 = (((base_on(&v240, (v51.wrapping_add(((v282.wrapping_add(v280.wrapping_mul(v283).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v294 = (fp as u64).wrapping_add(13824);
								v295 = (fp as u64).wrapping_add(59392);
								i99dfddc2e8f1cfc6(cx, fp.wrapping_add(44032), v240, v276, v293, v294.wrapping_sub(v295));
								v299 = (((base_on(&v240, (v294.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v300 = bsl_r(v240, splat(v299 as u32), v242);
								v301 = v247.wrapping_add(8u32);
								v302 = v299;
								v303 = (v302 == 5u32);
								if v303 {
									v309 = 2u32;
									break 'b46;
								} else {
									v309 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v303 {
									v313 = v263;
									break 'b67;
								} else {
									v313 = 0u32;
									break 'b67;
								}
							}
							v314 = i256bb79fefdde228(cx, fp.wrapping_add(44032), v240, a1, v50, v301, v294, v309, v241, v313, 0u32, a2);
							if ((!v314)) {
								v317 = orr_r(v243, v240);
								(v256, v257, v258, v259) = (v317, v300, v244, v245);
								break 'b49;
							} else {
								(v256, v257, v258, v259) = (v243, v300, v244, v245);
								break 'b49;
							}
						} else {
							v305 = any(&v240);
							if v305 {
								'b59: {
									v320 = (fp as u64).wrapping_add(44032);
									core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v322 = (fp as u64).wrapping_add(44072);
									v323 = (((v322 as u64)) as *const u32).read_unaligned();
									v324 = (fp as u64).wrapping_add(44128);
									v325 = (((v324 as u64)) as *const u32).read_unaligned();
									v331 = v323.wrapping_add(v241.wrapping_mul(v325).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v332 = (fp as u64).wrapping_add(46592);
									v333 = (fp as u64).wrapping_add(55296);
									v334 = v332.wrapping_sub(v333);
									ib87985ef3efc3eef(cx, fp.wrapping_add(51712), v240, v51, v331, v334);
									v336 = (fp as u64).wrapping_add(51712);
									core::ptr::copy((v332 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
									v338 = (fp as u64).wrapping_add(54528);
									i161d0c627018c62f(cx, fp.wrapping_add(66560), v240, v336, 4294967295u32, v338);
									v340 = (fp as u64).wrapping_add(62464);
									v341 = (fp as u64).wrapping_add(79360);
									v342 = v340.wrapping_sub(v341);
									i06d2b97f709fdc4a(cx, fp.wrapping_add(66560), v240, v338, v342);
									v344 = (fp as u64).wrapping_add(64512);
									core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
									v346 = (fp as u64).wrapping_add(44544);
									core::ptr::copy((v340 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
									v348 = (fp as u64).wrapping_add(13568);
									core::ptr::copy((v340 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
									v350 = (fp as u64).wrapping_add(17664);
									core::ptr::copy((v340 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
									v352 = (fp as u64).wrapping_add(19712);
									core::ptr::copy((v348 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
									core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
									v355 = (((v322 as u64)) as *const u32).read_unaligned();
									v356 = (((v324 as u64)) as *const u32).read_unaligned();
									v362 = v355.wrapping_add(v241.wrapping_mul(v356).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v363 = (fp as u64).wrapping_add(25600);
									v364 = (fp as u64).wrapping_add(47616);
									ib87985ef3efc3eef(cx, fp.wrapping_add(44032), v240, v51, v362, v363.wrapping_sub(v364));
									v368 = (((v363.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v370 = (((v363.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v371 = bsl_w(v240, splat64(v368 as u64), v244);
									v372 = bsl_w(v240, splat64(v370 as u64), v245);
									v373 = ifaedb28c53bb84c0(cx, fp.wrapping_add(44032), v240, v49, v59, v241);
									if ((v63 > 16u32)) {
										v378 = (words2(ge64s(v372, v371))[first(&v240) & 7] != 0);
										if v378 {
											v381 = v372;
											v385 = (words2(ge64(sub64(v381, v371), splat64(262144u64 as u64)))[first(&v240) & 7] != 0);
											if v385 {
												'b91: {
													core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v389 = (((v322 as u64)) as *const u32).read_unaligned();
													v390 = (((v324 as u64)) as *const u32).read_unaligned();
													v396 = v389.wrapping_add(v241.wrapping_mul(v390).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v397 = (fp as u64).wrapping_add(31488);
													v398 = (fp as u64).wrapping_add(67072);
													i86ec31fde4dd3789(cx, fp.wrapping_add(44032), v240, a0, v241, 0u32, v63, v396, v397.wrapping_sub(v398));
													v401 = (fp as u64).wrapping_add(44032);
													core::ptr::copy((v397 as u64) as *const u8, (v401 as u64) as *mut u8, 88);
													v403 = (fp as u64).wrapping_add(46848);
													i161d0c627018c62f(cx, fp.wrapping_add(58880), v240, v401, 4294967295u32, v403);
													v405 = (fp as u64).wrapping_add(54784);
													v406 = (fp as u64).wrapping_add(71680);
													v407 = v405.wrapping_sub(v406);
													i06d2b97f709fdc4a(cx, fp.wrapping_add(58880), v240, v403, v407);
													v409 = (fp as u64).wrapping_add(56832);
													core::ptr::copy((v405 as u64) as *const u8, (v409 as u64) as *mut u8, 64);
													v411 = (fp as u64).wrapping_add(29440);
													v413 = (fp as u64).wrapping_add(44032);
													core::ptr::copy((v405 as u64) as *const u8, (v413 as u64) as *mut u8, 64);
													v415 = (((v413 as u64)) as *const u32).read_unaligned();
													if ((v415 == 0u32)) {
														v434 = 0u64;
														break 'b91;
													} else {
														v427 = (fp as u64).wrapping_add(44080);
														v428 = (((v427 as u64)) as *const u64).read_unaligned();
														v429 = (fp as u64).wrapping_add(44088);
														v430 = (((v429 as u64)) as *const u64).read_unaligned();
														v432 = 8u64.wrapping_mul(v428.wrapping_add(v430));
														v434 = v432;
														break 'b91;
													}
												}
												'b105: {
													v435 = v434.wrapping_add(128u64);
													v436 = (v373 != 0u32);
													if v436 {
														v438 = ib5dc97a59a4cceb3(cx, fp.wrapping_add(44032), v240, a0, v241, v63);
														v439 = bsl_r(v240, splat(if v438 { u32::MAX } else { 0 }), splat(if v436 { u32::MAX } else { 0 }));
														v442 = v439;
														break 'b105;
													} else {
														v442 = splat(if v436 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v305 {
														(v444, v445, v446, v447) = (v240, 0u32, splat64(v435 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v448 = (v445 > 0u32);
																if v448 {
																	v457 = bsl_r(v444, splat(if ((v373 == 0u32)) { u32::MAX } else { 0 }), splat(if v448 { u32::MAX } else { 0 }));
																	v460 = v457;
																	break 'b118;
																} else {
																	v460 = splat(if v448 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v461 = v460;
																v462 = bic_r(v444, v461);
																v463 = (v445 == 1u32);
																if v463 {
																	v466 = bsl_r(v462, splat(if ((v373 != 2u32)) { u32::MAX } else { 0 }), splat(if v463 { u32::MAX } else { 0 }));
																	v469 = v466;
																	break 'b125;
																} else {
																	v469 = splat(if v463 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v472 = orr_r(v460, and_r(v469, v442));
																v473 = and_r(v444, v472);
																v474 = bic_r(v444, v473);
																v475 = bic_r(v474, v243);
																v476 = any(&v475);
																if v476 {
																	'b134: {
																		v478 = (v445 == 0u32);
																		if v478 {
																			v488 = 1u32;
																			break 'b134;
																		} else {
																			if v463 {
																				v488 = 3u32;
																				break 'b134;
																			} else {
																				v488 = 4u32;
																				break 'b134;
																			}
																		}
																	}
																	'b143: {
																		if v478 {
																			v494 = 3u32;
																			break 'b143;
																		} else {
																			if v463 {
																				v494 = 4u32;
																				break 'b143;
																			} else {
																				v494 = 6u32;
																				break 'b143;
																			}
																		}
																	}
																	'b152: {
																		if v476 {
																			if ((v488 < v494)) {
																				(v498, v499) = (v488, 0u64);
																				'l153: loop {
																					'b156: {
																						core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																						v501 = (((v322 as u64)) as *const u32).read_unaligned();
																						v502 = (((v324 as u64)) as *const u32).read_unaligned();
																						v508 = v501.wrapping_add(v241.wrapping_mul(v502).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v498).wrapping_mul(128u32));
																						v509 = (fp as u64).wrapping_add(37632);
																						i86ec31fde4dd3789(cx, fp.wrapping_add(44032), v475, a0, v241, v498, v63, v508, v509.wrapping_sub(v398));
																						core::ptr::copy((v509 as u64) as *const u8, (v401 as u64) as *mut u8, 88);
																						i161d0c627018c62f(cx, fp.wrapping_add(58880), v475, v401, 4294967295u32, v403);
																						i06d2b97f709fdc4a(cx, fp.wrapping_add(58880), v475, v403, v407);
																						core::ptr::copy((v405 as u64) as *const u8, (v409 as u64) as *mut u8, 64);
																						v516 = (fp as u64).wrapping_add(35584);
																						core::ptr::copy((v405 as u64) as *const u8, (v516 as u64) as *mut u8, 64);
																						core::ptr::copy((v405 as u64) as *const u8, (v413 as u64) as *mut u8, 64);
																						v519 = (((v413 as u64)) as *const u32).read_unaligned();
																						if ((v519 == 0u32)) {
																							v542 = 0u64;
																							break 'b156;
																						} else {
																							v535 = (fp as u64).wrapping_add(44080);
																							v536 = (((v535 as u64)) as *const u64).read_unaligned();
																							v537 = (fp as u64).wrapping_add(44088);
																							v538 = (((v537 as u64)) as *const u64).read_unaligned();
																							v540 = 8u64.wrapping_mul(v536.wrapping_add(v538));
																							v542 = v540;
																							break 'b156;
																						}
																					}
																					v544 = v499.wrapping_add(v542.wrapping_add(128u64));
																					if v476 {
																						v546 = v498.wrapping_add(1u32);
																						if v476 {
																							if ((v546 < v494)) {
																								(v498, v499) = (v546, v544);
																								continue 'l153;
																							} else {
																								v522 = v544;
																								break 'b152;
																							}
																						} else {
																							v522 = v544;
																							break 'b152;
																						}
																					} else {
																						v522 = v544;
																						break 'b152;
																					}
																				}
																			} else {
																				v522 = 0u64;
																				break 'b152;
																			}
																		} else {
																			v522 = 0u64;
																			break 'b152;
																		}
																	}
																	v524 = lt64(splat64(v522 as u64), v446);
																	v525 = and_r(v475, v524);
																	v526 = bsl_w(v525, splat64(v522 as u64), v446);
																	v527 = bsl_r(v525, splat(v445 as u32), v447);
																	(v481, v482) = (v526, v527);
																	break 'b133;
																} else {
																	(v481, v482) = (v446, v447);
																	break 'b133;
																}
															}
															v483 = bic_r(v444, v243);
															v484 = any(&v483);
															if v484 {
																v554 = v445.wrapping_add(1u32);
																if v484 {
																	if ((v554 < 3u32)) {
																		(v444, v445, v446, v447) = (v483, v554, v481, v482);
																		continue 'l112;
																	} else {
																		v450 = v482;
																		break 'b113;
																	}
																} else {
																	v450 = v482;
																	break 'b113;
																}
															} else {
																v450 = v482;
																break 'b113;
															}
														}
													} else {
														v450 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v451 = bic_r(v240, v243);
												v452 = any(&v451);
												if v452 {
													core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
													v563 = (((v322 as u64)) as *const u32).read_unaligned();
													v564 = (((v324 as u64)) as *const u32).read_unaligned();
													v574 = (((v51.wrapping_add(((v563.wrapping_add(v241.wrapping_mul(v564).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v575 = (v574 != 0u32);
													v576 = clt_r(v450, splat(3u32 as u32));
													v577 = ceq_r(v450, splat(1u32 as u32));
													v583 = and_r(v576, ceq_r(and_r(and_r(v577, splat(if ((v373 != 2u32)) { u32::MAX } else { 0 })), splat(if v575 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v584 = and_r(v451, v583);
													v585 = any(&v584);
													if v585 {
														'b126: {
															v589 = ceq_r(v450, splat(0u32 as u32));
															v590 = bic_r(v584, v589);
															v591 = v577;
															v592 = bic_r(v590, v591);
															v594 = (words2(bsl_r(v592, splat(4u32 as u32), splat(3u32 as u32)))[first(&v590) & 7] as u32);
															v596 = (words2(bsl_r(v590, splat(v594 as u32), splat(1u32 as u32)))[first(&v584) & 7] as u32);
															v597 = (fp as u64).wrapping_add(35072);
															core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
															v599 = (((v322 as u64)) as *const u32).read_unaligned();
															v600 = (((v324 as u64)) as *const u32).read_unaligned();
															ib87985ef3efc3eef(cx, fp.wrapping_add(51712), v584, v51, v599.wrapping_add(v241.wrapping_mul(v600).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v596).wrapping_mul(128u32)), v334);
															core::ptr::copy((v332 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
															i161d0c627018c62f(cx, fp.wrapping_add(66560), v584, v336, 4294967295u32, v338);
															i06d2b97f709fdc4a(cx, fp.wrapping_add(66560), v584, v338, v342);
															core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
															core::ptr::copy((v340 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
															v613 = (fp as u64).wrapping_add(49664);
															core::ptr::copy((v340 as u64) as *const u8, (v613 as u64) as *mut u8, 64);
															v615 = (fp as u64).wrapping_add(37120);
															core::ptr::copy((v340 as u64) as *const u8, (v615 as u64) as *mut u8, 64);
															core::ptr::copy((v340 as u64) as *const u8, (v597 as u64) as *mut u8, 64);
															v618 = (fp as u64).wrapping_add(39168);
															v619 = bic_r(v584, v591);
															v620 = any(&v619);
															if v620 {
																v623 = v596.wrapping_add(1u32);
																core::ptr::copy((v50 as u64) as *const u8, (v320 as u64) as *mut u8, 104);
																v625 = (((v322 as u64)) as *const u32).read_unaligned();
																v626 = (((v324 as u64)) as *const u32).read_unaligned();
																ib87985ef3efc3eef(cx, fp.wrapping_add(51712), v619, v51, v625.wrapping_add(v241.wrapping_mul(v626).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v623).wrapping_mul(128u32)), v334);
																core::ptr::copy((v332 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
																i161d0c627018c62f(cx, fp.wrapping_add(66560), v619, v336, 4294967295u32, v338);
																i06d2b97f709fdc4a(cx, fp.wrapping_add(66560), v619, v338, v342);
																core::ptr::copy((v340 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
																core::ptr::copy((v340 as u64) as *const u8, (v346 as u64) as *mut u8, 64);
																core::ptr::copy((v340 as u64) as *const u8, (v613 as u64) as *mut u8, 64);
																v640 = (fp as u64).wrapping_add(41216);
																core::ptr::copy((v340 as u64) as *const u8, (v640 as u64) as *mut u8, 64);
																v642 = bsl_w(v619, splat64(v640 as u64), splat64(v597 as u64));
																v645 = v642;
																break 'b126;
															} else {
																v645 = splat64(v597 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v645); core::ptr::copy(f[first(&v584) & 7] as *const u8, (v618 as u64) as *mut u8, 64); }
														v648 = (words2(cne_r(v450, splat(1u32 as u32)))[first(&v584) & 7] != 0);
														v649 = i64e7adf599bf1d7a(cx, fp.wrapping_add(44032), v584, v597, v618, v648);
														v650 = i64e7adf599bf1d7a(cx, fp.wrapping_add(44032), v584, v348, v348, false);
														if ((v649 < v650)) {
															core::ptr::copy((v597 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
															core::ptr::copy((v618 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
															v656 = (words2(bsl_r(v619, splat(18u32 as u32), splat(0u32 as u32)))[first(&v584) & 7] as u32);
															v657 = bsl_r(v584, splat(v656 as u32), splat(0u32 as u32));
															v659 = (words2(bsl_r(v590, splat(1u32 as u32), splat(0u32 as u32)))[first(&v584) & 7] as u32);
															v660 = bsl_r(v584, splat(v659 as u32), splat(0u32 as u32));
															v661 = bsl_r(v584, splat(v596 as u32), splat(0u32 as u32));
															v664 = (words2(bsl_r(v619, splat(v596.wrapping_add(1u32) as u32), splat(0u32 as u32)))[first(&v584) & 7] as u32);
															v665 = bsl_r(v584, splat(v664 as u32), splat(0u32 as u32));
															(v419, v420, v421, v422, v423) = (v451, v657, v660, v661, v665);
															break 'b59;
														} else {
															(v419, v420, v421, v422, v423) = (v451, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v419, v420, v421, v422, v423) = (v451, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v419, v420, v421, v422, v423) = (v451, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v419, v420, v421, v422, v423) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v419, v420, v421, v422, v423) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v419, v420, v421, v422, v423) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v424 = any(&v419);
								if v424 {
									(((a1.wrapping_add(((v247.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v419)] as u32));
									(((a1.wrapping_add(((v247.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v419)] as u32));
									v676 = v247.wrapping_add(8u32);
									v677 = (words2(v422)[first(&v419) & 7] as u32);
									v678 = iffcad13990e0dd43(cx, fp.wrapping_add(44032), v419, a1, v50, v676, v350, 0u32, v241, v677, 0u32, a2);
									v680 = ceq_r(v678, R([vdupq_n_u32(0); 2]));
									v681 = and_r(v419, v680);
									v682 = orr_r(v243, v681);
									v683 = bic_r(v419, v682);
									v684 = any(&v683);
									if v684 {
										'b100: {
											v687 = cne_r(v420, splat(0u32 as u32));
											v688 = v687;
											v689 = and_r(v683, v688);
											v690 = any(&v689);
											if v690 {
												v693 = v247.wrapping_add(72u32);
												v694 = (words2(v423)[first(&v689) & 7] as u32);
												v695 = iffcad13990e0dd43(cx, fp.wrapping_add(44032), v689, a1, v50, v693, v352, 0u32, v241, v694, 0u32, a2);
												v697 = bsl_r(v689, ceq_r(v695, R([vdupq_n_u32(0); 2])), v687);
												v700 = v697;
												break 'b100;
											} else {
												v700 = v687;
												break 'b100;
											}
										}
										v701 = v700;
										v702 = and_r(v683, v701);
										v703 = orr_r(v682, v702);
										(v256, v257, v258, v259) = (v703, v242, v371, v372);
										break 'b49;
									} else {
										(v256, v257, v258, v259) = (v682, v242, v371, v372);
										break 'b49;
									}
								} else {
									(v256, v257, v258, v259) = (v243, v242, v371, v372);
									break 'b49;
								}
							} else {
								(v256, v257, v258, v259) = (v243, v242, v244, v245);
								break 'b49;
							}
						}
					}
					v260 = bic_r(v240, v256);
					v261 = any(&v260);
					if v261 {
						v705 = v241.wrapping_add(1u32);
						if v261 {
							if ((v705 < v59)) {
								(v240, v241, v242, v243, v244, v245) = (v260, v705, v257, v256, v258, v259);
								continue 'l18;
							} else {
								v250 = v256;
								break 'b19;
							}
						} else {
							v250 = v256;
							break 'b19;
						}
					} else {
						v250 = v256;
						break 'b19;
					}
				}
			} else {
				v250 = v18;
				break 'b19;
			}
		}
		v251 = bic_r(v9, v250);
		v252 = any(&v251);
		if v252 {
			if v252 {
				if v73 {
					(v715, v716, v717) = (v251, 0u32, v250);
					'l62: loop {
						'b86: {
							v719 = v150.wrapping_add(v716.wrapping_mul(200u32));
							v720 = v719.wrapping_add(8u32);
							v721 = (fp as u64).wrapping_add(44032);
							if any(&v715) { core::ptr::copy((v50 as u64) as *const u8, (v721 as u64) as *mut u8, 104); }
							v723 = (fp as u64).wrapping_add(44080);
							v724 = (((base_on(&v715, (v723 as u64)) as u64)) as *const u32).read_unaligned();
							v725 = 2u32.wrapping_mul(v716);
							v728 = v724.wrapping_add(v725.wrapping_add(0u32).wrapping_mul(128u32));
							v729 = (fp as u64).wrapping_add(46592);
							v730 = (fp as u64).wrapping_add(55296);
							v731 = v729.wrapping_sub(v730);
							ib87985ef3efc3eef(cx, fp.wrapping_add(51712), v715, v51, v728, v731);
							v733 = (fp as u64).wrapping_add(51712);
							if any(&v715) { core::ptr::copy((v729 as u64) as *const u8, (v733 as u64) as *mut u8, 88); }
							v735 = (fp as u64).wrapping_add(54528);
							i161d0c627018c62f(cx, fp.wrapping_add(66560), v715, v733, 4294967295u32, v735);
							v737 = (fp as u64).wrapping_add(62464);
							v738 = (fp as u64).wrapping_add(79360);
							v739 = v737.wrapping_sub(v738);
							i06d2b97f709fdc4a(cx, fp.wrapping_add(66560), v715, v735, v739);
							v741 = (fp as u64).wrapping_add(64512);
							if any(&v715) { core::ptr::copy((v737 as u64) as *const u8, (v741 as u64) as *mut u8, 64); }
							v743 = (fp as u64).wrapping_add(44544);
							if any(&v715) { core::ptr::copy((v737 as u64) as *const u8, (v743 as u64) as *mut u8, 64); }
							v745 = (fp as u64).wrapping_add(49664);
							if any(&v715) { core::ptr::copy((v737 as u64) as *const u8, (v745 as u64) as *mut u8, 64); }
							v747 = (fp as u64).wrapping_add(13568);
							if any(&v715) { core::ptr::copy((v737 as u64) as *const u8, (v747 as u64) as *mut u8, 64); }
							v749 = i256bb79fefdde228(cx, fp.wrapping_add(44032), v715, a1, v50, v720, v747, 1u32, v716, 0u32, 0u32, a2);
							if ((!v749)) {
								v756 = orr_r(v717, v715);
								v760 = v756;
								break 'b86;
							} else {
								v758 = any(&v715);
								if v758 {
									v764 = v719.wrapping_add(72u32);
									core::ptr::copy((v50 as u64) as *const u8, (v721 as u64) as *mut u8, 104);
									v766 = (((v723 as u64)) as *const u32).read_unaligned();
									ib87985ef3efc3eef(cx, fp.wrapping_add(51712), v715, v51, v766.wrapping_add(v725.wrapping_add(1u32).wrapping_mul(128u32)), v731);
									core::ptr::copy((v729 as u64) as *const u8, (v733 as u64) as *mut u8, 88);
									i161d0c627018c62f(cx, fp.wrapping_add(66560), v715, v733, 4294967295u32, v735);
									i06d2b97f709fdc4a(cx, fp.wrapping_add(66560), v715, v735, v739);
									core::ptr::copy((v737 as u64) as *const u8, (v741 as u64) as *mut u8, 64);
									core::ptr::copy((v737 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
									core::ptr::copy((v737 as u64) as *const u8, (v745 as u64) as *mut u8, 64);
									v777 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v737 as u64) as *const u8, (v777 as u64) as *mut u8, 64);
									v779 = i256bb79fefdde228(cx, fp.wrapping_add(44032), v715, a1, v50, v764, v777, 1u32, v716, 1u32, 0u32, a2);
									if ((!v779)) {
										v783 = orr_r(v717, v715);
										v760 = v783;
										break 'b86;
									} else {
										if v758 {
											v786 = v719.wrapping_add(136u32);
											v788 = v59.wrapping_add(v65).wrapping_add(v716);
											core::ptr::copy((v50 as u64) as *const u8, (v721 as u64) as *mut u8, 104);
											v790 = (fp as u64).wrapping_add(44072);
											v791 = (((v790 as u64)) as *const u32).read_unaligned();
											v792 = (fp as u64).wrapping_add(44128);
											v793 = (((v792 as u64)) as *const u32).read_unaligned();
											ib87985ef3efc3eef(cx, fp.wrapping_add(51712), v715, v51, v791.wrapping_add(v788.wrapping_mul(v793).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)), v731);
											core::ptr::copy((v729 as u64) as *const u8, (v733 as u64) as *mut u8, 88);
											i161d0c627018c62f(cx, fp.wrapping_add(66560), v715, v733, 4294967295u32, v735);
											i06d2b97f709fdc4a(cx, fp.wrapping_add(66560), v715, v735, v739);
											core::ptr::copy((v737 as u64) as *const u8, (v741 as u64) as *mut u8, 64);
											core::ptr::copy((v737 as u64) as *const u8, (v743 as u64) as *mut u8, 64);
											core::ptr::copy((v737 as u64) as *const u8, (v745 as u64) as *mut u8, 64);
											v807 = (fp as u64).wrapping_add(17664);
											core::ptr::copy((v737 as u64) as *const u8, (v807 as u64) as *mut u8, 64);
											v809 = i256bb79fefdde228(cx, fp.wrapping_add(44032), v715, a1, v50, v786, v807, 0u32, v788, 0u32, 0u32, a2);
											if ((!v809)) {
												v813 = orr_r(v717, v715);
												v760 = v813;
												break 'b86;
											} else {
												v760 = v717;
												break 'b86;
											}
										} else {
											v760 = v717;
											break 'b86;
										}
									}
								} else {
									v760 = v717;
									break 'b86;
								}
							}
						}
						v761 = bic_r(v715, v760);
						v762 = any(&v761);
						if v762 {
							v816 = v716.wrapping_add(1u32);
							if v762 {
								if ((v816 < v55)) {
									(v715, v716, v717) = (v761, v816, v760);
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

/// `rr_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i57d914f930942efb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v21: bool;
	let mut v22: u32;
	let mut v39: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v43: u8;
	let mut v45: bool;
	let mut v48: bool;
	let mut v53: u64;
	let mut v54: u8;
	let mut v66: u32;
	let mut v60: u8;
	let mut v50: u32;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v87: R<2>;
	let mut v88: u64;
	let mut v89: bool;
	let mut v82: u8;
	let mut v84: u32;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v98: u64;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v109: bool;
	let mut v105: u64;
	let mut v125: i64;
	let mut v129: i64;
	let mut v127: i64;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v131: bool;
	let mut v114: u32;
	'b3: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v21 = false;
		v22 = i347e20f40c4fa1bb(cx, fp.wrapping_add(5120), v5, a0, a1);
		if ((((v22 & 65535u32)) != 44u32)) {
			v39 = false;
			break 'b3;
		} else {
			'b6: {
				v27 = (fp as u64).wrapping_add(1536);
				v28 = (fp as u64).wrapping_add(5632);
				ifb0eaab950c542db(cx, fp.wrapping_add(4096), v5, a0, a1, v27.wrapping_sub(v28));
				v32 = (((v27.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v34 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v36 = (((v27.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v37 = (v34 < v36);
				if v37 {
					v43 = (((v32.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
					v45 = (((v43 as i32)) == (45i64 as i32));
					v48 = v45;
					break 'b6;
				} else {
					v48 = v37;
					break 'b6;
				}
			}
			'b11: {
				if v37 {
					'b12: {
						v53 = v32.wrapping_add(((v34 as u64)));
						v54 = (((v53 as u64)) as *const u8).read_unaligned();
						if ((((v54 as i32)) == (45i64 as i32))) {
							break 'b12;
						} else {
							v60 = (((v53 as u64)) as *const u8).read_unaligned();
							if ((((v60 as i32)) == (43i64 as i32))) {
								break 'b12;
							} else {
								v66 = v34;
								break 'b11;
							}
						}
					}
					v50 = v34.wrapping_add(1u32);
					v66 = v50;
					break 'b11;
				} else {
					v66 = v34;
					break 'b11;
				}
			}
			if ((v66 == v36)) {
				v39 = false;
				break 'b3;
			} else {
				'b19: {
					if v48 {
						v73 = 9223372036854775808u64;
						break 'b19;
					} else {
						v73 = 9223372036854775807u64;
						break 'b19;
					}
				}
				'b23: {
					if ((v66 < v36)) {
						(v76, v77, v78, v79) = (v66, 0u64, v9, v21);
						'l22: loop {
							'b33: {
								'b28: {
									v82 = (((v32.wrapping_add(((v76 as u64))) as u64)) as *const u8).read_unaligned();
									v84 = ((v82 as u32)).wrapping_sub(48u32);
									if ((v84 > 9u32)) {
										break 'b28;
									} else {
										v98 = (v84 as u64);
										if ((v77 > v73.wrapping_sub(v98).checked_div(10u64).unwrap_or(0))) {
											break 'b28;
										} else {
											v105 = v77.wrapping_mul(10u64).wrapping_add(v98);
											(v107, v108, v109) = (v78, v105, v79);
											break 'b33;
										}
									}
								}
								v95 = orr_r(v78, v5);
								(v107, v108, v109) = (v95, v77, false);
								break 'b33;
							}
							v110 = bic_r(v5, v107);
							v111 = any(&v110);
							if v111 {
								v114 = if any(&v110) { v76.wrapping_add(1u32) } else { v76 };
								if v111 {
									if ((v114 < v36)) {
										(v76, v77, v78, v79) = (v114, v108, v107, v109);
										continue 'l22;
									} else {
										(v87, v88, v89) = (v107, v108, v109);
										break 'b23;
									}
								} else {
									(v87, v88, v89) = (v107, v108, v109);
									break 'b23;
								}
							} else {
								(v87, v88, v89) = (v107, v108, v109);
								break 'b23;
							}
						}
					} else {
						(v87, v88, v89) = (v9, 0u64, v21);
						break 'b23;
					}
				}
				v90 = bic_r(v5, v87);
				v91 = any(&v90);
				if v91 {
					'b34: {
						if v48 {
							v125 = (0u64.wrapping_sub(v88) as i64);
							v129 = v125;
							break 'b34;
						} else {
							v127 = (v88 as i64);
							v129 = v127;
							break 'b34;
						}
					}
					(((a2 as u64)) as *mut i64).write_unaligned(v129);
					v131 = if any(&v90) { true } else { v89 };
					v39 = v131;
					break 'b3;
				} else {
					v39 = v89;
					break 'b3;
				}
			}
		}
	}
	return v39;
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i580b9bd53f73b84b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let (_d, _v, _k) = ((a1) as u32, v4, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let (_d, _v, _k) = ((a1) as u32, v12, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `k0_index_for`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5812c411ed968f42(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `clif_f16_first_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i583a855c4ddd9baa(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v27: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v9 = cne_r(a3, splat(4294967295u32 as u32));
		v10 = v9;
		v11 = and_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v14 = iad5c03eaffce4737(cx, fp.wrapping_add(1536), v11, a0, a1, a2, a3);
			v16 = bsl_r(v11, cgt_r(v14, splat(1u32 as u32)), v9);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v9;
			break 'b3;
		}
	}
	v20 = v19;
	v21 = and_r(v0, v20);
	v22 = add_r(a3, splat(1u32 as u32));
	v27 = (((base_on(&v21, (a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
	v30 = and_r(v19, clt_r(v22, splat(v27 as u32)));
	v31 = bic_r(v0, v30);
	return bsl_r(v31, splat(4294967295u32 as u32), v22);
}

/// `runs_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5859f472ab8a3cb7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v19: u8;
	let mut v34: R<4>;
	v0 = k;
	v15 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v19 as u32)) != 0u32)) {
		sta_u64_o(add64(splat64(a0 as u64), add64(splat64(v15 as u64), mul64(splat64(8u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2]))))), v0, a3);
		return ;
	} else {
		v34 = add64(splat64(a0 as u64), add64(splat64(v15 as u64), mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])))));
		sta_u32_o(v34, v0, (lo::<2, 4>(a3)));
		return ;
	}
}

/// `merge_places_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5888993d44ad24cf(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: R<4>;
	let mut v110: u64;
	let mut v111: u64;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v127: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: u64;
	let mut v140: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v178: R<4>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(80896);
	ifda0216f638d56dc(cx, fp.wrapping_add(64000), v7, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v7) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = ic2c17aa8155b9af3(cx, fp.wrapping_add(64000), v7, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = ib9bd12cf59c960a7(cx, fp.wrapping_add(64000), v7, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v7, v104);
			v106 = bic_r(v7, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = fla((fp as u64).wrapping_add(19968), 216);
					v110 = (fp as u64).wrapping_add(19968);
					v111 = (fp as u64).wrapping_add(83968);
					i0e2e9fe770bd96dc(cx, fp.wrapping_add(64000), v106, v56, v71, v74, false, v110.wrapping_sub(v111));
					v115 = ld_u64(((fp as u64).wrapping_add(19968).wrapping_add(184u64)) as *const u8, iota(0), 216);
					v117 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v118 = v71.wrapping_add(4u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					v120 = if4efe24dd03617c6(cx, fp.wrapping_add(64000), v106, v56, v119);
					v121 = fla((fp as u64).wrapping_add(33792), 64);
					v122 = (fp as u64).wrapping_add(33792);
					v123 = (fp as u64).wrapping_add(67072);
					i7c01ab7a53887ba9(cx, fp.wrapping_add(64000), v106, v120, v117, v122.wrapping_sub(v123));
					v127 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v128 = (((v118 as u64)) as *const u32).read_unaligned();
					v129 = if4efe24dd03617c6(cx, fp.wrapping_add(64000), v106, v56, v128);
					v131 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v132 = if4efe24dd03617c6(cx, fp.wrapping_add(64000), v106, v56, v131);
					v133 = fla((fp as u64).wrapping_add(64000), 64);
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v106, 64);
					v135 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v137 = lda_u32_o(add64(v135, splat64(4u64 as u64)), v106);
					v138 = fla((fp as u64).wrapping_add(38144), 104);
					v139 = (fp as u64).wrapping_add(38144);
					v140 = (fp as u64).wrapping_add(77824);
					id078272466add6b3(cx, fp.wrapping_add(64000), v106, splat64(v132 as u64), v109, v137, v139.wrapping_sub(v140));
					v144 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v146 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v148 = lda_u32_o(add64(v127, splat64(36u64 as u64)), v106);
					v150 = cne_r(v148, splat(0u32 as u32));
					v151 = bic_r(v106, v150);
					v152 = bsl_r(v151, v144, v146);
					v153 = fla((fp as u64).wrapping_add(45056), 288);
					v154 = (fp as u64).wrapping_add(45056);
					v155 = (fp as u64).wrapping_add(89088);
					ie3a98a2bd22c32d0(cx, fp.wrapping_add(64000), v106, v109, splat64(v129 as u64), v154.wrapping_sub(v155));
					v159 = ld_u32(((fp as u64).wrapping_add(45056).wrapping_add(0u64)) as *const u8, iota(0), 288);
					v161 = ld_u32(((fp as u64).wrapping_add(45056).wrapping_add(32u64)) as *const u8, iota(0), 288);
					v162 = iab4a93066d678170(cx, fp.wrapping_add(64000), v106, v115);
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v106, 64);
					v164 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v166 = lda_u32_o(add64(v164, splat64(4u64 as u64)), v106);
					v169 = clt_r(v97, mul_r(v162, v166));
					v170 = and_r(v106, v169);
					v171 = any(&v170);
					if v171 {
						i378551b75fc089ec(cx, fp.wrapping_add(64000), v170, v109, splat64(v129 as u64), v153, v97);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(64000), (fp as u64).wrapping_add(33792), &v106, 64);
					v178 = ld_u64(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 64);
					v180 = lda_u32_o(add64(v178, splat64(0u64 as u64)), v106);
					v182 = clt_r(v97, v180);
					v183 = and_r(v106, v182);
					v184 = any(&v183);
					if v184 {
						ib32f76f77acadb5f(cx, fp.wrapping_add(64000), v183, v109, v121, splat64(v129 as u64), v97);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v192 = clt_r(v97, mul_r(v159, add_r(v161, splat(1u32 as u32))));
				v193 = and_r(v106, v192);
				v194 = any(&v193);
				if v194 {
					i433cee9084efd235(cx, fp.wrapping_add(64000), v193, splat64(v129 as u64), v138, v153, v152, v97);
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

