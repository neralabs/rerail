//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `delta_instance`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i40888f513c4d75b5(cx: &Cx, fp: *mut u8, k: R<2>, a1: u64, a2: u32) -> u32 {
	let a0: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let mut v4: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

/// `k0_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i40be50a495198b2d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	v1 = k;
	v15 = 8u32.wrapping_mul(a3);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = if4efe24dd03617c6(cx, fp.wrapping_add(18432), v1, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = if4efe24dd03617c6(cx, fp.wrapping_add(18432), v1, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = if4efe24dd03617c6(cx, fp.wrapping_add(18432), v1, a0, ((v55 as u32)));
	v58 = (fp as u64).wrapping_add(20224);
	(((v58 as u64)) as *mut u64).write_unaligned(v23.wrapping_add(((v29 as u64))));
	v62 = (fp as u64).wrapping_add(20232);
	(((v62 as u64)) as *mut u64).write_unaligned(v37.wrapping_add(((v43 as u64))));
	v66 = (fp as u64).wrapping_add(20240);
	(((v66 as u64)) as *mut u64).write_unaligned(v57);
	v68 = (fp as u64).wrapping_add(20248);
	(((v68 as u64)) as *mut u64).write_unaligned(a2);
	v70 = (fp as u64).wrapping_add(20256);
	(((v70 as u64)) as *mut u64).write_unaligned(0u64);
	v72 = (((v62 as u64)) as *const u64).read_unaligned();
	i6856429e75c943fa(cx, fp.wrapping_add(32256), v1, v72, v49, v58.wrapping_add(40u64));
	v75 = (fp as u64).wrapping_add(26112);
	core::ptr::copy((v58 as u64) as *const u8, (v75 as u64) as *mut u8, 184);
	v77 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((v75 as u64) as *const u8, (v77 as u64) as *mut u8, 184);
	v79 = (fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 184);
	return ;
}

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i40e2ccf9837dad02(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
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
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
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
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i40f91cbb04053852(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: u32;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v36: bool;
	let mut v40: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = ia13b1a2c1c3e0a95(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
		v16 = (v15 != 4294967295u32);
		if v16 {
			v18 = (v12 != 0u32);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	'b6: {
		if v21 {
			v24 = v14.wrapping_mul(8u32).wrapping_add(v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v32 = (((a0.wrapping_add(((v26.wrapping_add(128u32.wrapping_mul(v24)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (v32 != 0u32);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v21;
			break 'b6;
		}
	}
	'b9: {
		if v36 {
			v40 = v15;
			break 'b9;
		} else {
			v40 = 4294967295u32;
			break 'b9;
		}
	}
	return v40;
}

/// `sk_counter_add`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4141ae286833ff9b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: i64) {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	v4 = k;
	v14 = lo::<2, 4>(and_r(shr64(a1, (8u64 as u32) % 64), splat64(255u64 as u64)));
	v15 = a0.wrapping_add(336u64);
	v18 = add64(splat64(v15 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
	v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v4, v14), 4);
	v20 = v19;
	v23 = eq64(and_r(a1, splat64(1u64 as u64)), splat64(0u64 as u64));
	v24 = bic_r(v4, v23);
	v26 = bsl_r(v24, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
	{ let i = words2(v14); stj_u32(v4, add_r(v20, mul_r(v26, splat(((a2 as u32)) as u32))), |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	return ;
}

/// `wv_ezero`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i415be3ee35d04bbf(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v8 = lda_u64_o(add64(a0, splat64(176u64 as u64)), v1);
		v12 = lda_u32_o(add64(v8, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v13 = sub_r(v12, splat(1u32 as u32));
		v14 = id85799e4a8657b1b(cx, fp.wrapping_add(10240), v1, a0, a1, v13);
		v15 = ceq_r(v14, R([vdupq_n_u32(0); 2]));
		v16 = v15;
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i75b84e9df2757a8e(cx, fp.wrapping_add(10240), v17, a0, a1, v13);
			v22 = bsl_r(v17, eq64(v20, splat64((0i64 as i64) as u64)), v15);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v15;
			break 'b3;
		}
	}
	return v25;
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4193f489c4a5af56(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(25088), v13);
	v66 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ic2c17aa8155b9af3(cx, fp.wrapping_add(25088), v13, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = ib9bd12cf59c960a7(cx, fp.wrapping_add(25088), v13, v69);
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
					v125 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v124);
					v127 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v128 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v127);
					v130 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v132 = (((v125.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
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
											v172 = i616bb776cb8903df(cx, fp.wrapping_add(25088), v168, v125, v128, v138, v134);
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
									v202 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v201);
									v204 = (((v202.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v206 = v204;
									break 'b29;
								}
							}
							v207 = v77.wrapping_add(28u64);
							v208 = (((v207 as u64)) as *const u32).read_unaligned();
							v209 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v208);
							v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v212 = 4u32.wrapping_mul(v133);
							v217 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v206 as u32), v144))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
							v218 = ide5e70a0c2d208a8(cx, fp.wrapping_add(25088), v119, v88, 4u32, v217);
							if ((!v218)) {
								return ;
							} else {
								if v120 {
									v227 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v211 as u32), v145))), R([vdupq_n_u32(0); 2])))[first(&v119) & 7] as u64);
									v228 = ide5e70a0c2d208a8(cx, fp.wrapping_add(25088), v119, v88, 7u32, v227);
									if ((!v228)) {
										return ;
									} else {
										if v120 {
											v235 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v236 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v235);
											i8363434e1a57ac40(cx, fp.wrapping_add(25088), v119, v125, v128, v236, v130, v134, 2u32);
											v239 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v240 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v239);
											v241 = (((v207 as u64)) as *const u32).read_unaligned();
											v242 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v241);
											v244 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v245 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v119, v63, v244);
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
																	v281 = i616bb776cb8903df(cx, fp.wrapping_add(25088), v277, v125, v128, v249, v134);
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

/// `ix_place_pass`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i42009fa71f662e64(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, a4, a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, a4);
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i3faae14867e49444(cx, fp.wrapping_add(12288), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `phase_ixhash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i42783e6686863b12(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v15 = fla((fp as u64).wrapping_add(3584), 480);
		cpy(at((fp as u64).wrapping_add(3584), iota(0), 480), l64(a2), &v1, 480);
		v17 = fla((fp as u64).wrapping_add(3804), 480);
		v18 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
		v19 = bsl_r(v1, { let w0 = words2(a3); let w1 = words2(v18); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
		v20 = lda_u64(a1, v1);
		v22 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v26 = add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 2])));
		v27 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 480);
		v28 = cge_r(v19, v27);
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((fp as u64).wrapping_add(20224), 480);
			cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(3584), &v30, 480);
			v35 = i8997ee3a373c8240(cx, fp.wrapping_add(36352), v30, a0, v33, v19);
			v39 = lda_u32_o(add64(a0, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v30);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = add64(v15, splat64(232u64 as u64));
			v50 = ld_u32(((fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
			v51 = bsl_r(v46, { let w0 = words2(a3); let w1 = words2(v50); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
			v52 = add64(v15, splat64(56u64 as u64));
			v53 = cat_w(v19, R([vdupq_n_u32(0); 2]));
			v55 = add64(v52, mul64(v53, splat64(32u64 as u64)));
			v56 = add64(v15, splat64(16u64 as u64));
			v59 = lda_u32_o(add64(v56, mul64(v53, splat64(4u64 as u64))), v46);
			v60 = iace6275bb93434f5(cx, fp.wrapping_add(19968), v46, v49, v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	sta_u64_o(v26, v1, v64);
	return ;
}

/// `wv_seeds`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i427ed916f9d12e4a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let mut v11: R<2>;
	let mut v23: u32;
	let mut v30: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v55: bool;
	let mut v61: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v92: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v98: u32;
	let mut v100: u32;
	let mut v101: u32;
	'b10: {
		'b5: {
			v11 = k;
			v23 = (((a2.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			if ((a4 != 3u32)) {
				if ((v23 != 0u32)) {
					v30 = (((a2.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
					if ((v30 != 0u32)) {
						v38 = 0u32;
						break 'b10;
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if ((a4 == 0u32)) {
			v41 = (((a0.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
			v43 = (((a1.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v45 = v41.wrapping_mul(((v43 as u32)));
			v38 = v45;
			break 'b10;
		} else {
			if ((a4 == 1u32)) {
				v50 = (((a0.wrapping_add(544u64) as u64)) as *const u32).read_unaligned();
				v52 = (((a0.wrapping_add(576u64) as u64)) as *const u32).read_unaligned();
				v53 = v50.wrapping_add(v52);
				v38 = v53;
				break 'b10;
			} else {
				'b17: {
					v55 = (a4 == 2u32);
					if v55 {
						if ((v23 >= 2u32)) {
							v61 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v61 != 2u32)) {
								v66 = (((a0.wrapping_add(568u64) as u64)) as *const u32).read_unaligned();
								v67 = ia0ae20dd4d64a10b(cx, fp.wrapping_add(2048), v11, a0, a2);
								v68 = v66.wrapping_sub(v67);
								v38 = v68;
								break 'b10;
							} else {
								break 'b17;
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				if v55 {
					v73 = (((a0.wrapping_add(552u64) as u64)) as *const u32).read_unaligned();
					v74 = ia0ae20dd4d64a10b(cx, fp.wrapping_add(2048), v11, a0, a2);
					v75 = v73.wrapping_sub(v74);
					v77 = (((a0.wrapping_add(576u64) as u64)) as *const u32).read_unaligned();
					v78 = v75.wrapping_add(v77);
					v38 = v78;
					break 'b10;
				} else {
					'b26: {
						if ((a4 == 4u32)) {
							v83 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v83 == 0u32)) {
								v38 = 0u32;
								break 'b10;
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					}
					if ((v23 != 0u32)) {
						v92 = (((a0.wrapping_add(560u64) as u64)) as *const u32).read_unaligned();
						v94 = (((a3.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v95 = v92.wrapping_mul(v94);
						v38 = v95;
						break 'b10;
					} else {
						v98 = (((a0.wrapping_add(560u64) as u64)) as *const u32).read_unaligned();
						v100 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v101 = v98.wrapping_mul(v100);
						v38 = v101;
						break 'b10;
					}
				}
			}
		}
	}
	return v38;
}

/// `wv_run_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4289160552b96a73(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: u32;
	v1 = k;
	v11 = add64(a0, splat64(176u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = ifd21b99daa111633(cx, fp.wrapping_add(11264), v1, v12, a1);
	(v15, v16, v17) = (v1, 0u32, splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v22 = lda_u64(v11, v15);
				v26 = lda_u32(add64(v22, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v15);
				v29 = and_r(clt_r(splat(v16 as u32), v26), v17);
				v30 = and_r(v15, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v37 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v13.0[r], vdupq_n_s32(-(((v16 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
						v38 = and_r(v30, v37);
						v39 = any(&v38);
						if v39 {
							v42 = ia84b22cd7130f0bc(cx, fp.wrapping_add(11264), v38, a2, a3, splat(v16 as u32));
							v47 = ia04fb137aa15a21d(cx, fp.wrapping_add(11264), v38, a0, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v16))) as u32)));
							v49 = bsl_r(v38, eq64(v42, v47), v17);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v17;
							break 'b9;
						}
					}
					if v31 {
						v54 = v16.wrapping_add(1u32);
						(v15, v16, v17) = (v30, v54, v52);
						continue 'l1;
					} else {
						v20 = v52;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `digest_before`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i42e0d055bfc680c6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<4>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v12 = lda_u64_o(a0, v1);
		v14 = lda_u32_o(add64(v12, splat64(0u64 as u64)), v1);
		v16 = ceq_r(a2, v14);
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v17);
			v22 = lda_u32(add64(a1, splat64(12u64 as u64)), v17);
			v30 = lda_u64_o(add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(v14, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) }))), R([vdupq_n_u32(0); 2]))), v17);
			(v33, v34) = (v17, v30);
			break 'b3;
		} else {
			(v33, v34) = (v5, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b6: {
		v35 = bic_r(v1, v33);
		v36 = any(&v35);
		if v36 {
			v38 = lda_u64(a1, v35);
			v40 = lda_u32(add64(a1, splat64(12u64 as u64)), v35);
			v46 = lda_u64_o(add64(v38, cat_w(add_r(v40, mul_r(splat(8u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32(-6)); r += 1; } R(_o) }))), R([vdupq_n_u32(0); 2]))), v35);
			v47 = lda_u64(a1, v35);
			v49 = lda_u32(add64(a1, splat64(8u64 as u64)), v35);
			v54 = lda_u64_o(add64(v47, cat_w(add_r(v49, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v35);
			v56 = bsl_w(v35, add64(v46, v54), v34);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v34;
			break 'b6;
		}
	}
	return v59;
}

/// `phase_encruns`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i42fc58836d90865f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v19: i64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v189: u64;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v171: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v186: R<2>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v20 = add64(a0, splat64(336u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = cgt_r(v21, splat(1u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v23);
		v26 = lda_u32(v20, v24);
		v27 = bsl_r(v25, splat(1u32 as u32), v26);
		v28 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v27); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
		v29 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v27); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
		v30 = fla((fp as u64).wrapping_add(12544), 4);
		v189 = (fp as u64).wrapping_add(12544);
		v31 = add64(a0, splat64(248u64 as u64));
		v32 = add64(a0, splat64(316u64 as u64));
		v33 = lda_u32(v32, v1);
		v34 = add_r(v33, v28);
		v35 = fla((fp as u64).wrapping_add(13568), 4);
		v36 = (l64(v31)[first(&v1) & 7] as u64);
		v38 = eq64(v31, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			iee5a1c945ee87c49(cx, fp.wrapping_add(17408), v1, v31, v34, splat(0u32 as u32), splat(0u32 as u32));
			v43 = fla((fp as u64).wrapping_add(22528), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		} else {
			i9e531b8a3dffec12(cx, fp.wrapping_add(17408), v1, v36, v34, 0u32, 0u32);
			v47 = fla((fp as u64).wrapping_add(22528), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		}
	}
	'b6: {
		cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(13568), &v1, 32);
		v52 = lda_u32(add64(a0, splat64(300u64 as u64)), v1);
		v53 = mul_r(splat(4u32 as u32), v28);
		v54 = add64(a0, splat64(312u64 as u64));
		v55 = lda_u32(v54, v1);
		v58 = add_r(v52, mul_r(v53, add_r(v55, splat(1u32 as u32))));
		v60 = lda_u32(add64(a0, splat64(304u64 as u64)), v1);
		v61 = mul_r(splat(8u32 as u32), v28);
		v62 = lda_u32(v54, v1);
		v64 = add_r(v60, mul_r(v61, v62));
		v66 = ceq_r(v29, splat(0u32 as u32));
		v67 = and_r(v1, v66);
		v68 = any(&v67);
		if v68 {
			v70 = lda_u64(v31, v67);
			v71 = lda_u64(v31, v67);
			v72 = lda_u32(v32, v67);
			v73 = add_r(v72, v28);
			v74 = fla((fp as u64).wrapping_add(17408), 104);
			cpy(at((fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v67, 104);
			v76 = fla((fp as u64).wrapping_add(17448), 104);
			v77 = ld_u32(((fp as u64).wrapping_add(17448)) as *const u8, iota(0), 104);
			v78 = fla((fp as u64).wrapping_add(17504), 104);
			v79 = ld_u32(((fp as u64).wrapping_add(17504)) as *const u8, iota(0), 104);
			v89 = lda_u32_o(add64(v71, cat_w(add_r(add_r(v77, mul_r(add_r(mul_r(add_r(mul_r(v73, v79), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v67);
			v93 = add64(v70, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v89)), R([vdupq_n_u32(0); 2])));
			v94 = lda_u32(v54, v67);
			sta_u32_o(v93, v67, v94);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v98 = mul_r(v29, splat(128u32 as u32));
	v99 = lda_u32(v54, v1);
	v100 = add_r(v98, splat(128u32 as u32));
	v102 = clt_r(v99, v100);
	v103 = bic_r(v1, v102);
	v104 = bsl_r(v103, v100, v99);
	v106 = cge_r(v98, v104);
	v107 = and_r(v1, v106);
	v108 = bic_r(v1, v107);
	v109 = any(&v108);
	if v109 {
		'b11: {
			v111 = lda_u64(v31, v108);
			v112 = lda_u32(v32, v108);
			v113 = add_r(v112, v28);
			v114 = fla((fp as u64).wrapping_add(17408), 104);
			cpy(at((fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v108, 104);
			v116 = fla((fp as u64).wrapping_add(17444), 104);
			v117 = ld_u32(((fp as u64).wrapping_add(17444)) as *const u8, iota(0), 104);
			v118 = fla((fp as u64).wrapping_add(17496), 104);
			v119 = ld_u32(((fp as u64).wrapping_add(17496)) as *const u8, iota(0), 104);
			v129 = lda_u32_o(add64(v111, cat_w(add_r(add_r(v117, mul_r(add_r(mul_r(add_r(mul_r(v113, v119), v29), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v108);
			v131 = cgt_r(v98, splat(0u32 as u32));
			v132 = and_r(v108, v131);
			v133 = bic_r(v108, v131);
			v134 = any(&v132);
			if v134 {
				v138 = i3785bc6ab8671770(cx, fp.wrapping_add(17408), v132, a0, v189, sub_r(v98, splat(1u32 as u32)));
				v141 = v138;
				break 'b11;
			} else {
				v141 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v142 = bsl_w(v133, splat64((0i64 as i64) as u64), v141);
		(v144, v145, v146, v147) = (v108, v98, v142, v129);
		'l12: loop {
			v148 = any(&v144);
			if v148 {
				v151 = clt_r(v145, v104);
				v152 = and_r(v144, v151);
				v153 = any(&v152);
				if v153 {
					'b19: {
						v156 = i3785bc6ab8671770(cx, fp.wrapping_add(17408), v152, a0, v189, v145);
						v157 = ceq_r(v145, splat(0u32 as u32));
						v160 = orr_r(v157, ne64(v156, v146));
						v161 = and_r(v152, v160);
						v162 = any(&v161);
						if v162 {
							v165 = lda_u64(v31, v161);
							sta_u32(add64(v165, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v147)), R([vdupq_n_u32(0); 2]))), v161, v145);
							v171 = lda_u64(v31, v161);
							sta_u64(add64(v171, cat_w(add_r(v64, mul_r(splat(8u32 as u32), v147)), R([vdupq_n_u32(0); 2]))), v161, v156);
							v178 = bsl_r(v161, add_r(v147, splat(1u32 as u32)), v147);
							v181 = v178;
							break 'b19;
						} else {
							v181 = v147;
							break 'b19;
						}
					}
					v182 = bsl_w(v152, v156, v146);
					v183 = bic_r(v152, v107);
					v184 = any(&v183);
					if v184 {
						v186 = add_r(v145, splat(1u32 as u32));
						(v144, v145, v146, v147) = (v183, v186, v182, v181);
						continue 'l12;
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

/// `merge_stats_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4340f4ecfba88ac8(cx: Cx) {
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
	i686c52b79a9b2167(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_line_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i434ce7f6732728cd(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) {
	let mut v1: R<2>;
	let mut v18: i64;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v92: R<4>;
	let mut v95: R<4>;
	'b3: {
		v1 = k;
		v18 = 0i64;
		v19 = fla((fp as u64).wrapping_add(8192), 128);
		stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(8192)).wrapping_add(j as u64 * 128)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(8200), 128);
		stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(8200)).wrapping_add(j as u64 * 128)) as *mut u8);
		v23 = fla((fp as u64).wrapping_add(8208), 128);
		stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(8208)).wrapping_add(j as u64 * 128)) as *mut u8);
		v25 = fla((fp as u64).wrapping_add(8216), 128);
		v28 = lda_u32_o(add64(a1, cat_w(a5, R([vdupq_n_u32(0); 2]))), v1);
		stj_u64(v1, sx64(v28), |j| (((fp as u64).wrapping_add(8216)).wrapping_add(j as u64 * 128)) as *mut u8);
		v32 = fla((fp as u64).wrapping_add(8224), 128);
		v36 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		stj_u64(v1, sx64(v36), |j| (((fp as u64).wrapping_add(8224)).wrapping_add(j as u64 * 128)) as *mut u8);
		v40 = fla((fp as u64).wrapping_add(8240), 128);
		v44 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v46 = ceq_r(v44, splat(2u32 as u32));
		v47 = bic_r(v1, v46);
		stj_u32(v1, bsl_r(v47, splat(0u32 as u32), splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(8240)).wrapping_add(j as u64 * 128)) as *mut u8);
		v50 = fla((fp as u64).wrapping_add(8248), 128);
		stj_u32(v1, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4)), |j| (((fp as u64).wrapping_add(8248)).wrapping_add(j as u64 * 128)) as *mut u8);
		v54 = fla((fp as u64).wrapping_add(8252), 128);
		stj_u32(v1, a5, |j| (((fp as u64).wrapping_add(8252)).wrapping_add(j as u64 * 128)) as *mut u8);
		v56 = fla((fp as u64).wrapping_add(8256), 128);
		v60 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v64 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v65 = add64(v19, splat64(72u64 as u64));
		v66 = i21775e59ee1c565f(cx, fp.wrapping_add(16384), v1, a0, a1, v60, v64, v65);
		v67 = v66;
		v68 = bic_r(v1, v67);
		stj_u32(v1, bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(8256)).wrapping_add(j as u64 * 128)) as *mut u8);
		v71 = fla((fp as u64).wrapping_add(8244), 128);
		v72 = ld_u32(((fp as u64).wrapping_add(8256)) as *const u8, iota(0), 128);
		v74 = cne_r(v72, splat(0u32 as u32));
		v75 = and_r(v1, v74);
		v76 = bic_r(v1, v74);
		v77 = fla((fp as u64).wrapping_add(8312), 128);
		v78 = ld_u32(((fp as u64).wrapping_add(8312)) as *const u8, iota(0), 128);
		stj_u32(v1, bsl_r(v76, splat(0u32 as u32), v78), |j| (((fp as u64).wrapping_add(8244)).wrapping_add(j as u64 * 128)) as *mut u8);
		v81 = fla((fp as u64).wrapping_add(8232), 128);
		v82 = ld_u32(((fp as u64).wrapping_add(8256)) as *const u8, iota(0), 128);
		v84 = cne_r(v82, splat(0u32 as u32));
		v85 = and_r(v1, v84);
		v86 = bic_r(v1, v84);
		v87 = any(&v85);
		if v87 {
			v89 = i82204b0f66e3bac0(cx, fp.wrapping_add(16384), v85, a1, v65);
			v92 = v89;
			break 'b3;
		} else {
			v92 = splat64(v18 as u64);
			break 'b3;
		}
	}
	stj_u64(v1, bsl_w(v86, splat64((0i64 as i64) as u64), v92), |j| (((fp as u64).wrapping_add(8232)).wrapping_add(j as u64 * 128)) as *mut u8);
	v95 = fla((fp as u64).wrapping_add(12288), 128);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(8192), &v1, 128);
	return ;
}

/// `wave_head_count`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i436ba1b92c4e89c3(cx: Cx) {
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
	i29135c7da7cae153(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_xany`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i43ce37ec76a91452(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<4>;
	let mut v70: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v102: R<2>;
	'b5: {
		v3 = k;
		v16 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
		v18 = lda_u64(add64(a0, splat64(176u64 as u64)), v3);
		v22 = lda_u32_o(add64(v18, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v23 = i8096fd2ab1584026(cx, fp.wrapping_add(35840), v3, v16, v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v3, v25);
		v27 = bic_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a0, splat64(192u64 as u64));
			v31 = lda_u64(v30, v27);
			v32 = lda_u64(v30, v27);
			v34 = lda_u32(add64(a0, splat64(200u64 as u64)), v27);
			v36 = lda_u32_o(add64(v32, splat64(324u64 as u64)), v27);
			v43 = lda_u32_o(add64(v31, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v36, v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v27);
			v45 = i58c4101c20c1db75(cx, fp.wrapping_add(35840), v27, a0, v23, splat(a2 as u32), v43);
			v47 = ceq_r(v45, splat(4294967295u32 as u32));
			v48 = and_r(v27, v47);
			v49 = orr_r(v26, v48);
			v50 = bic_r(v27, v49);
			v51 = any(&v50);
			if v51 {
				'b8: {
					v56 = fla((fp as u64).wrapping_add(10240), 384);
					v57 = fla((fp as u64).wrapping_add(22528), 384);
					v58 = (l64(a0)[first(&v50) & 7] as u64);
					v60 = eq64(a0, splat64(v58 as u64));
					v61 = bic_r(v50, v60);
					v62 = any(&v61);
					if v62 {
						ie94a3136d34b8c3c(cx, fp.wrapping_add(35840), v50, a0, a1, v23, v45);
						v66 = fla((fp as u64).wrapping_add(71680), 384);
						cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(71680), &v50, 384);
						break 'b8;
					} else {
						if45a87e43cc40c6e(cx, fp.wrapping_add(35840), v50, v58, a1, v23, v45);
						v70 = fla((fp as u64).wrapping_add(71680), 384);
						cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(71680), &v50, 384);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(22528), &v50, 384);
				v74 = iefd9649b1efbedb3(cx, fp.wrapping_add(35840), v50, v56);
				(v76, v77, v78, v79) = (v50, v74, splat(if false { u32::MAX } else { 0 }), v49);
				'l9: loop {
					'b14: {
						v80 = any(&v76);
						if v80 {
							v88 = cne_r(v77, splat(4294967295u32 as u32));
							v89 = and_r(v76, v88);
							v90 = any(&v89);
							if v90 {
								v93 = i70cd42f9a2459a08(cx, fp.wrapping_add(46592), v89, a0, a1, v23, v45, v77, splat(4294967295u32 as u32));
								v94 = v93;
								v95 = and_r(v89, v94);
								v96 = bsl_r(v95, splat(if true { u32::MAX } else { 0 }), v78);
								v97 = orr_r(v79, v95);
								v98 = bic_r(v89, v97);
								v99 = any(&v98);
								if v99 {
									v102 = iefd9649b1efbedb3(cx, fp.wrapping_add(35840), v98, v56);
									(v76, v77, v78, v79) = (v98, v102, v96, v97);
									continue 'l9;
								} else {
									(v82, v83) = (v97, v96);
									break 'b14;
								}
							} else {
								(v82, v83) = (v79, v78);
								break 'b14;
							}
						} else {
							(v82, v83) = (v79, v78);
							break 'b14;
						}
					}
					v84 = bic_r(v50, v82);
					v85 = bsl_r(v84, splat(if false { u32::MAX } else { 0 }), v83);
					v54 = v85;
					break 'b5;
				}
			} else {
				v54 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v54 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v54;
}

/// `merge_digests_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i43edbba29e3b08a2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: u64;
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
	let mut v45: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		id077d899083c9b9c(cx, fp.wrapping_add(26112), v3, a0, a1, a2, false);
		v14 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(26112), v3, v21, v17);
		v24 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v45 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v38 = (((v29 as u64)) as *const u64).read_unaligned();
			v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v43 = v40.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v45 = v43;
			break 'b3;
		}
	}
	return v45;
}

/// `delta_work`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4405edcdb8ec60ea(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v24: R<2>;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v114: u64;
	let mut v102: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u64;
	let mut v121: u32;
	let mut v125: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v140: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v156: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v172: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v236: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v268: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v284: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v332: u32;
	let mut v334: u64;
	let mut v336: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v348: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v364: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v380: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v396: u32;
	let mut v398: u64;
	let mut v400: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v412: u32;
	let mut v414: u64;
	let mut v416: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v428: u32;
	let mut v430: u64;
	'b3: {
		v24 = k;
		v50 = (((a0 as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v92 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v93 = (((v50 as u64)) as *const u64).read_unaligned();
		v94 = v50.wrapping_add(8u64);
		v98 = v94.wrapping_add((((v93.wrapping_sub(1u64) as u64)).wrapping_mul(32u64)));
		if ((v93 == 0u64)) {
			v114 = 0u64;
			break 'b3;
		} else {
			v102 = (((v98 as u64)) as *const u32).read_unaligned();
			if ((v102 != 4294967295u32)) {
				v114 = 0u64;
				break 'b3;
			} else {
				'b8: {
					v106 = v52.wrapping_add(0u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					v108 = v98.wrapping_add(16u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((v107 == ((v109.wrapping_shr(32u64 as u32) as u32)))) {
						v117 = (((v52.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = v54.wrapping_sub(((v117 as u64)));
						v124 = v119;
						break 'b8;
					} else {
						v121 = (((v106 as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							v124 = 0u64;
							break 'b8;
						} else {
							v132 = v52.wrapping_add(8u64);
							v133 = (((v132 as u64)) as *const u32).read_unaligned();
							v134 = (((v108 as u64)) as *const u64).read_unaligned();
							if ((v133 == ((v134.wrapping_shr(32u64 as u32) as u32)))) {
								v140 = (((v52.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v142 = v56.wrapping_sub(((v140 as u64)));
								v124 = v142;
								break 'b8;
							} else {
								v144 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									v124 = 0u64;
									break 'b8;
								} else {
									v148 = v52.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v150 = (((v108 as u64)) as *const u64).read_unaligned();
									if ((v149 == ((v150.wrapping_shr(32u64 as u32) as u32)))) {
										v156 = (((v52.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v158 = v58.wrapping_sub(((v156 as u64)));
										v124 = v158;
										break 'b8;
									} else {
										v160 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v160 == 0u32)) {
											v124 = 0u64;
											break 'b8;
										} else {
											v164 = v52.wrapping_add(24u64);
											v165 = (((v164 as u64)) as *const u32).read_unaligned();
											v166 = (((v108 as u64)) as *const u64).read_unaligned();
											if ((v165 == ((v166.wrapping_shr(32u64 as u32) as u32)))) {
												v172 = (((v52.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v174 = v60.wrapping_sub(((v172 as u64)));
												v124 = v174;
												break 'b8;
											} else {
												v176 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v176 == 0u32)) {
													v124 = 0u64;
													break 'b8;
												} else {
													v180 = v52.wrapping_add(32u64);
													v181 = (((v180 as u64)) as *const u32).read_unaligned();
													v182 = (((v108 as u64)) as *const u64).read_unaligned();
													if ((v181 == ((v182.wrapping_shr(32u64 as u32) as u32)))) {
														v188 = (((v52.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v190 = v62.wrapping_sub(((v188 as u64)));
														v124 = v190;
														break 'b8;
													} else {
														v192 = (((v180 as u64)) as *const u32).read_unaligned();
														if ((v192 == 0u32)) {
															v124 = 0u64;
															break 'b8;
														} else {
															v196 = v52.wrapping_add(40u64);
															v197 = (((v196 as u64)) as *const u32).read_unaligned();
															v198 = (((v108 as u64)) as *const u64).read_unaligned();
															if ((v197 == ((v198.wrapping_shr(32u64 as u32) as u32)))) {
																v204 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v206 = v64.wrapping_sub(((v204 as u64)));
																v124 = v206;
																break 'b8;
															} else {
																v208 = (((v196 as u64)) as *const u32).read_unaligned();
																if ((v208 == 0u32)) {
																	v124 = 0u64;
																	break 'b8;
																} else {
																	v212 = v52.wrapping_add(48u64);
																	v213 = (((v212 as u64)) as *const u32).read_unaligned();
																	v214 = (((v108 as u64)) as *const u64).read_unaligned();
																	if ((v213 == ((v214.wrapping_shr(32u64 as u32) as u32)))) {
																		v220 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v222 = v66.wrapping_sub(((v220 as u64)));
																		v124 = v222;
																		break 'b8;
																	} else {
																		v224 = (((v212 as u64)) as *const u32).read_unaligned();
																		if ((v224 == 0u32)) {
																			v124 = 0u64;
																			break 'b8;
																		} else {
																			v228 = v52.wrapping_add(56u64);
																			v229 = (((v228 as u64)) as *const u32).read_unaligned();
																			v230 = (((v108 as u64)) as *const u64).read_unaligned();
																			if ((v229 == ((v230.wrapping_shr(32u64 as u32) as u32)))) {
																				v236 = (((v52.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v238 = v68.wrapping_sub(((v236 as u64)));
																				v124 = v238;
																				break 'b8;
																			} else {
																				v240 = (((v228 as u64)) as *const u32).read_unaligned();
																				if ((v240 == 0u32)) {
																					v124 = 0u64;
																					break 'b8;
																				} else {
																					v244 = v52.wrapping_add(64u64);
																					v245 = (((v244 as u64)) as *const u32).read_unaligned();
																					v246 = (((v108 as u64)) as *const u64).read_unaligned();
																					if ((v245 == ((v246.wrapping_shr(32u64 as u32) as u32)))) {
																						v252 = (((v52.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																						v254 = v70.wrapping_sub(((v252 as u64)));
																						v124 = v254;
																						break 'b8;
																					} else {
																						v256 = (((v244 as u64)) as *const u32).read_unaligned();
																						if ((v256 == 0u32)) {
																							v124 = 0u64;
																							break 'b8;
																						} else {
																							v260 = v52.wrapping_add(72u64);
																							v261 = (((v260 as u64)) as *const u32).read_unaligned();
																							v262 = (((v108 as u64)) as *const u64).read_unaligned();
																							if ((v261 == ((v262.wrapping_shr(32u64 as u32) as u32)))) {
																								v268 = (((v52.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																								v270 = v72.wrapping_sub(((v268 as u64)));
																								v124 = v270;
																								break 'b8;
																							} else {
																								v272 = (((v260 as u64)) as *const u32).read_unaligned();
																								if ((v272 == 0u32)) {
																									v124 = 0u64;
																									break 'b8;
																								} else {
																									v276 = v52.wrapping_add(80u64);
																									v277 = (((v276 as u64)) as *const u32).read_unaligned();
																									v278 = (((v108 as u64)) as *const u64).read_unaligned();
																									if ((v277 == ((v278.wrapping_shr(32u64 as u32) as u32)))) {
																										v284 = (((v52.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																										v286 = v74.wrapping_sub(((v284 as u64)));
																										v124 = v286;
																										break 'b8;
																									} else {
																										v288 = (((v276 as u64)) as *const u32).read_unaligned();
																										if ((v288 == 0u32)) {
																											v124 = 0u64;
																											break 'b8;
																										} else {
																											v292 = v52.wrapping_add(88u64);
																											v293 = (((v292 as u64)) as *const u32).read_unaligned();
																											v294 = (((v108 as u64)) as *const u64).read_unaligned();
																											if ((v293 == ((v294.wrapping_shr(32u64 as u32) as u32)))) {
																												v300 = (((v52.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																												v302 = v76.wrapping_sub(((v300 as u64)));
																												v124 = v302;
																												break 'b8;
																											} else {
																												v304 = (((v292 as u64)) as *const u32).read_unaligned();
																												if ((v304 == 0u32)) {
																													v124 = 0u64;
																													break 'b8;
																												} else {
																													v308 = v52.wrapping_add(96u64);
																													v309 = (((v308 as u64)) as *const u32).read_unaligned();
																													v310 = (((v108 as u64)) as *const u64).read_unaligned();
																													if ((v309 == ((v310.wrapping_shr(32u64 as u32) as u32)))) {
																														v316 = (((v52.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																														v318 = v78.wrapping_sub(((v316 as u64)));
																														v124 = v318;
																														break 'b8;
																													} else {
																														v320 = (((v308 as u64)) as *const u32).read_unaligned();
																														if ((v320 == 0u32)) {
																															v124 = 0u64;
																															break 'b8;
																														} else {
																															v324 = v52.wrapping_add(104u64);
																															v325 = (((v324 as u64)) as *const u32).read_unaligned();
																															v326 = (((v108 as u64)) as *const u64).read_unaligned();
																															if ((v325 == ((v326.wrapping_shr(32u64 as u32) as u32)))) {
																																v332 = (((v52.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																v334 = v80.wrapping_sub(((v332 as u64)));
																																v124 = v334;
																																break 'b8;
																															} else {
																																v336 = (((v324 as u64)) as *const u32).read_unaligned();
																																if ((v336 == 0u32)) {
																																	v124 = 0u64;
																																	break 'b8;
																																} else {
																																	v340 = v52.wrapping_add(112u64);
																																	v341 = (((v340 as u64)) as *const u32).read_unaligned();
																																	v342 = (((v108 as u64)) as *const u64).read_unaligned();
																																	if ((v341 == ((v342.wrapping_shr(32u64 as u32) as u32)))) {
																																		v348 = (((v52.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																		v350 = v82.wrapping_sub(((v348 as u64)));
																																		v124 = v350;
																																		break 'b8;
																																	} else {
																																		v352 = (((v340 as u64)) as *const u32).read_unaligned();
																																		if ((v352 == 0u32)) {
																																			v124 = 0u64;
																																			break 'b8;
																																		} else {
																																			v356 = v52.wrapping_add(120u64);
																																			v357 = (((v356 as u64)) as *const u32).read_unaligned();
																																			v358 = (((v108 as u64)) as *const u64).read_unaligned();
																																			if ((v357 == ((v358.wrapping_shr(32u64 as u32) as u32)))) {
																																				v364 = (((v52.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																				v366 = v84.wrapping_sub(((v364 as u64)));
																																				v124 = v366;
																																				break 'b8;
																																			} else {
																																				v368 = (((v356 as u64)) as *const u32).read_unaligned();
																																				if ((v368 == 0u32)) {
																																					v124 = 0u64;
																																					break 'b8;
																																				} else {
																																					v372 = v52.wrapping_add(128u64);
																																					v373 = (((v372 as u64)) as *const u32).read_unaligned();
																																					v374 = (((v108 as u64)) as *const u64).read_unaligned();
																																					if ((v373 == ((v374.wrapping_shr(32u64 as u32) as u32)))) {
																																						v380 = (((v52.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																						v382 = v86.wrapping_sub(((v380 as u64)));
																																						v124 = v382;
																																						break 'b8;
																																					} else {
																																						v384 = (((v372 as u64)) as *const u32).read_unaligned();
																																						if ((v384 == 0u32)) {
																																							v124 = 0u64;
																																							break 'b8;
																																						} else {
																																							v388 = v52.wrapping_add(136u64);
																																							v389 = (((v388 as u64)) as *const u32).read_unaligned();
																																							v390 = (((v108 as u64)) as *const u64).read_unaligned();
																																							if ((v389 == ((v390.wrapping_shr(32u64 as u32) as u32)))) {
																																								v396 = (((v52.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																								v398 = v88.wrapping_sub(((v396 as u64)));
																																								v124 = v398;
																																								break 'b8;
																																							} else {
																																								v400 = (((v388 as u64)) as *const u32).read_unaligned();
																																								if ((v400 == 0u32)) {
																																									v124 = 0u64;
																																									break 'b8;
																																								} else {
																																									v404 = v52.wrapping_add(144u64);
																																									v405 = (((v404 as u64)) as *const u32).read_unaligned();
																																									v406 = (((v108 as u64)) as *const u64).read_unaligned();
																																									if ((v405 == ((v406.wrapping_shr(32u64 as u32) as u32)))) {
																																										v412 = (((v52.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																										v414 = v90.wrapping_sub(((v412 as u64)));
																																										v124 = v414;
																																										break 'b8;
																																									} else {
																																										v416 = (((v404 as u64)) as *const u32).read_unaligned();
																																										if ((v416 == 0u32)) {
																																											v124 = 0u64;
																																											break 'b8;
																																										} else {
																																											v421 = (((v52.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																											v422 = (((v108 as u64)) as *const u64).read_unaligned();
																																											if ((v421 == ((v422.wrapping_shr(32u64 as u32) as u32)))) {
																																												v428 = (((v52.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																												v430 = v92.wrapping_sub(((v428 as u64)));
																																												v124 = v430;
																																												break 'b8;
																																											} else {
																																												v124 = 0u64;
																																												break 'b8;
																																											}
																																										}
																																									}
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
				v125 = (((v108 as u64)) as *const u64).read_unaligned();
				v129 = v124.wrapping_add(((((v125 as u32)) as u64))).wrapping_add(320u64);
				v114 = v129;
				break 'b3;
			}
		}
	}
	return v114;
}

/// `wv_rhead`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i440e633bad2ebbb5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v22: u32;
	let mut v30: u32;
	let mut v39: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v46: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v54: u32;
	let mut v56: u32;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = 8u32.wrapping_mul(a1);
		v22 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v22 != 4294967295u32)) {
			v30 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v30;
			break 'b3;
		} else {
			'b6: {
				v32 = a0.wrapping_add(208u64);
				v33 = (fp as u64).wrapping_add(10752);
				core::ptr::copy((v32 as u64) as *const u8, (v33 as u64) as *mut u8, 56);
				v35 = (fp as u64).wrapping_add(10792);
				v36 = (((v35 as u64)) as *const u32).read_unaligned();
				v37 = (v36 <= 1u32);
				if v37 {
					v46 = v37;
					break 'b6;
				} else {
					v42 = (fp as u64).wrapping_add(10796);
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v44 = (v43 == 2u32);
					v46 = v44;
					break 'b6;
				}
			}
			if ((!v46)) {
				v54 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v39 = v54;
				break 'b3;
			} else {
				v56 = ie0b68d1e8e9a32dd(cx, fp.wrapping_add(10752), v0, v15, a1, a2, a3);
				v39 = v56;
				break 'b3;
			}
		}
	}
	return v39;
}

/// `merge_passes_again`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i442acbecd31883f3(cx: Cx) {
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
	i86fb48704effd432(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_form`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i447a3799fbe9f5e6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: i64, a2: i64) -> i64 {
	let mut v2: R<2>;
	let mut v16: i64;
	let mut v18: i64;
	let mut v22: i64;
	let mut v26: u64;
	let mut v29: i64;
	let mut v34: u64;
	let mut v38: i64;
	let mut v40: i64;
	let mut v42: i64;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = a1.wrapping_shr((18i64 as i64) as u32);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = (a1 & (262143i64 as i64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = (a1 as u64);
						v29 = (v26.wrapping_sub(((a2 as u64))) as i64);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = (a1.wrapping_shr((18i64 as i64) as u32) as u64);
							v38 = (v34.wrapping_sub(((a2.wrapping_shr((18i64 as i64) as u32) as u64))) as i64);
							v16 = v38;
							break 'b3;
						} else {
							v40 = (a1 & (262143i64 as i64));
							v42 = v40.wrapping_sub(((a2 & (262143i64 as i64))));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `state_first`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i44bfedf1449318da(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<4>;
	let mut v20: u64;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	'b3: {
		v0 = k;
		v6 = fla((fp as u64).wrapping_add(6400), 384);
		v7 = fla((fp as u64).wrapping_add(38144), 384);
		v8 = fla((fp as u64).wrapping_add(50432), 384);
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			i846ba6f6cb546105(cx, fp.wrapping_add(75264), v0, a0, splat(a1 as u32));
			v16 = fla((fp as u64).wrapping_add(93696), 384);
			cpyb((fp as u64).wrapping_add(50432), (fp as u64).wrapping_add(93696), &v0, 384);
			break 'b3;
		} else {
			i95cfc2da765b5ff9(cx, fp.wrapping_add(75264), v0, v9, a1);
			v20 = (fp as u64).wrapping_add(93696);
			cpy(at((fp as u64).wrapping_add(50432), iota(0), 384), [(v20 as u64); 8], &v0, 384);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(50432), &v0, 384);
	v24 = fla((fp as u64).wrapping_add(38448), 384);
	stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 384)) as *mut u8);
	v26 = fla((fp as u64).wrapping_add(38424), 384);
	stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 384)) as *mut u8);
	v29 = fla((fp as u64).wrapping_add(38408), 384);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 384)) as *mut u8);
	v31 = fla((fp as u64).wrapping_add(62976), 384);
	cpyb((fp as u64).wrapping_add(62976), (fp as u64).wrapping_add(38144), &v0, 384);
	v33 = fla((fp as u64).wrapping_add(18688), 384);
	cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(62976), &v0, 384);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18688), &v0, 384);
	v36 = iefd9649b1efbedb3(cx, fp.wrapping_add(31744), v0, v6);
	return v36;
}

/// `wv_adder`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i44decd0d13fb46a4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32_o(add64(a0, splat64(520u64 as u64)), v1);
			v24 = lda_u32_o(add64(a0, cat_w(add_r(v19, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v1);
			v28 = lda_u32_o(add64(a0, cat_w(add_r(v24, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			(v34, v35, v36, v37) = (v1, 0u32, splat(v9 as u32), v5);
			'l3: loop {
				'b9: {
					v38 = any(&v34);
					if v38 {
						v46 = cle_r(splat(v35 as u32), v28);
						v47 = and_r(v34, v46);
						v48 = any(&v47);
						if v48 {
							v51 = ic9ddc5ce83cd30f5(cx, fp.wrapping_add(2048), v47, a0, a1, splat(v35 as u32));
							v55 = lda_u32(add64(a0, cat_w(add_r(v51, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
							v57 = ceq_r(v55, a2);
							v58 = and_r(v47, v57);
							v59 = bsl_r(v58, v51, v36);
							v60 = orr_r(v37, v58);
							v61 = bic_r(v47, v60);
							v62 = any(&v61);
							if v62 {
								v65 = v35.wrapping_add(1u32);
								(v34, v35, v36, v37) = (v61, v65, v59, v60);
								continue 'l3;
							} else {
								(v40, v41) = (v60, v59);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v41);
				v32 = v43;
				break 'b4;
			}
		} else {
			v30 = i9dca1ee8869ea918(cx, fp.wrapping_add(0), v1, v12, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `wv_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i44f2d3d1bb9bbddf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u64) {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v31: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v45: u64;
	let mut v51: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v84: u64;
	v1 = k;
	v16 = (fp as u64).wrapping_add(6656);
	v17 = 8u32.wrapping_mul(a2);
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v25 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v1, a0, ((v23 as u32)));
	v31 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v39 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v1, a0, ((v37 as u32)));
	v45 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v51 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v17.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v59 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v1, a0, ((v57 as u32)));
	v60 = (fp as u64).wrapping_add(26368);
	(((v60 as u64)) as *mut u64).write_unaligned(v25.wrapping_add(((v31 as u64))));
	v64 = (fp as u64).wrapping_add(26376);
	(((v64 as u64)) as *mut u64).write_unaligned(v39.wrapping_add(((v45 as u64))));
	v68 = (fp as u64).wrapping_add(26384);
	(((v68 as u64)) as *mut u64).write_unaligned(v59);
	v70 = (fp as u64).wrapping_add(26392);
	(((v70 as u64)) as *mut u64).write_unaligned(a3);
	v72 = (fp as u64).wrapping_add(26400);
	(((v72 as u64)) as *mut u64).write_unaligned(0u64);
	v74 = (((v64 as u64)) as *const u64).read_unaligned();
	i6856429e75c943fa(cx, fp.wrapping_add(38400), v1, v74, v51, v60.wrapping_add(40u64));
	v77 = (fp as u64).wrapping_add(32256);
	core::ptr::copy((v60 as u64) as *const u8, (v77 as u64) as *mut u8, 184);
	v79 = (fp as u64).wrapping_add(12544);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 184);
	core::ptr::copy((v79 as u64) as *const u8, (v16 as u64) as *mut u8, 184);
	v82 = (fp as u64).wrapping_add(6688);
	(((v82 as u64)) as *mut u64).write_unaligned(a4);
	v84 = (fp as u64).wrapping_add(18432);
	core::ptr::copy((v16 as u64) as *const u8, (v84 as u64) as *mut u8, 184);
	return ;
}

/// `sk_few_add`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i454b72c6baeefa7e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: i64) -> R<2> {
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u64;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: i64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: u64;
	let mut v44: i64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: u64;
	let mut v70: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v72: R<2>;
	let mut v56: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v59: u64;
	let mut v60: u64;
	'b4: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v17 = a0.wrapping_add(16u64);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v18)) {
			(v21, v22, v23, v24) = (v5, 0u32, splat(if v15 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				'b9: {
					v25 = a0.wrapping_add(1360u64);
					v28 = v25.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
					v30 = (((base_on(&v21, (v28.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v32 = eq64(splat64(v30 as u64), a1);
					v33 = and_r(v21, v32);
					v34 = any(&v33);
					if v34 {
						v43 = v28.wrapping_add(8u64);
						v44 = (((v43 as u64)) as *const i64).read_unaligned();
						(((v43 as u64)) as *mut i64).write_unaligned(v44.wrapping_add(a2));
						v47 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v23);
						v48 = orr_r(v24, v33);
						(v51, v52) = (v48, v47);
						break 'b9;
					} else {
						(v51, v52) = (v24, v23);
						break 'b9;
					}
				}
				v53 = bic_r(v21, v51);
				v54 = any(&v53);
				if v54 {
					v56 = v22.wrapping_add(1u32);
					if v54 {
						v59 = (v56 as u64);
						v60 = (((v17 as u64)) as *const u64).read_unaligned();
						if ((v59 < v60)) {
							(v21, v22, v23, v24) = (v53, v56, v52, v51);
							continue 'l3;
						} else {
							(v36, v37) = (v51, v52);
							break 'b4;
						}
					} else {
						(v36, v37) = (v51, v52);
						break 'b4;
					}
				} else {
					(v36, v37) = (v51, v52);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v10, splat(if v15 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v38 = bic_r(v5, v36);
		v39 = any(&v38);
		if v39 {
			v66 = (((v17 as u64)) as *const u64).read_unaligned();
			if ((v66 == 64u64)) {
				v72 = bsl_r(v38, splat(if false { u32::MAX } else { 0 }), v37);
				v70 = v72;
				break 'b12;
			} else {
				if v39 {
					v75 = a0.wrapping_add(1360u64);
					v76 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v76 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v38)] as i64));
					v82 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v82 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
					v88 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v17 as u64)) as *mut u64).write_unaligned(v88.wrapping_add(1u64));
					v91 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
					v70 = v91;
					break 'b12;
				} else {
					v70 = v37;
					break 'b12;
				}
			}
		} else {
			v70 = v37;
			break 'b12;
		}
	}
	return v70;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4566a06d144492f1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = i3ed710aafa5ff649(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	ie5f0a6a442c06732(cx, fp.wrapping_add(9728), v0, a0, v5);
	v8 = fla((fp as u64).wrapping_add(18432), 80);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 80);
	v10 = i1020574035d2dcf3(cx, fp.wrapping_add(9728), v0, v6, a2, splat(a3 as u32));
	return v10;
}

