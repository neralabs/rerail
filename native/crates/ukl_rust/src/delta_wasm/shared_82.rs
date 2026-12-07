//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `merge_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie93930053fc35cd0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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

/// `k0_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie947267d333d23cc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v7 = (fp as u64).wrapping_add(2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (fp as u64).wrapping_add(2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (fp as u64).wrapping_add(2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (fp as u64).wrapping_add(2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = ibcc63d0d389195de(cx, fp.wrapping_add(3072), v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(9u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `clif_rows_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie9488f9f1f2d1f82(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v69: bool;
	let mut v88: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v95: bool;
	let mut v102: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v100: R<2>;
	let mut v123: bool;
	let mut v128: R<2>;
	'b5: {
		v6 = k;
		v24 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v28 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v6);
		v30 = and_r(clt_r(a2, v24), splat(1));
		v37 = cne_r(and_r(and_r(v30, and_r(clt_r(splat(a3 as u32), v28), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v38 = and_r(v6, v37);
		v39 = bic_r(v6, v37);
		v40 = any(&v38);
		if v40 {
			'b8: {
				v42 = i86a6a6838a769a74(cx, fp.wrapping_add(6144), v38, a0, a1, a2, a3);
				v43 = bsl_r(v38, v42, splat(0u32 as u32));
				v44 = add_r(a1, splat(24u32 as u32));
				v47 = lda_u32_o(add64(a0, cat_w(v44, R([vdupq_n_u32(0); 2]))), v38);
				v49 = v47;
				v51 = and_r(v44, splat(((18446744073709551608u64 as u32)) as u32));
				v53 = add_r(v51, mul_r(v49, splat(8u32 as u32)));
				v58 = lda_u32_o(add64(a0, cat_w(add_r(v53, splat(a3.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 2]))), v38);
				v62 = cne_r(and_r(ceq_r(v58, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v63 = and_r(v38, v62);
				v64 = bic_r(v38, v62);
				v65 = any(&v63);
				if v65 {
					'b11: {
						v71 = lo::<2, 4>(a4);
						v72 = cat_w(v43, R([vdupq_n_u32(0); 2]));
						v73 = cat_w(v71, R([vdupq_n_u32(0); 2]));
						v81 = bsl_r(v63, ceq_r(and_r((lo::<2, 4>(and_r(add64(a0, v72), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v82 = and_r(v63, v81);
						v83 = bic_r(v63, v81);
						v84 = any(&v82);
						if v84 {
							sta_u32_o(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 2]))), v82, v71);
							break 'b11;
						} else {
							break 'b11;
						}
					}
					'b20: {
						v95 = any(&v83);
						if v95 {
							i39d23a4e696ecf82(cx, fp.wrapping_add(7680), v83, a0, v72, v73, 32u32);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v100 = bsl_r(v63, splat(1u32 as u32), splat(0u32 as u32));
					v87 = v100;
					break 'b8;
				} else {
					v87 = splat(0u32 as u32);
					break 'b8;
				}
			}
			'b19: {
				v88 = any(&v64);
				if v88 {
					'b21: {
						v102 = cat_w(v43, R([vdupq_n_u32(0); 2]));
						v109 = bsl_r(v64, ceq_r((lo::<2, 4>(and_r(add64(a0, v102), splat64(7u64 as u64)))), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v110 = and_r(v64, v109);
						v111 = bic_r(v64, v109);
						v112 = any(&v110);
						if v112 {
							sta_u64_o(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 2]))), v110, a4);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b24: {
						v123 = any(&v111);
						if v123 {
							i39d23a4e696ecf82(cx, fp.wrapping_add(7680), v111, a0, v102, a4, 64u32);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v128 = bsl_r(v64, splat(1u32 as u32), v87);
					v115 = v128;
					break 'b19;
				} else {
					v115 = v87;
					break 'b19;
				}
			}
			v116 = bsl_r(v38, v115, splat(0u32 as u32));
			v68 = v116;
			break 'b5;
		} else {
			v68 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b14: {
		v69 = any(&v39);
		if v69 {
			{ let mut b = bits(&v39); if b != 0 { let a = l64(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			v134 = bsl_r(v39, splat(0u32 as u32), v68);
			v137 = v134;
			break 'b14;
		} else {
			v137 = v68;
			break 'b14;
		}
	}
	return v137;
}

/// `sk_label_remove`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie967876e09fee560(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v4: R<2>;
	let mut v15: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: u64;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v68: u64;
	v4 = k;
	v15 = ge64s(a1, splat64((0i64 as i64) as u64));
	v20 = ceq_r(and_r(v15, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 2]));
	v21 = and_r(v4, v20);
	v22 = bic_r(v4, v21);
	v23 = any(&v22);
	if v23 {
		v25 = i833d5a0fe0c18d62(cx, fp.wrapping_add(2048), v22, a0, a1);
		v26 = a0.wrapping_add(18768u64);
		v29 = add64(splat64(v26 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
		v30 = add64(v29, splat64(8u64 as u64));
		v31 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v22, v25), 16);
		v32 = v31;
		v34 = lt64(splat64(a2 as u64), v32);
		v35 = bic_r(v22, v34);
		v36 = bsl_w(v35, v32, splat64(a2 as u64));
		v38 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v22, v25), 16);
		v39 = ne64(v38, a1);
		v42 = orr_r(v39, eq64(v36, splat64(0u64 as u64)));
		v43 = and_r(v22, v42);
		v44 = orr_r(v21, v43);
		v45 = bic_r(v22, v44);
		v46 = any(&v45);
		if v46 {
			v49 = a0.wrapping_add(64u64);
			v51 = mul64(mul64(splat64(2u64 as u64), v32), v36);
			v53 = sub64(v51, mul64(v36, v36));
			v54 = (((v49 as u64)) as *const u64).read_unaligned();
			(((v49 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v54 as u64), v53))[last(&v45)] as u64));
			v57 = v36;
			v58 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v45, v25), 16);
			{ let i = words2(v25); stj_u64(v45, sub64(v58, v57), |j| ((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v62 = eq64(v32, v36);
			v63 = and_r(v45, v62);
			v64 = any(&v63);
			if v64 {
				v67 = a0.wrapping_add(72u64);
				v68 = (((v67 as u64)) as *const u64).read_unaligned();
				(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(1u64));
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
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie980329c93f3858c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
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
	let mut v104: R<4>;
	let mut v122: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = ibb9ec9bac089ce05(cx, fp.wrapping_add(9216), v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(9216), v24, a0, a1, a2, a5);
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
								v58 = i8329aa5c57e8e540(cx, fp.wrapping_add(9216), v52, a3, v57, splat(0u32 as u32));
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v72 = lda_u32(add64(splat64(a3 as u64), add64(splat64(v66 as u64), mul64(splat64(4u64 as u64), cat_w(v57, R([vdupq_n_u32(0); 2]))))), v61);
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
											v104 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(9216), v47, a0, a1, a2, v103);
											i5859f472ab8a3cb7(cx, fp.wrapping_add(9216), v47, a6, a7, v103, v104);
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
							sta_u32_o(add64(splat64(a6 as u64), add64(splat64(v108 as u64), mul64(splat64(4u64 as u64), cat_w(a7, R([vdupq_n_u32(0); 2]))))), v47, splat((-1i64 as i32) as u32));
							i0fe4ab63c772aa96(cx, fp.wrapping_add(10752), v47, a6, a7, (-1i64 as i32));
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

/// `ch_kderived`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ie9b986ec92bebffb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = cne_r(a2, splat(4294967295u32 as u32));
				v24 = and_r(v21, clt_r(a3, splat(64u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = bic_r(v0, v24);
				v31 = lda_u8_o(add64(a1, cat_w(add_r(add_r(a2, splat(2712u32 as u32)), a3), R([vdupq_n_u32(0); 2]))), v25);
				v34 = and_r(cne_r(v31, splat(0u32 as u32)), splat(1));
				v35 = any(&v26);
				if v35 {
					v41 = ia0da494f2a6f75be(cx, fp.wrapping_add(8704), v26, a0, a4);
					v43 = bsl_r(v26, and_r(v41, splat(1)), v34);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v34;
					break 'b6;
				}
			}
			v47 = cne_r(v46, R([vdupq_n_u32(0); 2]));
			v39 = v47;
			break 'b5;
		} else {
			v37 = i51eddfad691ec121(cx, fp.wrapping_add(0), v0, v10, v14, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `runs_index`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iea9f2c44c78d4f98(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v59: u64;
	let mut v61: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v146: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v149: bool;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v151: u32;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v125: R<2>;
	let mut v156: u64;
	let mut v206: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v210: u64;
	let mut v212: u64;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v168: u64;
	let mut v169: R<4>;
	let mut v174: R<2>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v242: u32;
	let mut v325: u64;
	let mut v327: R<2>;
	let mut v191: u32;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v248: u8;
	let mut v250: bool;
	let mut v251: R<4>;
	let mut v253: R<4>;
	let mut v331: R<4>;
	let mut v332: u64;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: u64;
	let mut v344: R<2>;
	let mut v261: R<2>;
	let mut v267: R<2>;
	let mut v265: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v274: u64;
	let mut v277: u64;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v284: R<2>;
	let mut v287: u64;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v294: R<2>;
	let mut v297: u64;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v304: R<2>;
	let mut v307: u64;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v314: R<2>;
	let mut v317: u32;
	v16 = k;
	v20 = R([vdupq_n_u32(0); 2]);
	v38 = i65ae569f7f58787c(cx, fp.wrapping_add(5120), v16, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<2, 4>(v38)), splat(v44 as u32));
	v48 = ((v44 as u64)).wrapping_add(1u64);
	(v50, v51, v52, v53, v54, v55) = (v16, splat64(0u64 as u64), v46, splat(if false { u32::MAX } else { 0 }), v20, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v56 = any(&v50);
			if v56 {
				v71 = lt64(v51, splat64(v48 as u64));
				v72 = and_r(v50, v71);
				v73 = any(&v72);
				if v73 {
					'b11: {
						v78 = add64(splat64(v42 as u64), mul64(cat_w(v52, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v79 = { let mut b = bits(&v72); let mut o = [0; 8]; if b != 0 { let _ix = words2(v52); let _ab: u64 = 0u64.wrapping_add((v42 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
						v81 = ceq_r(v79, splat(0u32 as u32));
						v82 = and_r(v72, v81);
						v83 = any(&v82);
						if v83 {
							v87 = { let mut b = bits(&v82); let mut o = [0; 8]; if b != 0 { let _ix = words2(v52); let _ab: u64 = 0u64.wrapping_add((v42 as u64)); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
							v88 = bsl_r(v82, v87, v79);
							v90 = ceq_r(v88, splat(0u32 as u32));
							v91 = and_r(v82, v90);
							v92 = bsl_r(v91, splat(if true { u32::MAX } else { 0 }), v53);
							v93 = orr_r(v54, v91);
							v94 = bic_r(v82, v93);
							v95 = ceq_r(v88, splat(4294967295u32 as u32));
							v98 = and_r(v95, clt_r(v55, splat(64u32 as u32)));
							v99 = and_r(v94, v98);
							v101 = bsl_r(v99, add_r(v55, splat(1u32 as u32)), v55);
							(v104, v105, v106, v107, v108) = (v93, v99, v88, v101, v92);
							break 'b11;
						} else {
							(v104, v105, v106, v107, v108) = (v54, v20, v79, v55, v53);
							break 'b11;
						}
					}
					'b23: {
						v109 = bic_r(v72, v104);
						v110 = bic_r(v109, v105);
						v111 = any(&v110);
						if v111 {
							'b27: {
								v113 = cne_r(v106, splat(0u32 as u32));
								v115 = and_r(v113, cne_r(v106, splat(4294967295u32 as u32)));
								v116 = v115;
								v117 = and_r(v110, v116);
								v118 = any(&v117);
								if v118 {
									v128 = i4bfec5aaf7d88035(cx, fp.wrapping_add(5120), v117, a0, sub_r(v106, splat(1u32 as u32)), a1);
									v129 = bsl_r(v117, v128, v115);
									v132 = v129;
									break 'b27;
								} else {
									v132 = v115;
									break 'b27;
								}
							}
							v133 = v132;
							v134 = and_r(v110, v133);
							v135 = orr_r(v104, v134);
							v136 = bic_r(v110, v135);
							v137 = bic_r(v136, v105);
							v140 = bsl_r(v137, and_r(add_r(v52, splat(1u32 as u32)), splat(v44 as u32)), v52);
							v142 = bsl_w(v137, add64(v51, splat64(1u64 as u64)), v51);
							v143 = bsl_r(v137, splat(0u32 as u32), v107);
							(v121, v122, v123, v124) = (v135, v142, v140, v143);
							break 'b23;
						} else {
							(v121, v122, v123, v124) = (v104, v51, v52, v107);
							break 'b23;
						}
					}
					v125 = bic_r(v72, v121);
					(v50, v51, v52, v53, v54, v55) = (v125, v122, v123, v108, v121, v124);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b14: {
			v59 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
			v61 = mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
			sta_u32_o(add64(splat64(a0 as u64), add64(splat64(v59 as u64), v61)), v16, v52);
			v66 = v53;
			v67 = and_r(v16, v66);
			v68 = any(&v67);
			if v68 {
				v146 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
				if v68 {
					if ((0u32 < v146)) {
						v151 = 0u32;
						'l24: loop {
							'b33: {
								v156 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v151)) as u64))) as u64)) as *const u64).read_unaligned();
								if ((v156 == 0u64)) {
									break 'b33;
								} else {
									if v68 {
										v168 = a0.wrapping_add(((v156 as u64)));
										v169 = i1b6830a70e336d8d(cx, fp.wrapping_add(5120), v67, a0, a1, v151);
										v174 = and_r((lo::<2, 4>(shr64(mul64(v169, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
										v177 = add64(splat64(v168 as u64), mul64(cat_w(v174, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v179 = { let mut b = bits(&v67); let mut o = [0; 8]; if b != 0 { let _ix = words2(v174); let _ab: u64 = 0u64.wrapping_add((v168 as u64)); let xs = words2(add_r(a1, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										sta_u32(add64(splat64(a0 as u64), add64(splat64(v156.wrapping_add(4u64.wrapping_mul(v48)).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64) as u64), v61)), v67, v179);
										break 'b33;
									} else {
										break 'b33;
									}
								}
							}
							if v68 {
								v191 = v151.wrapping_add(1u32);
								if v68 {
									if ((v191 < v146)) {
										v151 = v191;
										continue 'l24;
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
			} else {
				break 'b14;
			}
		}
		v149 = any(&v16);
		if v149 {
			'b32: {
				v200 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
				v201 = and_r(v16, v200);
				v202 = any(&v201);
				if v202 {
					v206 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v202 {
						if ((0u32 < v206)) {
							v242 = 0u32;
							'l42: loop {
								'b50: {
									v243 = ia84b22cd7130f0bc(cx, fp.wrapping_add(5120), v201, splat64(a0 as u64), a1, splat(v242 as u32));
									v244 = v243;
									v248 = (((a0.wrapping_add(((376u32.wrapping_add(v242) as u64))) as u64)) as *const u8).read_unaligned();
									v250 = (((v248 as u32)) == 1u32);
									v251 = v244;
									v253 = eor_r(v251, splat64(9223372036854775808u64 as u64));
									if v250 {
										v261 = lo::<2, 4>(v253);
										v267 = v261;
										break 'b50;
									} else {
										v265 = eor_r(((lo::<2, 4>(v251))), splat(2147483648u32 as u32));
										v267 = v265;
										break 'b50;
									}
								}
								'b53: {
									if v250 {
										v270 = lo::<2, 4>(shr64(v253, (32u64 as u32) % 64));
										v273 = v270;
										break 'b53;
									} else {
										v273 = splat(0u32 as u32);
										break 'b53;
									}
								}
								'b56: {
									v274 = a0.wrapping_add(776u64);
									v277 = v274.wrapping_add(((16u32.wrapping_mul(v242) as u64)));
									v278 = { let mut b = bits(&v201); let mut o = [0; 8]; if b != 0 { let a = [(v277 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v280 = clt_r(v267, v278);
									v281 = and_r(v201, v280);
									v282 = any(&v281);
									if v282 {
										{ let b = bits(&v281); let xs = words2(v267); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
										break 'b56;
									} else {
										break 'b56;
									}
								}
								'b59: {
									v287 = v277.wrapping_add(4u64);
									v288 = { let mut b = bits(&v201); let mut o = [0; 8]; if b != 0 { let a = [(v287 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v290 = cgt_r(v267, v288);
									v291 = and_r(v201, v290);
									v292 = any(&v291);
									if v292 {
										{ let b = bits(&v291); let xs = words2(v267); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v287 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b62: {
									v297 = v277.wrapping_add(8u64);
									v298 = { let mut b = bits(&v201); let mut o = [0; 8]; if b != 0 { let a = [(v297 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v300 = clt_r(v273, v298);
									v301 = and_r(v201, v300);
									v302 = any(&v301);
									if v302 {
										{ let b = bits(&v301); let xs = words2(v273); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v297 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
										break 'b62;
									} else {
										break 'b62;
									}
								}
								'b65: {
									v307 = v277.wrapping_add(12u64);
									v308 = { let mut b = bits(&v201); let mut o = [0; 8]; if b != 0 { let a = [(v307 as u64); 8];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v310 = cgt_r(v273, v308);
									v311 = and_r(v201, v310);
									v312 = any(&v311);
									if v312 {
										{ let b = bits(&v311); let xs = words2(v273); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v307 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								if v202 {
									v317 = v242.wrapping_add(1u32);
									if v202 {
										if ((v317 < v206)) {
											v242 = v317;
											continue 'l42;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
						} else {
							break 'b32;
						}
					} else {
						break 'b32;
					}
				} else {
					break 'b32;
				}
			}
			'b43: {
				v210 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v212 = a0.wrapping_add(((v210 as u64)));
				v215 = add64(splat64(v212 as u64), mul64(cat_w(v52, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v217 = { let mut b = bits(&v16); let mut o = [0; 8]; if b != 0 { let _ix = words2(v52); let _ab: u64 = 0u64.wrapping_add((v212 as u64)); let xs = words2(a2);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v220 = v217;
				v221 = ceq_r(v220, splat((0i64 as i32) as u32));
				v224 = and_r(v221, cne_r(a2, splat((0i64 as i32) as u32)));
				v225 = bic_r(v16, v224);
				v226 = bsl_r(v225, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v227 = cne_r(v220, splat((0i64 as i32) as u32));
				v231 = and_r(v227, ceq_r(add_r(v220, a2), splat((0i64 as i32) as u32)));
				v232 = bic_r(v16, v231);
				v236 = sub_r(v226, bsl_r(v232, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v238 = cne_r(v236, splat((0i64 as i32) as u32));
				v239 = and_r(v16, v238);
				v240 = any(&v239);
				if v240 {
					v325 = a0.wrapping_add(644u64);
					{ let mut b = bits(&v239); if b != 0 { let a = [(v325 as u64); 8]; let xs = words2(v236);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b43;
				} else {
					break 'b43;
				}
			}
			v331 = mul64(v38, sx64(a2));
			v332 = a0.wrapping_add(636u64);
			v333 = lo::<2, 4>(v331);
			v334 = { let mut b = bits(&v16); let mut o = [0; 8]; if b != 0 { let a = [(v332 as u64); 8]; let xs = words2(v333);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v337 = clt_r(add_r(v334, v333), v334);
			v338 = bic_r(v16, v337);
			v339 = bsl_r(v338, splat(0u32 as u32), splat(1u32 as u32));
			v340 = a0.wrapping_add(640u64);
			{ let mut b = bits(&v16); if b != 0 { let a = [(v340 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v331, (32u64 as u32) % 64))), v339));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			return ;
		} else {
			return ;
		}
	}
}

/// `wn_vremove`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieab0d5d3a3501865(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	v2 = k;
	{ let mut b = bits(&v2); if b != 0 { let a = l64(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2])))); let xs = words2(splat(2u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
	{ let mut b = bits(&v2); if b != 0 { let a = l64(add64(add64(a0, splat64(384u64 as u64)), splat64(24u64 as u64))); let xs = words2(splat(4294967295u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
	return ;
}

/// `wv_tval`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieabbeb3f2802e1d7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>, a4: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v12: i64;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v41: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v12 = 0i64;
		v18 = add64(a0, splat64(176u64 as u64));
		v19 = lda_u64(v18, v1);
		v22 = lda_u32_o(add64(v19, cat_w(a4, R([vdupq_n_u32(0); 2]))), v1);
		v24 = cne_r(v22, splat(2u32 as u32));
		v25 = and_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			v28 = lda_u64(v18, v25);
			v32 = lda_u32_o(add64(v28, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v25);
			v33 = cat_w(v32, R([vdupq_n_u32(0); 2]));
			v37 = lda_u32_o(add64(v28, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v25);
			v41 = orr_r(v33, shl64(cat_w(v37, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64));
			(v44, v45) = (v25, v41);
			break 'b3;
		} else {
			(v44, v45) = (v9, splat64(v12 as u64));
			break 'b3;
		}
	}
	'b8: {
		v46 = bic_r(v1, v44);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = lda_u64(v18, v46);
				v53 = lda_u32_o(add64(v49, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
				v57 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v53.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(254u32 as u32));
				v58 = and_r(v46, v57);
				v59 = any(&v58);
				if v59 {
					v64 = lda_u64(v18, v58);
					v66 = lda_u64(add64(a0, splat64(184u64 as u64)), v58);
					v68 = lda_u64(add64(a0, splat64(192u64 as u64)), v58);
					v69 = idb055691a8dc827a(cx, fp.wrapping_add(11264), v58, a0, v64, v66, v68, a1, v53);
					v70 = bsl_w(v58, v69, v45);
					v71 = orr_r(v44, v58);
					(v74, v75) = (v71, v70);
					break 'b9;
				} else {
					(v74, v75) = (v44, v45);
					break 'b9;
				}
			}
			v76 = bic_r(v46, v74);
			v77 = any(&v76);
			if v77 {
				v79 = lda_u64(v18, v76);
				v81 = lda_u64(add64(a0, splat64(192u64 as u64)), v76);
				v82 = ibfaedb8ba4d85e73(cx, fp.wrapping_add(11264), v76, v79, a2, a3, v81, a1, v53);
				v83 = bsl_w(v76, v82, v75);
				v62 = v83;
				break 'b8;
			} else {
				v62 = v75;
				break 'b8;
			}
		} else {
			v62 = v45;
			break 'b8;
		}
	}
	return v62;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieadaf0bdd642b405(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = ic704d57d1793fb00(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = ice07057a28c3e1de(cx, fp.wrapping_add(4608), v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = i5aebdf8c7c79025a(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `k0_shape`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieaeac9eb04441264(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v16: u32;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v44: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v151: R<4>;
	let mut v371: u64;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v178: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v201: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v267: R<2>;
	let mut v315: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v253: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v317: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v332: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v263: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v265: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v353: R<2>;
	let mut v358: R<4>;
	let mut v359: R<4>;
	let mut v360: R<4>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v366: R<2>;
	let mut v368: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v36 = lda_u32(add64(a0, splat64(284u64 as u64)), v3);
	(v38, v39, v40, v41) = (v3, v36, v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v42 = any(&v38);
			if v42 {
				v51 = cgt_r(v39, splat(0u32 as u32));
				v52 = and_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					'b13: {
						v56 = add64(a0, splat64(272u64 as u64));
						v57 = lda_u64(v56, v52);
						v58 = add64(a0, splat64(280u64 as u64));
						v59 = lda_u32(v58, v52);
						v62 = add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32))));
						v63 = lda_u64(v56, v52);
						v64 = lda_u32(v58, v52);
						v69 = lda_u32(add64(v63, cat_w(add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), v64)), R([vdupq_n_u32(0); 2]))), v52);
						v71 = add_r(v62, mul_r(splat(36u32 as u32), v69));
						v72 = sub_r(v39, splat(1u32 as u32));
						v73 = mul_r(splat(2u32 as u32), v72);
						v79 = lda_u32(add64(v57, cat_w(add_r(v71, mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
						v81 = lda_u32(add64(a0, splat64(288u64 as u64)), v52);
						v83 = cne_r(v79, v81);
						v84 = and_r(v52, v83);
						v85 = orr_r(v40, v84);
						v86 = bic_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v90 = lda_u64(v56, v86);
							v91 = lda_u32(v58, v86);
							v94 = add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), add_r(v91, splat(1u32 as u32))));
							v95 = lda_u64(v56, v86);
							v96 = lda_u32(v58, v86);
							v101 = lda_u32(add64(v95, cat_w(add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 2]))), v86);
							v103 = add_r(v94, mul_r(splat(36u32 as u32), v101));
							v109 = lda_u32(add64(v90, cat_w(add_r(v103, mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v86);
							v110 = i3ea5aae18e44186e(cx, fp.wrapping_add(4096), v86, a0, v109);
							v111 = v110;
							v112 = and_r(v86, v111);
							v113 = bic_r(v86, v112);
							v114 = any(&v113);
							if v114 {
								v122 = i9f07df18b1ab11c1(cx, fp.wrapping_add(5120), v113, a0, v109);
								v125 = ceq_r(and_r(v122, splat(65535u32 as u32)), splat(21u32 as u32));
								v126 = and_r(v113, v125);
								v127 = bsl_r(v126, v109, v41);
								v128 = orr_r(v85, v113);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v85, v41);
								break 'b13;
							}
						} else {
							(v117, v118) = (v85, v41);
							break 'b13;
						}
					}
					v119 = bic_r(v52, v117);
					v120 = any(&v119);
					if v120 {
						(v38, v39, v40, v41) = (v119, v72, v117, v118);
						continue 'l1;
					} else {
						v44 = v118;
						break 'b6;
					}
				} else {
					v44 = v41;
					break 'b6;
				}
			} else {
				v44 = v41;
				break 'b6;
			}
		}
		'b14: {
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = bic_r(v3, v46);
			v48 = any(&v47);
			if v48 {
				v133 = i5034576dc019e01e(cx, fp.wrapping_add(4096), v47, a0, v44, 26u32);
				v134 = bsl_r(v47, v133, splat(4294967295u32 as u32));
				v137 = v134;
				break 'b14;
			} else {
				v137 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v139 = ceq_r(v137, splat(4294967295u32 as u32));
			v140 = and_r(v3, v139);
			v141 = any(&v140);
			if v141 {
				sta_u32(a3, v140, a2);
				(v146, v147) = (v140, 14u32);
				break 'b19;
			} else {
				(v146, v147) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v148 = bic_r(v3, v146);
			v149 = any(&v148);
			if v149 {
				v151 = fla((fp as u64).wrapping_add(1536), 4);
				v371 = (fp as u64).wrapping_add(1536);
				v152 = i2f197fc3bcf59c34(cx, fp.wrapping_add(4096), v148, a0, v137, v371, a3);
				v154 = cne_r(v152, splat(4294967295u32 as u32));
				v155 = and_r(v148, v154);
				v156 = bsl_r(v155, v152, splat(v147 as u32));
				v157 = orr_r(v146, v155);
				v158 = bic_r(v148, v157);
				v159 = any(&v158);
				if v159 {
					v164 = add64(a0, splat64(8u64 as u64));
					v165 = lda_u64(v164, v158);
					v166 = add64(a0, splat64(40u64 as u64));
					v167 = lda_u64(v164, v158);
					v168 = ie1e0575341a8d21c(cx, fp.wrapping_add(5120), v158, v165, v166, v167, a2);
					(v171, v172, v173, v174, v175, v176, v177) = (v158, v168, v157, v156, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v178 = any(&v171);
							if v178 {
								v189 = cne_r(v172, splat(4294967295u32 as u32));
								v190 = and_r(v171, v189);
								v191 = any(&v190);
								if v191 {
									'b35: {
										v194 = ide203106f9db5198(cx, fp.wrapping_add(4096), v190, a0, v172);
										v195 = ceq_r(v194, R([vdupq_n_u32(0); 2]));
										v196 = v195;
										v197 = bic_r(v190, v196);
										v198 = any(&v197);
										if v198 {
											v201 = i9f07df18b1ab11c1(cx, fp.wrapping_add(5120), v197, a0, v172);
											v206 = bsl_r(v197, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v201, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(12u32 as u32)), v195);
											v209 = v206;
											break 'b35;
										} else {
											v209 = v195;
											break 'b35;
										}
									}
									'b43: {
										v210 = v209;
										v211 = and_r(v190, v210);
										v212 = bic_r(v190, v211);
										v213 = bic_r(v212, v173);
										v214 = any(&v213);
										if v214 {
											'b46: {
												v216 = i9f07df18b1ab11c1(cx, fp.wrapping_add(5120), v213, a0, v172);
												v219 = cne_r(and_r(v216, splat(65535u32 as u32)), splat(41u32 as u32));
												v220 = and_r(v213, v219);
												v221 = any(&v220);
												if v221 {
													sta_u32(a3, v220, a2);
													v233 = bsl_r(v220, splat(15u32 as u32), v174);
													v234 = orr_r(v173, v220);
													(v237, v238) = (v234, v233);
													break 'b46;
												} else {
													(v237, v238) = (v173, v174);
													break 'b46;
												}
											}
											v239 = bic_r(v213, v211);
											v240 = bic_r(v239, v237);
											v241 = any(&v240);
											if v241 {
												'b59: {
													v244 = ceq_r(v175, splat(0u32 as u32));
													v245 = and_r(v240, v244);
													v246 = any(&v245);
													if v246 {
														v249 = if01de79757b1be61(cx, fp.wrapping_add(4096), v245, a0, v172);
														v250 = bsl_w(v245, v249, v176);
														v253 = v250;
														break 'b59;
													} else {
														v253 = v176;
														break 'b59;
													}
												}
												'b65: {
													v255 = ceq_r(v175, splat(1u32 as u32));
													v256 = and_r(v240, v255);
													v257 = any(&v256);
													if v257 {
														v259 = if01de79757b1be61(cx, fp.wrapping_add(4096), v256, a0, v172);
														v260 = bsl_w(v256, v259, v177);
														v263 = v260;
														break 'b65;
													} else {
														v263 = v177;
														break 'b65;
													}
												}
												v265 = bsl_r(v240, add_r(v175, splat(1u32 as u32)), v175);
												(v224, v225, v226, v227, v228) = (v237, v238, v265, v253, v263);
												break 'b43;
											} else {
												(v224, v225, v226, v227, v228) = (v237, v238, v175, v176, v177);
												break 'b43;
											}
										} else {
											(v224, v225, v226, v227, v228) = (v173, v174, v175, v176, v177);
											break 'b43;
										}
									}
									v229 = bic_r(v190, v224);
									v230 = any(&v229);
									if v230 {
										v267 = ic2e5e6f008fb052b(cx, fp.wrapping_add(4096), v229, a0, a2, v172);
										(v171, v172, v173, v174, v175, v176, v177) = (v229, v267, v224, v225, v226, v227, v228);
										continue 'l25;
									} else {
										(v180, v181, v182, v183, v184) = (v224, v228, v226, v225, v227);
										break 'b30;
									}
								} else {
									(v180, v181, v182, v183, v184) = (v173, v177, v175, v174, v176);
									break 'b30;
								}
							} else {
								(v180, v181, v182, v183, v184) = (v173, v177, v175, v174, v176);
								break 'b30;
							}
						}
						v185 = bic_r(v158, v180);
						v186 = any(&v185);
						if v186 {
							'b40: {
								v270 = add64(a0, splat64(240u64 as u64));
								v271 = lda_u64(v270, v185);
								v272 = eq64(v181, v271);
								v273 = v272;
								v274 = and_r(v185, v273);
								v275 = lda_u64(v270, v274);
								v277 = and_r(v272, ne64(v275, splat64((0i64 as i64) as u64)));
								v279 = and_r(v277, ceq_r(v182, splat(3u32 as u32)));
								v280 = add64(a0, splat64(248u64 as u64));
								v281 = lda_u64(v280, v185);
								v282 = eq64(v181, v281);
								v283 = v282;
								v284 = and_r(v185, v283);
								v285 = lda_u64(v280, v284);
								v287 = and_r(v282, ne64(v285, splat64((0i64 as i64) as u64)));
								v288 = clt_r(v182, splat(3u32 as u32));
								v292 = orr_r(v288, ceq_r(orr_r(v279, v287), R([vdupq_n_u32(0); 2])));
								v293 = and_r(v185, v292);
								v294 = any(&v293);
								if v294 {
									sta_u32(a3, v293, a2);
									v298 = bsl_r(v293, splat(15u32 as u32), v183);
									v299 = orr_r(v180, v293);
									(v302, v303) = (v299, v298);
									break 'b40;
								} else {
									(v302, v303) = (v180, v183);
									break 'b40;
								}
							}
							v304 = bic_r(v185, v302);
							v305 = any(&v304);
							if v305 {
								v307 = lda_u64(v164, v304);
								v308 = lda_u64(v164, v304);
								v309 = ie1e0575341a8d21c(cx, fp.wrapping_add(5120), v304, v307, v166, v308, a2);
								(v312, v313, v314) = (v304, v309, splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v315 = any(&v312);
										if v315 {
											v320 = cne_r(v313, splat(4294967295u32 as u32));
											v321 = and_r(v312, v320);
											v322 = any(&v321);
											if v322 {
												'b64: {
													v325 = ide203106f9db5198(cx, fp.wrapping_add(4096), v321, a0, v313);
													v326 = ceq_r(v325, R([vdupq_n_u32(0); 2]));
													v327 = v326;
													v328 = bic_r(v321, v327);
													v329 = any(&v328);
													if v329 {
														v332 = i9f07df18b1ab11c1(cx, fp.wrapping_add(5120), v328, a0, v313);
														v337 = bsl_r(v328, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v332, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(12u32 as u32)), v326);
														v340 = v337;
														break 'b64;
													} else {
														v340 = v326;
														break 'b64;
													}
												}
												'b70: {
													v341 = v340;
													v342 = and_r(v321, v341);
													v343 = bic_r(v321, v342);
													v344 = bic_r(v343, v302);
													v345 = any(&v344);
													if v345 {
														'b71: {
															v348 = cge_r(v314, splat(2u32 as u32));
															v349 = and_r(v344, v348);
															v350 = any(&v349);
															if v350 {
																v358 = lda_u64(add64(a0, splat64(184u64 as u64)), v349);
																v359 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																v360 = if01de79757b1be61(cx, fp.wrapping_add(4096), v349, a0, v313);
																i06ec1dbd0b643370(cx, fp.wrapping_add(4096), v349, a1, 8u32, v358, v359, v184, v181, v360, cat_w(a2, R([vdupq_n_u32(0); 2])));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v366 = bsl_r(v344, add_r(v314, splat(1u32 as u32)), v314);
														v353 = v366;
														break 'b70;
													} else {
														v353 = v314;
														break 'b70;
													}
												}
												v354 = bic_r(v321, v302);
												v355 = any(&v354);
												if v355 {
													v368 = ic2e5e6f008fb052b(cx, fp.wrapping_add(4096), v354, a0, a2, v313);
													(v312, v313, v314) = (v354, v368, v353);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v317 = bsl_r(v304, splat(4294967295u32 as u32), v303);
									v162 = v317;
									break 'b24;
								}
							} else {
								v162 = v303;
								break 'b24;
							}
						} else {
							v162 = v183;
							break 'b24;
						}
					}
				} else {
					v162 = v156;
					break 'b24;
				}
			} else {
				v162 = splat(v147 as u32);
				break 'b24;
			}
		}
		return v162;
	}
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieaefc87a1ac8ccea(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: u64;
	let mut v111: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v137: u64;
	let mut v138: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(73728);
	ifda0216f638d56dc(cx, fp.wrapping_add(56832), v6, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v6) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = ic2c17aa8155b9af3(cx, fp.wrapping_add(56832), v6, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = ib9bd12cf59c960a7(cx, fp.wrapping_add(56832), v6, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v47) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v6, v97);
			v99 = bic_r(v6, v98);
			v100 = any(&v99);
			if v100 {
				v103 = cne_r(v90, splat(0u32 as u32));
				v104 = and_r(v99, v103);
				v105 = orr_r(v98, v104);
				v106 = bic_r(v99, v105);
				v107 = any(&v106);
				if v107 {
					v110 = (fp as u64).wrapping_add(19968);
					v111 = (fp as u64).wrapping_add(76800);
					i05a0a2b81072f040(cx, fp.wrapping_add(56832), v106, v49, v64, v67, false, v110.wrapping_sub(v111));
					v115 = (((v110.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v116 = v64.wrapping_add(4u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					v118 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v106, v49, v117);
					v119 = (fp as u64).wrapping_add(33792);
					v120 = (fp as u64).wrapping_add(59904);
					i19f34fa7df511e7d(cx, fp.wrapping_add(56832), v106, v118, v115, v119.wrapping_sub(v120));
					v123 = (((v116 as u64)) as *const u32).read_unaligned();
					v124 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v106, v49, v123);
					v126 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v127 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v106, v49, v126);
					v128 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v119 as u64) as *const u8, (v128 as u64) as *mut u8, 64);
					v130 = (((v128 as u64)) as *const u64).read_unaligned();
					v132 = (((v130.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v133 = (fp as u64).wrapping_add(38144);
					v134 = (fp as u64).wrapping_add(70656);
					i7e06558401bb4de0(cx, fp.wrapping_add(56832), v106, v127, v110, v132, v133.wrapping_sub(v134));
					v137 = (fp as u64).wrapping_add(44800);
					v138 = (fp as u64).wrapping_add(89088);
					iaa284cb850b8f339(cx, fp.wrapping_add(56832), v106, v110, v119, v124, v133, v137.wrapping_sub(v138));
					i5789909238ab0c35(cx, fp.wrapping_add(56832), v106, v137, v124, v75);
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

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieaf04a15410e91b2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v10: R<2>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v41: u64;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v61: R<2>;
	let mut v71: R<4>;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v147: R<4>;
	let mut v155: R<4>;
	let mut v158: R<4>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v654: u32;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v198: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v200: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v201: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v292: bool;
	let mut v238: R<2>;
	let mut v239: u32;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<4>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v330: R<2>;
	let mut v343: bool;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v393: R<4>;
	let mut v395: R<4>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<4>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v406: u32;
	let mut v407: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v367: bool;
	let mut v408: bool;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v410: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v420: R<4>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v434: u32;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v438: R<2>;
	let mut v501: R<4>;
	let mut v505: R<4>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: bool;
	let mut v512: R<2>;
	let mut v453: R<4>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v460: R<4>;
	let mut v462: u64;
	let mut v467: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v522: R<4>;
	let mut v523: u64;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<4>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v547: R<2>;
	let mut v548: u32;
	let mut v549: R<2>;
	let mut v470: u32;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v530: u64;
	let mut v531: u64;
	let mut v535: u64;
	let mut v536: u64;
	let mut v550: bool;
	let mut v540: R<4>;
	let mut v541: R<2>;
	let mut v542: R<4>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v560: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v552: R<2>;
	let mut v482: u32;
	let mut v568: R<4>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v582: u32;
	let mut v583: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v558: R<2>;
	let mut v584: bool;
	let mut v593: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: bool;
	let mut v586: R<2>;
	let mut v601: R<4>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v608: R<4>;
	let mut v610: u64;
	let mut v615: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: bool;
	let mut v618: u32;
	let mut v625: R<2>;
	let mut v626: u32;
	let mut v627: R<4>;
	let mut v623: R<2>;
	let mut v628: bool;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: bool;
	let mut v630: R<4>;
	let mut v651: u32;
	let mut v642: R<4>;
	let mut v644: R<4>;
	let mut v645: R<4>;
	let mut v631: R<4>;
	let mut v633: R<2>;
	let mut v648: u32;
	v10 = k;
	v32 = 0u32;
	v33 = 0u64;
	v41 = 0u64;
	v42 = false;
	v44 = lda_u32(add64(a0, splat64(308u64 as u64)), v10);
	(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v10, v44, 0u32, splat64(v41 as u64), splat64(v41 as u64), splat64(v41 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v59 = any(&v46);
			if v59 {
				v63 = cne_r(v47, splat(4294967295u32 as u32));
				v66 = and_r(v63, splat(if ((v48 < 65u32)) { u32::MAX } else { 0 }));
				v67 = and_r(v46, v66);
				v68 = any(&v67);
				if v68 {
					'b9: {
						v71 = fla((fp as u64).wrapping_add(1024), 80);
						v72 = (l64(a0)[first(&v67) & 7] as u64);
						v74 = eq64(a0, splat64(v72 as u64));
						v75 = bic_r(v67, v74);
						v76 = any(&v75);
						if v76 {
							v79 = (fp as u64).wrapping_add(1024);
							v80 = (fp as u64).wrapping_add(18432);
							i7cfd740552a3f27f(cx, fp.wrapping_add(9728), v67, a0, v47, v79.wrapping_sub(v80));
							break 'b9;
						} else {
							v84 = (fp as u64).wrapping_add(1024);
							v85 = (fp as u64).wrapping_add(18432);
							i24fd5690fc2e3f96(cx, fp.wrapping_add(9728), v67, v72, v47, v84.wrapping_sub(v85));
							break 'b9;
						}
					}
					'b14: {
						v90 = ld_u64(((fp as u64).wrapping_add(1024).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v92 = ld_u64(((fp as u64).wrapping_add(1024).wrapping_add(24u64)) as *const u8, iota(0), 80);
						v94 = ld_u64(((fp as u64).wrapping_add(1024).wrapping_add(32u64)) as *const u8, iota(0), 80);
						v96 = ld_u32(((fp as u64).wrapping_add(1024).wrapping_add(40u64)) as *const u8, iota(0), 80);
						v98 = ld_u32(((fp as u64).wrapping_add(1024).wrapping_add(44u64)) as *const u8, iota(0), 80);
						v100 = ld_u32(((fp as u64).wrapping_add(1024).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v102 = ld_u32(((fp as u64).wrapping_add(1024).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v104 = ld_u32(((fp as u64).wrapping_add(1024).wrapping_add(56u64)) as *const u8, iota(0), 80);
						v106 = cne_r(ld_u8(((fp as u64).wrapping_add(1024).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v107 = bsl_w(v67, v90, v49);
						v108 = bsl_w(v67, v92, v50);
						v109 = bsl_w(v67, v94, v51);
						v110 = bsl_r(v67, v96, v52);
						v111 = bsl_r(v67, v98, v53);
						v112 = bsl_r(v67, v100, v54);
						v113 = bsl_r(v67, v102, v55);
						v114 = bsl_r(v67, v104, v56);
						v115 = bsl_r(v67, v106, v57);
						v116 = sub_r(v112, v111);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(1024), iota(0), 80), &v67, 80);
						v120 = ceq_r(v116, splat(0u32 as u32));
						v121 = and_r(v67, v120);
						v122 = bic_r(v67, v121);
						v123 = any(&v122);
						if v123 {
							'b17: {
								v125 = v115;
								v126 = and_r(v122, v125);
								v127 = any(&v126);
								if v127 {
									'b20: {
										v132 = add64(a0, splat64(304u64 as u64));
										v133 = lda_u32(v132, v126);
										v135 = cne_r(v133, splat(0u32 as u32));
										v136 = and_r(v126, v135);
										v137 = bic_r(v126, v135);
										v138 = any(&v136);
										if v138 {
											v147 = lda_u64(add64(a0, splat64(280u64 as u64)), v136);
											v155 = lda_u64(add64(v107, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v147, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v136);
											v158 = v155;
											break 'b20;
										} else {
											v158 = splat64(v33 as u64);
											break 'b20;
										}
									}
									v159 = bsl_w(v137, splat64(0u64 as u64), v158);
									v161 = eq64(v159, splat64(0u64 as u64));
									v162 = and_r(v126, v161);
									v164 = bsl_r(v162, add_r(v58, v116), v58);
									v165 = orr_r(v121, v162);
									v166 = bic_r(v126, v165);
									v167 = any(&v166);
									if v167 {
										v170 = lda_u32(add64(v107, splat64(632u64 as u64)), v166);
										v172 = lda_u32(add64(v107, splat64(332u64 as u64)), v166);
										v179 = mul64(shr64(add64(add64(v159, mul64(splat64(4u64 as u64), add64(cat_w(v170, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
										v180 = ideb9da9d73ad0863(cx, fp.wrapping_add(9728), v166, a0, 0u32);
										v191 = lda_u32(add64(v107, add64(v159, mul64(splat64(4u64 as u64), cat_w(and_r((lo::<2, 4>(shr64(mul64(v180, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v170), R([vdupq_n_u32(0); 2]))))), v166);
										(v194, v195, v196, v197) = (v166, v191, 0u32, v164);
										'l27: loop {
											'b35: {
												v198 = any(&v194);
												if v198 {
													v203 = cne_r(v195, splat(0u32 as u32));
													v206 = and_r(v203, clt_r(splat(v196 as u32), v172));
													v207 = and_r(v194, v206);
													v208 = any(&v207);
													if v208 {
														'b42: {
															v212 = sub_r(add_r(v111, v195), splat(1u32 as u32));
															v213 = lda_u32(v132, v207);
															v214 = i2a16a128ad0708d9(cx, fp.wrapping_add(9728), v207, a0, v71, v212, v213);
															v215 = ceq_r(v214, splat((0i64 as i32) as u32));
															v216 = v215;
															v217 = and_r(v207, v216);
															v218 = any(&v217);
															if v218 {
																v221 = i9d92a15158c91d03(cx, fp.wrapping_add(9728), v217, a0, v71, v212);
																v223 = bsl_r(v217, ceq_r(v221, R([vdupq_n_u32(0); 2])), v215);
																v226 = v223;
																break 'b42;
															} else {
																v226 = v215;
																break 'b42;
															}
														}
														v227 = v226;
														v228 = and_r(v207, v227);
														v230 = bsl_r(v228, add_r(v197, splat(1u32 as u32)), v197);
														if v208 {
															v238 = lda_u32(add64(v107, add64(v179, mul64(splat64(4u64 as u64), cat_w(sub_r(v195, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))))), v207);
															v239 = v196.wrapping_add(1u32);
															(v194, v195, v196, v197) = (v207, v238, v239, v230);
															continue 'l27;
														} else {
															v200 = v230;
															break 'b35;
														}
													} else {
														v200 = v197;
														break 'b35;
													}
												} else {
													v200 = v197;
													break 'b35;
												}
											}
											v201 = orr_r(v165, v166);
											(v141, v142) = (v201, v200);
											break 'b17;
										}
									} else {
										(v141, v142) = (v165, v164);
										break 'b17;
									}
								} else {
									(v141, v142) = (v121, v58);
									break 'b17;
								}
							}
							v143 = bic_r(v122, v141);
							v144 = any(&v143);
							if v144 {
								'b28: {
									v242 = add64(a0, splat64(304u64 as u64));
									v243 = lda_u32(v242, v143);
									v244 = cne_r(v243, splat(0u32 as u32));
									v245 = v244;
									v246 = and_r(v143, v245);
									v247 = any(&v246);
									if v247 {
										v250 = ia49c60614a0e84a3(cx, fp.wrapping_add(9728), v246, a0, v47);
										v252 = bsl_r(v246, ceq_r(v250, R([vdupq_n_u32(0); 2])), v244);
										v255 = v252;
										break 'b28;
									} else {
										v255 = v244;
										break 'b28;
									}
								}
								v256 = v255;
								v257 = and_r(v143, v256);
								v258 = orr_r(v141, v257);
								v259 = bic_r(v143, v258);
								v260 = any(&v259);
								if v260 {
									v262 = ibfa978a021d1c0b7(cx, fp.wrapping_add(9728), v259, a0, v71);
									v263 = v262;
									v264 = and_r(v259, v263);
									v265 = add64(a0, splat64(332u64 as u64));
									v266 = lda_u32(v265, v264);
									v267 = add64(a0, splat64(328u64 as u64));
									v268 = lda_u32(v267, v264);
									v271 = bsl_r(v264, add_r(v142, sub_r(v266, v268)), v142);
									v272 = orr_r(v258, v264);
									v273 = bic_r(v259, v272);
									v274 = any(&v273);
									if v274 {
										v277 = lda_u32(v242, v273);
										v279 = ceq_r(v277, splat(0u32 as u32));
										v280 = and_r(v273, v279);
										v282 = bsl_r(v280, add_r(v271, v116), v271);
										v283 = orr_r(v272, v280);
										v284 = bic_r(v273, v283);
										v285 = any(&v284);
										if v285 {
											(v290, v291) = (v284, splat(0u32 as u32));
											'l43: loop {
												'b50: {
													v292 = any(&v290);
													if v292 {
														'b51: {
															v300 = lda_u32(v242, v290);
															v301 = clt_r(v291, v300);
															v303 = and_r(v301, clt_r(v291, v114));
															v304 = v303;
															v305 = and_r(v290, v304);
															v306 = any(&v305);
															if v306 {
																v311 = lda_u8(add64(v108, cat_w(v291, R([vdupq_n_u32(0); 2]))), v305);
																v312 = v311;
																v314 = lda_u64(add64(a0, splat64(280u64 as u64)), v305);
																v321 = bsl_r(v305, ceq_r(v312, and_r((lo::<2, 4>(shrv64(v314, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v291), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v303);
																v324 = v321;
																break 'b51;
															} else {
																v324 = v303;
																break 'b51;
															}
														}
														v325 = v324;
														v326 = and_r(v290, v325);
														v327 = any(&v326);
														if v327 {
															v330 = bsl_r(v326, add_r(v291, splat(1u32 as u32)), v291);
															(v290, v291) = (v326, v330);
															continue 'l43;
														} else {
															break 'b50;
														}
													} else {
														break 'b50;
													}
												}
												'b57: {
													v294 = lda_u32(v242, v284);
													v296 = ceq_r(v291, v294);
													v297 = and_r(v284, v296);
													v298 = any(&v297);
													if v298 {
														(v340, v341, v342) = (v297, v111, v112);
														'l56: loop {
															'b64: {
																v343 = any(&v340);
																if v343 {
																	v346 = clt_r(v341, v342);
																	v347 = and_r(v340, v346);
																	v348 = any(&v347);
																	if v348 {
																		v353 = add_r(v341, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v342, v341).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																		v354 = i2a16a128ad0708d9(cx, fp.wrapping_add(9728), v347, a0, v71, v353, v291);
																		v356 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v354.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																		v357 = and_r(v347, v356);
																		v358 = bic_r(v347, v356);
																		v360 = bsl_r(v357, add_r(v353, splat(1u32 as u32)), v341);
																		v361 = bsl_r(v358, v353, v342);
																		(v340, v341, v342) = (v347, v360, v361);
																		continue 'l56;
																	} else {
																		(v364, v365, v366) = (v297, v341, v112);
																		break 'b64;
																	}
																} else {
																	(v364, v365, v366) = (v297, v341, v112);
																	break 'b64;
																}
															}
															'l64: loop {
																'b72: {
																	v367 = any(&v364);
																	if v367 {
																		v375 = clt_r(v365, v366);
																		v376 = and_r(v364, v375);
																		v377 = any(&v376);
																		if v377 {
																			v382 = add_r(v365, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v366, v365).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																			v383 = i2a16a128ad0708d9(cx, fp.wrapping_add(9728), v376, a0, v71, v382, v291);
																			v385 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v383.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																			v386 = and_r(v376, v385);
																			v387 = bic_r(v376, v385);
																			v389 = bsl_r(v386, add_r(v382, splat(1u32 as u32)), v365);
																			v390 = bsl_r(v387, v382, v366);
																			(v364, v365, v366) = (v376, v389, v390);
																			continue 'l64;
																		} else {
																			break 'b72;
																		}
																	} else {
																		break 'b72;
																	}
																}
																v371 = bsl_r(v297, add_r(v282, sub_r(v365, v341)), v282);
																v372 = orr_r(v283, v297);
																(v335, v336) = (v372, v371);
																break 'b57;
															}
														}
													} else {
														(v335, v336) = (v283, v282);
														break 'b57;
													}
												}
												v337 = bic_r(v284, v335);
												v338 = any(&v337);
												if v338 {
													v393 = fla((fp as u64).wrapping_add(9728), 80);
													cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(1024), &v337, 80);
													v395 = fla((fp as u64).wrapping_add(9792), 80);
													v396 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v397 = v396;
													v398 = bic_r(v337, v397);
													v399 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
													v401 = lda_u32(add64(v399, splat64(36u64 as u64)), v398);
													v402 = bsl_r(v398, v401, splat(0u32 as u32));
													(v405, v406, v407) = (v337, 0u32, splat(4294967295u32 as u32));
													'l65: loop {
														'b75: {
															v408 = any(&v405);
															if v408 {
																v412 = clt_r(splat(v406 as u32), v402);
																v415 = and_r(v412, ceq_r(v407, splat(4294967295u32 as u32)));
																v416 = and_r(v405, v415);
																v417 = any(&v416);
																if v417 {
																	v420 = ib737ef52a56dbd2f(cx, fp.wrapping_add(9728), v416, v71, v406);
																	v422 = lda_u32(add64(v420, splat64(4u64 as u64)), v416);
																	v423 = ceq_r(v422, splat(2u32 as u32));
																	v424 = v423;
																	v425 = and_r(v416, v424);
																	v427 = lda_u32(add64(v420, splat64(0u64 as u64)), v425);
																	v428 = lda_u32(v242, v425);
																	v430 = and_r(v423, cge_r(v427, v428));
																	(v433, v434, v435) = (v416, 0u32, v430);
																	'l76: loop {
																		'b85: {
																			v436 = any(&v433);
																			if v436 {
																				v445 = lda_u32(v242, v433);
																				v448 = and_r(clt_r(splat(v434 as u32), v445), v435);
																				v449 = and_r(v433, v448);
																				v450 = any(&v449);
																				if v450 {
																					v453 = add64(v420, splat64(8u64 as u64));
																					v457 = lda_u16(add64(v453, splat64(((2u32.wrapping_mul(v434) as u64)) as u64)), v449);
																					v458 = v457;
																					v460 = lda_u64(add64(a0, splat64(280u64 as u64)), v449);
																					v462 = (4u32.wrapping_mul(v434) as u64);
																					v467 = bsl_r(v449, ceq_r(v458, and_r((lo::<2, 4>(shr64(v460, (v462 as u32) % 64))), splat(15u32 as u32))), v435);
																					if v450 {
																						v470 = v434.wrapping_add(1u32);
																						(v433, v434, v435) = (v449, v470, v467);
																						continue 'l76;
																					} else {
																						v438 = v467;
																						break 'b85;
																					}
																				} else {
																					v438 = v435;
																					break 'b85;
																				}
																			} else {
																				v438 = v435;
																				break 'b85;
																			}
																		}
																		'b96: {
																			v440 = ceq_r(v438, R([vdupq_n_u32(0); 2]));
																			v441 = and_r(v416, v440);
																			v442 = bic_r(v416, v441);
																			v443 = any(&v442);
																			if v443 {
																				iddc8788510e8c1d4(cx, fp.wrapping_add(9728), v442, a0, v420);
																				v474 = lda_u32(v265, v442);
																				v475 = lda_u32(v267, v442);
																				v477 = bsl_r(v442, sub_r(v474, v475), v407);
																				v480 = v477;
																				break 'b96;
																			} else {
																				v480 = v407;
																				break 'b96;
																			}
																		}
																		if v417 {
																			v482 = v406.wrapping_add(1u32);
																			(v405, v406, v407) = (v416, v482, v480);
																			continue 'l65;
																		} else {
																			v410 = v480;
																			break 'b75;
																		}
																	}
																} else {
																	v410 = v407;
																	break 'b75;
																}
															} else {
																v410 = v407;
																break 'b75;
															}
														}
														if v338 {
															'b88: {
																v485 = ceq_r(v410, splat(4294967295u32 as u32));
																v486 = v485;
																v487 = and_r(v337, v486);
																v488 = lda_u32(v242, v487);
																v490 = and_r(v485, ceq_r(v488, splat(1u32 as u32)));
																v492 = and_r(v490, ne64(v109, splat64(0u64 as u64)));
																v495 = and_r(v492, cne_r(v110, splat(2u32 as u32)));
																v496 = and_r(v337, v495);
																v497 = any(&v496);
																if v497 {
																	v501 = lda_u64(add64(a0, splat64(280u64 as u64)), v496);
																	v505 = i9d4f360786739392(cx, fp.wrapping_add(9728), v496, v109, and_r((lo::<2, 4>(shr64(v501, (0u64 as u32) % 64))), splat(15u32 as u32)));
																	v507 = ne64(v505, splat64(0u64 as u64));
																	v508 = and_r(v496, v507);
																	v509 = any(&v508);
																	if v509 {
																		'b97: {
																			v522 = ideb9da9d73ad0863(cx, fp.wrapping_add(9728), v508, a0, 0u32);
																			v523 = (l64(v505)[first(&v508) & 7] as u64);
																			v525 = eq64(v505, splat64(v523 as u64));
																			v526 = bic_r(v508, v525);
																			v527 = any(&v526);
																			if v527 {
																				v530 = (fp as u64).wrapping_add(8448);
																				v531 = (fp as u64).wrapping_add(11264);
																				if00148d5d44c5e98(cx, fp.wrapping_add(9728), v508, v505, v522, v530.wrapping_sub(v531));
																				break 'b97;
																			} else {
																				v535 = (fp as u64).wrapping_add(8448);
																				v536 = (fp as u64).wrapping_add(11264);
																				ic627dac896821dc7(cx, fp.wrapping_add(9728), v508, v523, v522, v535.wrapping_sub(v536));
																				break 'b97;
																			}
																		}
																		v540 = fla((fp as u64).wrapping_add(8452), 8);
																		v541 = ld_u32(((fp as u64).wrapping_add(8452)) as *const u8, iota(0), 8);
																		v542 = fla((fp as u64).wrapping_add(8448), 8);
																		v543 = ld_u32(((fp as u64).wrapping_add(8448)) as *const u8, iota(0), 8);
																		v545 = bsl_r(v508, sub_r(v541, v543), v410);
																		v512 = v545;
																		break 'b88;
																	} else {
																		v512 = v410;
																		break 'b88;
																	}
																} else {
																	v512 = v410;
																	break 'b88;
																}
															}
															cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(1024), &v337, 80);
															v514 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
															v515 = v514;
															v516 = bic_r(v337, v515);
															v517 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
															v519 = lda_u32(add64(v517, splat64(36u64 as u64)), v516);
															v520 = bsl_r(v516, v519, splat(0u32 as u32));
															(v547, v548, v549) = (v337, 0u32, v512);
															'l95: loop {
																'b104: {
																	v550 = any(&v547);
																	if v550 {
																		v560 = clt_r(splat(v548 as u32), v520);
																		v563 = and_r(v560, ceq_r(v549, splat(4294967295u32 as u32)));
																		v564 = and_r(v547, v563);
																		v565 = any(&v564);
																		if v565 {
																			v568 = ib737ef52a56dbd2f(cx, fp.wrapping_add(9728), v564, v71, v548);
																			v570 = lda_u32(add64(v568, splat64(4u64 as u64)), v564);
																			v571 = ceq_r(v570, splat(0u32 as u32));
																			v572 = v571;
																			v573 = and_r(v564, v572);
																			v575 = lda_u32(add64(v568, splat64(0u64 as u64)), v573);
																			v576 = lda_u32(v242, v573);
																			v578 = and_r(v571, ceq_r(v575, v576));
																			(v581, v582, v583) = (v564, 0u32, v578);
																			'l105: loop {
																				'b110: {
																					v584 = any(&v581);
																					if v584 {
																						v593 = lda_u32(v242, v581);
																						v596 = and_r(clt_r(splat(v582 as u32), v593), v583);
																						v597 = and_r(v581, v596);
																						v598 = any(&v597);
																						if v598 {
																							v601 = add64(v568, splat64(8u64 as u64));
																							v605 = lda_u16(add64(v601, splat64(((2u32.wrapping_mul(v582) as u64)) as u64)), v597);
																							v606 = v605;
																							v608 = lda_u64(add64(a0, splat64(280u64 as u64)), v597);
																							v610 = (4u32.wrapping_mul(v582) as u64);
																							v615 = bsl_r(v597, ceq_r(v606, and_r((lo::<2, 4>(shr64(v608, (v610 as u32) % 64))), splat(15u32 as u32))), v583);
																							if v598 {
																								v618 = v582.wrapping_add(1u32);
																								(v581, v582, v583) = (v597, v618, v615);
																								continue 'l105;
																							} else {
																								v586 = v615;
																								break 'b110;
																							}
																						} else {
																							v586 = v583;
																							break 'b110;
																						}
																					} else {
																						v586 = v583;
																						break 'b110;
																					}
																				}
																				'b116: {
																					v588 = ceq_r(v586, R([vdupq_n_u32(0); 2]));
																					v589 = and_r(v564, v588);
																					v590 = bic_r(v564, v589);
																					v591 = any(&v590);
																					if v591 {
																						(v625, v626, v627) = (v590, 0u32, splat64(2611923443488327891u64 as u64));
																						'l115: loop {
																							'b123: {
																								v628 = any(&v625);
																								if v628 {
																									v635 = lda_u32(v242, v625);
																									v637 = clt_r(splat(v626 as u32), v635);
																									v638 = and_r(v625, v637);
																									v639 = any(&v638);
																									if v639 {
																										v642 = ideb9da9d73ad0863(cx, fp.wrapping_add(9728), v638, a0, v626);
																										v644 = i72aa3ab776aae9a9(cx, fp.wrapping_add(9728), v638, v107, 0u32, v627, v642);
																										v645 = bsl_w(v638, v644, v627);
																										if v639 {
																											v648 = v626.wrapping_add(1u32);
																											(v625, v626, v627) = (v638, v648, v645);
																											continue 'l115;
																										} else {
																											v630 = v645;
																											break 'b123;
																										}
																									} else {
																										v630 = v627;
																										break 'b123;
																									}
																								} else {
																									v630 = v627;
																									break 'b123;
																								}
																							}
																							v631 = iddf22e2f1a6a545b(cx, fp.wrapping_add(9728), v590, v107, 0u32, v548, v630);
																							v633 = bsl_r(v590, (lo::<2, 4>(v631)), v549);
																							v623 = v633;
																							break 'b116;
																						}
																					} else {
																						v623 = v549;
																						break 'b116;
																					}
																				}
																				if v565 {
																					v651 = v548.wrapping_add(1u32);
																					(v547, v548, v549) = (v564, v651, v623);
																					continue 'l95;
																				} else {
																					v552 = v623;
																					break 'b104;
																				}
																			}
																		} else {
																			v552 = v549;
																			break 'b104;
																		}
																	} else {
																		v552 = v549;
																		break 'b104;
																	}
																}
																v554 = ceq_r(v552, splat(4294967295u32 as u32));
																v555 = bic_r(v337, v554);
																v558 = bsl_r(v337, add_r(v336, bsl_r(v555, v552, v116)), v336);
																v130 = v558;
																break 'b14;
															}
														} else {
															v130 = v336;
															break 'b14;
														}
													}
												} else {
													v130 = v336;
													break 'b14;
												}
											}
										} else {
											v130 = v282;
											break 'b14;
										}
									} else {
										v130 = v271;
										break 'b14;
									}
								} else {
									v130 = v142;
									break 'b14;
								}
							} else {
								v130 = v142;
								break 'b14;
							}
						} else {
							v130 = v58;
							break 'b14;
						}
					}
					if v68 {
						v654 = v48.wrapping_add(1u32);
						(v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v67, v113, v654, v107, v108, v109, v110, v111, v112, v113, v114, v115, v130);
						continue 'l1;
					} else {
						v61 = v130;
						break 'b6;
					}
				} else {
					v61 = v58;
					break 'b6;
				}
			} else {
				v61 = v58;
				break 'b6;
			}
		}
		return v61;
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb17f86f3b8f7ff3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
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
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: R<2>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(v25)[first(&v36) & 7] as u32);
			v38 = (words2(v13)[first(&v36) & 7] as u32);
			v39 = (words2(a2)[first(&v36) & 7] as u32);
			v40 = ic07582859f682a39(cx, fp.wrapping_add(3072), v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `ch_parts_chains`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb21948949a13ada(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v27: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v31: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				v14 = a1.wrapping_add(184u32.wrapping_mul(v11));
				v18 = (((a0.wrapping_add(((v14.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
				v22 = (((a0.wrapping_add(((v14.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
				v24 = v12.wrapping_add(v18.wrapping_add(v22));
				v25 = any(&v0);
				if v25 {
					v31 = v11.wrapping_add(1u32);
					if v25 {
						if ((v31 < a2)) {
							(v11, v12) = (v31, v24);
							continue 'l3;
						} else {
							v27 = v24;
							break 'b4;
						}
					} else {
						v27 = v24;
						break 'b4;
					}
				} else {
					v27 = v24;
					break 'b4;
				}
			}
		} else {
			v27 = 0u32;
			break 'b4;
		}
	}
	return v27;
}

/// `ch_record_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb561b4953280219(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v18: u32;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v35: R<2>;
	let mut v40: u32;
	'b4: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		if ((0u32 < a2)) {
			(v13, v14, v15, v16) = (v0, 0u32, splat(v9 as u32), v6);
			'l3: loop {
				v18 = a1.wrapping_add(184u32.wrapping_mul(v14));
				v22 = (((base_on(&v13, (a0.wrapping_add(((v18.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
				v26 = eq64(splat64(((((v22 as i32)) as i64)) as u64), a3);
				v27 = and_r(v13, v26);
				v28 = bsl_r(v27, splat(v18 as u32), v15);
				v29 = orr_r(v16, v27);
				v30 = bic_r(v13, v29);
				v31 = any(&v30);
				if v31 {
					v40 = v14.wrapping_add(1u32);
					if v31 {
						if ((v40 < a2)) {
							(v13, v14, v15, v16) = (v30, v40, v28, v29);
							continue 'l3;
						} else {
							(v33, v34) = (v29, v28);
							break 'b4;
						}
					} else {
						(v33, v34) = (v29, v28);
						break 'b4;
					}
				} else {
					(v33, v34) = (v29, v28);
					break 'b4;
				}
			}
		} else {
			(v33, v34) = (v6, splat(v9 as u32));
			break 'b4;
		}
	}
	v35 = bic_r(v0, v33);
	return bsl_r(v35, splat(4294967295u32 as u32), v34);
}

/// `names_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb61673fa4570491(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64) {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v62: R<2>;
	'b3: {
		v0 = k;
		v9 = i9f07df18b1ab11c1(cx, fp.wrapping_add(6656), v0, a0, a1);
		v10 = and_r(v9, splat(65535u32 as u32));
		v11 = fla((fp as u64).wrapping_add(768), 56);
		v12 = fla((fp as u64).wrapping_add(2560), 24);
		v13 = (l64(a0)[first(&v0) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			v19 = (fp as u64).wrapping_add(2560);
			v20 = (fp as u64).wrapping_add(7168);
			i12845db79e72f95a(cx, fp.wrapping_add(5632), v0, a0, a1, v19.wrapping_sub(v20));
			break 'b3;
		} else {
			v24 = (fp as u64).wrapping_add(2560);
			v25 = (fp as u64).wrapping_add(7168);
			icf0afbc823540127(cx, fp.wrapping_add(5632), v0, v13, a1, v24.wrapping_sub(v25));
			break 'b3;
		}
	}
	'b8: {
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v30 = fla((fp as u64).wrapping_add(817), 56);
		v31 = ceq_r(v10, splat(41u32 as u32));
		stj_u8(v0, and_r(orr_r(v31, ceq_r(v10, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(816), 56);
		v36 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = cge_r(v10, splat(51u32 as u32));
				v42 = v41;
				v43 = and_r(v38, v42);
				v44 = any(&v43);
				if v44 {
					v57 = ifd6c2706a1790934(cx, fp.wrapping_add(5632), v43, a0, a1);
					v58 = bsl_r(v43, v57, v41);
					v61 = v58;
					break 'b9;
				} else {
					v61 = v41;
					break 'b9;
				}
			}
			v62 = bsl_r(v38, v61, v36);
			v47 = v62;
			break 'b8;
		} else {
			v47 = v36;
			break 'b8;
		}
	}
	stj_u8(v0, and_r(v47, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v49 = fla((fp as u64).wrapping_add(818), 56);
	v51 = i6d3768a4bc54d7b4(cx, fp.wrapping_add(5632), v0, a0, a1, add64(v11, splat64(24u64 as u64)));
	stj_u8(v0, and_r(v51, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v53 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `chains_aggs`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb76a23ad13bf5f4(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	iefb67e4aef0d8887(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `probe_cmp`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iebaa26282d3bde26(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v22: u64;
	let mut v28: R<4>;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19, v20) = (v1, 0u32, splat(v12 as u32), v7);
			'l3: loop {
				v22 = (((base_on(&v17, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
				v28 = i770a2305cbd0b2e4(cx, fp.wrapping_add(4608), v17, a1, a2, ((((v22.wrapping_shr(((4u32.wrapping_mul(v18) as u64)) as u32) as u32)) & 15u32)));
				v29 = ie346babcab6553d9(cx, fp.wrapping_add(4608), v17, a0, v18);
				v31 = ne64(v28, splat64(v29 as u64));
				v32 = and_r(v17, v31);
				v34 = lt64s(v28, splat64(v29 as u64));
				v35 = bic_r(v32, v34);
				v37 = bsl_r(v32, bsl_r(v35, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v19);
				v38 = orr_r(v20, v32);
				v39 = bic_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v18.wrapping_add(1u32);
					if v40 {
						if ((v49 < a3)) {
							(v17, v18, v19, v20) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v7, splat(v12 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat((0i64 as i32) as u32), v43);
}

