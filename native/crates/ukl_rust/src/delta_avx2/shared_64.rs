//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `house_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id357954c1fc3f83c(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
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
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = if4b5d0c3882698eb(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id360ee0b8b092c13(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i34338321aa247f55(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v29 = lda_u32_o(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i0dcd07ff60e89697(cx, fp.wrapping_add(0), v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id386c06b0d4bb2a4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = i6c8307ce4e80357b(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = i80d60ece612cdf63(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(5120), v4, a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = i83684cea681b04b9(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}

/// `wv_value`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3dd4aa0ac564b80(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v37: u64;
	let mut v38: R<1>;
	let mut v40: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v73: u32;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	'b5: {
		v1 = k;
		v17 = and_r(a5, splat(255u32 as u32));
		v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v21 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v23 = ceq_r(v19, splat(255u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = ceq_r(v19, splat(253u32 as u32));
				v30 = and_r(v25, v29);
				v31 = any(&v30);
				if v31 {
					v37 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
					v38 = add_r(splat(4u32 as u32), v17);
					v40 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v40 as u32), a4), v38)));
					v47 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v30, v44), 1);
					v49 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v47));
					v52 = ldg_u64_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v30, v49), 1);
					v54 = bsl_w(v30, v52, a2);
					v55 = orr_r(v24, v30);
					(v58, v59) = (v55, v54);
					break 'b6;
				} else {
					(v58, v59) = (v24, a2);
					break 'b6;
				}
			}
			v60 = bic_r(v25, v58);
			v61 = any(&v60);
			if v61 {
				'b11: {
					v63 = ceq_r(v19, splat(6u32 as u32));
					v66 = orr_r(v63, ceq_r(v17, splat(255u32 as u32)));
					v67 = bic_r(v60, v66);
					v68 = any(&v67);
					if v68 {
						v71 = add_r(splat(4u32 as u32), v17);
						v73 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v77 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v73 as u32), a4), v71)));
						v80 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v67, v77), 1);
						v81 = bsl_r(v67, v80, splat(0u32 as u32));
						v84 = v81;
						break 'b11;
					} else {
						v84 = splat(0u32 as u32);
						break 'b11;
					}
				}
				v85 = i13bc9630a86f59f2(cx, fp.wrapping_add(3072), v60, a0, a1, a2, v19, v84, v21);
				v86 = bsl_w(v60, v85, v59);
				v34 = v86;
				break 'b5;
			} else {
				v34 = v59;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `ch_fn_swap`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3eff4a69d750568(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v22 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v26 = v22;
			break 'b3;
		} else {
			v24 = ibb4e6431c4e61a5c(cx, fp.wrapping_add(0), v0, v8, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `text_ok`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id40009fb16e7a43e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v8 = 0u32;
	v9 = false;
	v10 = fla((fp as u64).wrapping_add(768), 4);
	v12 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v2);
	{ let v: R<1> = v12; for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(768)) as *mut u32).add(8 * r), v.0[r], v2.0[r]); } }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((fp as u64).wrapping_add(1024), 4);
				v25 = i8cb1124d2f4c45da(cx, fp.wrapping_add(2048), v15, a0, v10, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4078b907252201d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned((l64(a3)[last(&v0)] as i64));
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(a3)))[last(&v0)] as i32));
		return ;
	}
}

/// `keys_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id40927658ef869ba(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: bool;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v38: R<1>;
	let mut v35: u32;
	let mut v39: bool;
	let mut v43: R<1>;
	let mut v47: bool;
	let mut v110: bool;
	let mut v44: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v60: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v102: u32;
	let mut v61: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v63: R<1>;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v99: u32;
	let mut v127: u32;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v132: R<2>;
	let mut v166: u32;
	let mut v158: u32;
	let mut v171: u32;
	let mut v214: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v218: u32;
	let mut v223: R<2>;
	let mut v224: R<1>;
	let mut v226: u32;
	let mut v206: u32;
	let mut v220: u32;
	let mut v221: bool;
	let mut v260: u32;
	let mut v237: u32;
	let mut v238: bool;
	let mut v241: bool;
	let mut v263: R<2>;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v250: u32;
	'b4: {
		v4 = k;
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v21 = fla((fp as u64).wrapping_add(6912), 216);
		stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
		v24 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (0u32 < v26);
		if v27 {
			(v29, v30) = (0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v35 = (((v20.wrapping_add(((64u32.wrapping_add(v29.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 != 8u32)) {
						v43 = v30;
						break 'b9;
					} else {
						v47 = any(&v4);
						if v47 {
							v49 = add64(v21, splat64(56u64 as u64));
							v50 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
							v54 = i187881cd80cec5c6(cx, fp.wrapping_add(23040), v4, splat64(v20 as u64), v29, add64(v49, mul64(cat_w(v50, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
							v55 = ceq_r(v54, splat(v24 as u32));
							(v58, v59, v60) = (v4, 0u32, v55);
							'l16: loop {
								'b28: {
									v61 = any(&v58);
									if v61 {
										v82 = and_r(clt_r(splat(v59 as u32), v54), v60);
										v83 = and_r(v58, v82);
										v84 = any(&v83);
										if v84 {
											v87 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
											v90 = add64(v49, mul64(cat_w(v87, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
											v94 = lda_u32(add64(v90, splat64((((v59 as u64)).wrapping_mul(4u64)) as u64)), v83);
											v96 = bsl_r(v83, ceq_r(v94, splat(v59 as u32)), v60);
											if v84 {
												v99 = v59.wrapping_add(1u32);
												(v58, v59, v60) = (v83, v99, v96);
												continue 'l16;
											} else {
												v63 = v96;
												break 'b28;
											}
										} else {
											v63 = v60;
											break 'b28;
										}
									} else {
										v63 = v60;
										break 'b28;
									}
								}
								v64 = orr_r(v30, v63);
								v65 = add64(v21, splat64(36u64 as u64));
								v66 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v65, mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4, splat(8u32 as u32));
								v71 = add64(v21, splat64(16u64 as u64));
								v72 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								stj_u32(v4, add_r(v72, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
								sta_u32(add64(v71, mul64(cat_w(v72, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4, v54);
								v43 = v64;
								break 'b9;
							}
						} else {
							v43 = v30;
							break 'b9;
						}
					}
				}
				v44 = any(&v4);
				if v44 {
					v102 = v29.wrapping_add(1u32);
					if v44 {
						if ((v102 < v26)) {
							(v29, v30) = (v102, v43);
							continue 'l3;
						} else {
							v38 = v43;
							break 'b4;
						}
					} else {
						v38 = v43;
						break 'b4;
					}
				} else {
					v38 = v43;
					break 'b4;
				}
			}
		} else {
			v38 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	v39 = any(&v4);
	if v39 {
		'b17: {
			v110 = (v24 <= 8u32);
			if v110 {
				v113 = ceq_r(v38, R([vdupq_n_u32(0); 1]));
				v116 = v113;
				break 'b17;
			} else {
				v116 = splat(if v110 { u32::MAX } else { 0 });
				break 'b17;
			}
		}
		'b31: {
			v117 = v116;
			v118 = and_r(v4, v117);
			v119 = any(&v118);
			if v119 {
				'b36: {
					if v119 {
						if ((0u32 < v24)) {
							v127 = 0u32;
							'l39: loop {
								v128 = add64(v21, splat64(56u64 as u64));
								v129 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v132 = add64(v128, mul64(cat_w(v129, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								sta_u32(add64(v132, splat64((((v127 as u64)).wrapping_mul(4u64)) as u64)), v118, splat(v127 as u32));
								if v119 {
									v158 = v127.wrapping_add(1u32);
									if v119 {
										if ((v158 < v24)) {
											v127 = v158;
											continue 'l39;
										} else {
											break 'b36;
										}
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							}
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				}
				v138 = add64(v21, splat64(36u64 as u64));
				v139 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
				sta_u32_o(add64(v138, mul64(cat_w(v139, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v118, splat(8u32 as u32));
				v144 = add64(v21, splat64(16u64 as u64));
				v145 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
				stj_u32(v118, add_r(v145, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
				sta_u32_o(add64(v144, mul64(cat_w(v145, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v118, splat(v24 as u32));
				break 'b31;
			} else {
				break 'b31;
			}
		}
		'b42: {
			v123 = fla((fp as u64).wrapping_add(6916), 216);
			v124 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
			stj_u32(v4, v124, |j| (((fp as u64).wrapping_add(6916)).wrapping_add(j as u64 * 216)) as *mut u8);
			if v39 {
				if v27 {
					v166 = 0u32;
					'l45: loop {
						'b56: {
							v171 = (((v20.wrapping_add(((64u32.wrapping_add(v166.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v171 & 1u32)) == 0u32)) {
								break 'b56;
							} else {
								if v39 {
									v183 = add64(v21, splat64(36u64 as u64));
									v184 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
									sta_u32(add64(v183, mul64(cat_w(v184, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4, splat(v171 as u32));
									v189 = add64(v21, splat64(16u64 as u64));
									v190 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
									v193 = add64(v189, mul64(cat_w(v190, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v194 = add64(v21, splat64(56u64 as u64));
									v195 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
									v199 = i187881cd80cec5c6(cx, fp.wrapping_add(23040), v4, splat64(v20 as u64), v166, add64(v194, mul64(cat_w(v195, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
									sta_u32(v193, v4, v199);
									v201 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
									stj_u32(v4, add_r(v201, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
									break 'b56;
								} else {
									break 'b56;
								}
							}
						}
						if v39 {
							v206 = v166.wrapping_add(1u32);
							if v39 {
								if ((v206 < v26)) {
									v166 = v206;
									continue 'l45;
								} else {
									break 'b42;
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
				} else {
					break 'b42;
				}
			} else {
				break 'b42;
			}
		}
		if v39 {
			'b61: {
				v214 = fla((fp as u64).wrapping_add(6924), 216);
				stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(6924)).wrapping_add(j as u64 * 216)) as *mut u8);
				if v39 {
					if v27 {
						v218 = 0u32;
						'l64: loop {
							'b74: {
								v220 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v221 = (v220 != 0u32);
								if v221 {
									v237 = (((v20.wrapping_add(((64u32.wrapping_add(v218.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v238 = (v237 == 32u32);
									v241 = v238;
									break 'b74;
								} else {
									v241 = v221;
									break 'b74;
								}
							}
							'b77: {
								if v241 {
									v245 = 1u32;
									break 'b77;
								} else {
									v245 = 0u32;
									break 'b77;
								}
							}
							v246 = ld_u32(((fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
							stj_u32(v4, add_r(v246, splat(v245 as u32)), |j| (((fp as u64).wrapping_add(6924)).wrapping_add(j as u64 * 216)) as *mut u8);
							if v39 {
								v250 = v218.wrapping_add(1u32);
								if v39 {
									if ((v250 < v26)) {
										v218 = v250;
										continue 'l64;
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							} else {
								break 'b61;
							}
						}
					} else {
						break 'b61;
					}
				} else {
					break 'b61;
				}
			}
			'b71: {
				v223 = fla((fp as u64).wrapping_add(6920), 216);
				v224 = ld_u32(((fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
				v226 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v226 == 3u32)) {
					v260 = v24;
					break 'b71;
				} else {
					v260 = 0u32;
					break 'b71;
				}
			}
			stj_u32(v4, add_r(v224, splat(v260 as u32)), |j| (((fp as u64).wrapping_add(6920)).wrapping_add(j as u64 * 216)) as *mut u8);
			v263 = fla((fp as u64).wrapping_add(15872), 216);
			cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(6912), &v4, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `ch_item_reads`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4500dfbe5c13ec8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v18: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: bool;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v43: u32;
	let mut v48: R<1>;
	let mut v56: u32;
	let mut v61: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v67: u32;
	let mut v71: u32;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: u32;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v23 = (((a0.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v28.wrapping_add(48u32);
		v33 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v33)) {
			(v36, v37, v38, v39) = (v29, v14, 0u32, v18);
			'l3: loop {
				'b10: {
					'b9: {
						v43 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v43 == a3)) {
							v56 = (((a0.wrapping_add(((v36.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v56 & 255u32)) == 255u32)) {
								v61 = orr_r(v37, v3);
								(v73, v74, v75) = (v61, v36, true);
								break 'b10;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v67 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v71 = v36.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v67))));
					(v73, v74, v75) = (v37, v71, v39);
					break 'b10;
				}
				v76 = bic_r(v3, v73);
				v77 = any(&v76);
				if v77 {
					v79 = v38.wrapping_add(1u32);
					if v77 {
						if ((v79 < v33)) {
							(v36, v37, v38, v39) = (v74, v73, v79, v75);
							continue 'l3;
						} else {
							(v46, v47) = (v73, v75);
							break 'b4;
						}
					} else {
						(v46, v47) = (v73, v75);
						break 'b4;
					}
				} else {
					(v46, v47) = (v73, v75);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v14, v18);
			break 'b4;
		}
	}
	v48 = bic_r(v3, v46);
	return (if any(&v48) { false } else { v47 });
}

/// `sk_register`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id477045bfe6b41d1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v14: u8;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: u8;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v31, v32);
						continue 'l1;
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
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4b050c31e96cbcc(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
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
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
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
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5184c31f1372e63(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v57: u32;
	let mut v55: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		ic8dff97a8b583b75(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v15 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(32768), v2, v23, v19);
		v26 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28928);
		i336bede90e51d071(cx, fp.wrapping_add(32768), v2, v33, v12, v38);
		v41 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v55 = v46.wrapping_mul(v44).wrapping_mul(6u32);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id55077e26343e041(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: bool, a5: R<2>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v207: u64;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v143: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v200: R<1>;
	let mut v204: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	'b5: {
		v3 = k;
		v24 = (l64(a0)[first(&v3) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v3, v26);
		v28 = (l64(a5)[first(&v3) & 7] as u64);
		v30 = eq64(a5, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			v35 = add64(a0, splat64(200u64 as u64));
			v36 = fla((fp as u64).wrapping_add(13824), 56);
			cpy(at((fp as u64).wrapping_add(13824), iota(0), 56), l64(v35), &v3, 56);
			v38 = fla((fp as u64).wrapping_add(13876), 56);
			v39 = ld_u32(((fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
			v40 = ceq_r(v39, splat(2u32 as u32));
			v41 = v40;
			v42 = and_r(v3, v41);
			v43 = fla((fp as u64).wrapping_add(13868), 56);
			v44 = ld_u32(((fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
			v46 = and_r(v40, ceq_r(v44, splat(1u32 as u32)));
			v47 = v46;
			v48 = and_r(v3, v47);
			v49 = fla((fp as u64).wrapping_add(13864), 56);
			v50 = ld_u32(((fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
			v53 = and_r(v46, cne_r(v50, splat(0u32 as u32)));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				v62 = fla((fp as u64).wrapping_add(10752), 4);
				v207 = (fp as u64).wrapping_add(10752);
				{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v55, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v64 = i0c69846b9d790282(cx, fp.wrapping_add(13824), v55, a0, a1, a2, a3, v207);
				v66 = ceq_r(v64, splat(4294967295u32 as u32));
				v67 = and_r(v55, v66);
				v68 = orr_r(v54, v67);
				v69 = bic_r(v55, v68);
				v70 = any(&v69);
				if v70 {
					v74 = lda_u64(add64(a0, splat64(216u64 as u64)), v69);
					v75 = fla((fp as u64).wrapping_add(19456), 56);
					cpy(at((fp as u64).wrapping_add(19456), iota(0), 56), l64(v35), &v69, 56);
					v77 = ld_u64(((fp as u64).wrapping_add(19456)) as *const u8, iota(0), 56);
					v78 = fla((fp as u64).wrapping_add(19488), 56);
					v79 = ld_u32(((fp as u64).wrapping_add(19488)) as *const u8, iota(0), 56);
					v84 = lda_u32_o(add64(v77, mul64(cat_w(add_r(v79, a3), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v69);
					v85 = idc409084c52b5dc6(cx, fp.wrapping_add(22016), v69, a0, v84);
					v87 = lda_u32(add64(v85, splat64(344u64 as u64)), v69);
					v88 = sub_r(v87, splat(1u32 as u32));
					v89 = i7078b09201ec8cd3(cx, fp.wrapping_add(13824), v69, a0);
					v92 = lda_u32_o(add64(v74, cat_w(v64, R([vdupq_n_u32(0); 1]))), v69);
					(v95, v96, v97, v98, v99) = (v69, v92, v68, a7, a7);
					'l8: loop {
						'b13: {
							v100 = any(&v95);
							if v100 {
								v109 = cne_r(v96, splat(0u32 as u32));
								v110 = and_r(v95, v109);
								v111 = any(&v110);
								if v111 {
									'b18: {
										v114 = sub_r(v96, splat(1u32 as u32));
										v115 = i7564f7eb047846e6(cx, fp.wrapping_add(13824), v110, a0, a1, a2, v85, v114);
										v116 = v115;
										v117 = and_r(v110, v116);
										v118 = any(&v117);
										if v118 {
											v122 = ne64(v89, splat64(0u64 as u64));
											v123 = and_r(v117, v122);
											v124 = any(&v123);
											if v124 {
												{ let a = l64(add64(v89, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v123); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
												break 'b18;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									}
									'b23: {
										v128 = lda_u64(add64(v85, splat64(600u64 as u64)), v110);
										v129 = mul_r(splat(4u32 as u32), v114);
										v134 = lda_u32(add64(v85, add64(v128, cat_w(v129, R([vdupq_n_u32(0); 1])))), v110);
										v136 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v134.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v137 = and_r(v110, v136);
										v138 = bic_r(v110, v137);
										v139 = bic_r(v138, v97);
										v140 = any(&v139);
										if v140 {
											'b24: {
												cpy(at((fp as u64).wrapping_add(13824), iota(0), 56), l64(v35), &v139, 56);
												v147 = ld_u32(((fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
												v148 = ceq_r(v147, splat(4u32 as u32));
												v149 = v148;
												v150 = and_r(v139, v149);
												v151 = ld_u32(((fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
												v153 = and_r(v148, ceq_r(v151, splat(1u32 as u32)));
												v154 = v153;
												v155 = and_r(v139, v154);
												v156 = any(&v155);
												if v156 {
													v165 = ic3769cb257134eb6(cx, fp.wrapping_add(13824), v155, v85, v114, v88);
													v167 = lda_u32(add64(a0, splat64(248u64 as u64)), v155);
													v170 = bsl_r(v155, lt64s(cat_w(v167, R([vdupq_n_u32(0); 1])), v165), v153);
													v173 = v170;
													break 'b24;
												} else {
													v173 = v153;
													break 'b24;
												}
											}
											v174 = v173;
											v175 = and_r(v139, v174);
											v176 = orr_r(v137, v175);
											v177 = bic_r(v139, v176);
											v178 = bic_r(v177, v97);
											v179 = any(&v178);
											if v179 {
												v181 = i5231f6502814951f(cx, fp.wrapping_add(13824), v178, a0, a1, a2, v85, v114);
												v183 = ceq_r(v181, R([vdupq_n_u32(0); 1]));
												v184 = and_r(v178, v183);
												v185 = orr_r(v176, v184);
												v186 = bic_r(v178, v185);
												v187 = bic_r(v186, v97);
												v188 = any(&v187);
												if v188 {
													v192 = id09d285dfbe573e3(cx, fp.wrapping_add(13824), v187, a0, a1, a2, orr_r(v114, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a5, a6, v98);
													v193 = bsl_r(v187, v192, v98);
													if a4 {
														v196 = bsl_r(v187, v192, v99);
														v197 = orr_r(v97, v187);
														(v159, v160, v161) = (v197, v193, v196);
														break 'b23;
													} else {
														(v159, v160, v161) = (v97, v193, v99);
														break 'b23;
													}
												} else {
													(v159, v160, v161) = (v97, v98, v99);
													break 'b23;
												}
											} else {
												(v159, v160, v161) = (v97, v98, v99);
												break 'b23;
											}
										} else {
											(v159, v160, v161) = (v97, v98, v99);
											break 'b23;
										}
									}
									v162 = bic_r(v110, v159);
									v163 = any(&v162);
									if v163 {
										v200 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r))));
										v204 = lda_u32(add64(v74, cat_w(add_r(v200, v129), R([vdupq_n_u32(0); 1]))), v162);
										(v95, v96, v97, v98, v99) = (v162, v204, v159, v160, v161);
										continue 'l8;
									} else {
										(v102, v103, v104) = (v159, v160, v161);
										break 'b13;
									}
								} else {
									(v102, v103, v104) = (v97, v98, v99);
									break 'b13;
								}
							} else {
								(v102, v103, v104) = (v97, v98, v99);
								break 'b13;
							}
						}
						v105 = bic_r(v69, v102);
						v106 = bsl_r(v105, v103, v104);
						v60 = v106;
						break 'b5;
					}
				} else {
					v60 = a7;
					break 'b5;
				}
			} else {
				v60 = a7;
				break 'b5;
			}
		} else {
			v58 = i4308f420314f7596(cx, fp.wrapping_add(0), v3, v24, a1, a2, a3, a4, v28, a6, a7);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `enc_slope`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id55690ce7e667e7d(cx: &Cx, fp: *mut u8, k: R<1>, a0: i64, a1: i64, a2: u32) -> i64 {
	let mut v6: R<1>;
	let mut v55: i64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: i64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v59: u32;
	let mut v62: i64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v72: i64;
	let mut v73: bool;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: i64;
	let mut v85: u64;
	let mut v86: i64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v98: i64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: u64;
	let mut v111: u64;
	let mut v109: u64;
	let mut v112: i64;
	let mut v114: i64;
	let mut v119: i64;
	let mut v116: u64;
	let mut v117: i64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v126: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v150: i64;
	let mut v152: i64;
	'b3: {
		v6 = k;
		if ((a2 < 2u32)) {
			v55 = (0i64 as i64);
			break 'b3;
		} else {
			'b6: {
				v19 = (fp as u64).wrapping_add(768);
				v20 = (fp as u64).wrapping_add(7424);
				(((v20 as u64)) as *mut u64).write_unaligned(((a1 as u64)));
				v23 = (fp as u64).wrapping_add(7432);
				(((v23 as u64)) as *mut i64).write_unaligned(a1.wrapping_shr((63i64 as i64) as u32));
				v26 = (fp as u64).wrapping_add(8192);
				core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 16);
				v28 = (fp as u64).wrapping_add(1792);
				core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 16);
				(((v20 as u64)) as *mut u64).write_unaligned(((a0 as u64)));
				(((v23 as u64)) as *mut i64).write_unaligned(a0.wrapping_shr((63i64 as i64) as u32));
				core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 16);
				v35 = (fp as u64).wrapping_add(2304);
				core::ptr::copy((v20 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
				v37 = (fp as u64).wrapping_add(7168);
				core::ptr::copy((v28 as u64) as *const u8, (v37 as u64) as *mut u8, 16);
				v39 = (fp as u64).wrapping_add(7680);
				core::ptr::copy((v35 as u64) as *const u8, (v39 as u64) as *mut u8, 16);
				v41 = (((v37 as u64)) as *const u64).read_unaligned();
				v42 = (((v39 as u64)) as *const u64).read_unaligned();
				v43 = v41.wrapping_sub(v42);
				v44 = (fp as u64).wrapping_add(7176);
				v45 = (((v44 as u64)) as *const i64).read_unaligned();
				v46 = (v45 as u64);
				v47 = (fp as u64).wrapping_add(7688);
				v48 = (((v47 as u64)) as *const i64).read_unaligned();
				v50 = v46.wrapping_sub(((v48 as u64)));
				v51 = (((v37 as u64)) as *const u64).read_unaligned();
				v52 = (((v39 as u64)) as *const u64).read_unaligned();
				if ((v51 < v52)) {
					v59 = 1u32;
					break 'b6;
				} else {
					v59 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v62 = (v50.wrapping_sub(((v59 as u64))) as i64);
				v63 = (fp as u64).wrapping_add(8704);
				v64 = v63.wrapping_add(0u64);
				(((v64 as u64)) as *mut u64).write_unaligned(v43);
				v66 = v63.wrapping_add(8u64);
				(((v66 as u64)) as *mut i64).write_unaligned(v62);
				v68 = (fp as u64).wrapping_add(1280);
				core::ptr::copy((v63 as u64) as *const u8, (v68 as u64) as *mut u8, 16);
				core::ptr::copy((v63 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
				v72 = (((v68.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				v73 = (v72 < (0i64 as i64));
				(((v20 as u64)) as *mut u64).write_unaligned(0u64);
				(((v23 as u64)) as *mut i64).write_unaligned((0i64 as i64));
				core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 16);
				v77 = (fp as u64).wrapping_add(4096);
				core::ptr::copy((v20 as u64) as *const u8, (v37 as u64) as *mut u8, 16);
				core::ptr::copy((v19 as u64) as *const u8, (v39 as u64) as *mut u8, 16);
				v81 = (((v37 as u64)) as *const u64).read_unaligned();
				v82 = (((v39 as u64)) as *const u64).read_unaligned();
				v83 = v81.wrapping_sub(v82);
				v84 = (((v44 as u64)) as *const i64).read_unaligned();
				v85 = (v84 as u64);
				v86 = (((v47 as u64)) as *const i64).read_unaligned();
				v88 = v85.wrapping_sub(((v86 as u64)));
				v89 = (((v37 as u64)) as *const u64).read_unaligned();
				v90 = (((v39 as u64)) as *const u64).read_unaligned();
				if ((v89 < v90)) {
					v95 = 1u32;
					break 'b9;
				} else {
					v95 = 0u32;
					break 'b9;
				}
			}
			'b12: {
				v98 = (v88.wrapping_sub(((v95 as u64))) as i64);
				(((v64 as u64)) as *mut u64).write_unaligned(v83);
				(((v66 as u64)) as *mut i64).write_unaligned(v98);
				v101 = (fp as u64).wrapping_add(3584);
				core::ptr::copy((v63 as u64) as *const u8, (v20 as u64) as *mut u8, 16);
				v104 = (fp as u64).wrapping_add(7936);
				core::ptr::copy((v19 as u64) as *const u8, (v104 as u64) as *mut u8, 16);
				if v73 {
					v107 = (((v20 as u64)) as *const u64).read_unaligned();
					v111 = v107;
					break 'b12;
				} else {
					v109 = (((v104 as u64)) as *const u64).read_unaligned();
					v111 = v109;
					break 'b12;
				}
			}
			'b15: {
				v112 = (v111 as i64);
				if v73 {
					v114 = (((v23 as u64)) as *const i64).read_unaligned();
					v119 = v114;
					break 'b15;
				} else {
					v116 = (fp as u64).wrapping_add(7944);
					v117 = (((v116 as u64)) as *const i64).read_unaligned();
					v119 = v117;
					break 'b15;
				}
			}
			v120 = (fp as u64).wrapping_add(9216);
			v121 = (v112 as u64);
			(((v120.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v121);
			(((v120.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v119);
			v126 = (fp as u64).wrapping_add(3072);
			core::ptr::copy((v120 as u64) as *const u8, (v126 as u64) as *mut u8, 16);
			core::ptr::copy((v120 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
			v130 = (((v126.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v132 = (a2.wrapping_sub(1u32) as u64);
			v133 = v130.wrapping_shl(16u64 as u32);
			v136 = v130.wrapping_shr(48u64 as u32).checked_rem(v132).unwrap_or(0).wrapping_shl(32u64 as u32);
			v138 = (v136 | v133.wrapping_shr(32u64 as u32));
			v139 = v138.checked_div(v132).unwrap_or(0);
			v141 = v138.checked_rem(v132).unwrap_or(0).wrapping_shl(32u64 as u32);
			v144 = (v141 | ((v133 & ((4294967295u32 as u64)))));
			v145 = v139.wrapping_shl(32u64 as u32);
			v147 = (v145 | v144.checked_div(v132).unwrap_or(0));
			if v73 {
				v150 = (0u64.wrapping_sub(v147) as i64);
				v55 = v150;
				break 'b3;
			} else {
				v152 = (v147 as i64);
				v55 = v152;
				break 'b3;
			}
		}
	}
	return v55;
}

/// `plan_order_patterns_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5622a9c477ba0ef(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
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
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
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
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `ord_a1`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id58629eed57782b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v25: R<1>;
	let mut v19: u32;
	let mut v21: R<1>;
	let mut v26: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v28: R<1>;
	let mut v48: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v51: u64;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, 64u64, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(splat64(v24 as u64), cat_w(v17, R([vdupq_n_u32(0); 1])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v51 = v24.wrapping_mul(16u64);
								(v23, v24, v25) = (v43, v51, v48);
								continue 'l3;
							} else {
								v28 = v48;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				v31 = ceq_r(and_r(v28, splat(1)), splat(0u32 as u32));
				v32 = and_r(v2, v31);
				v33 = bic_r(v2, v31);
				v35 = lda_u32(add64(a0, splat64(132u64 as u64)), v32);
				v37 = lda_u32(add64(a0, splat64(120u64 as u64)), v33);
				v38 = bsl_r(v33, v37, v35);
				v21 = v38;
				break 'b4;
			}
		} else {
			v19 = ia1ff5dfee310e278(cx, fp.wrapping_add(0), v2, v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

/// `rr_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5f183d789cc9fac(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = idf346ca9adf335c3(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i5ecbf4afd31ac423(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5f6239bb90403cb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: u32, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v39: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v54: u32;
	'b5: {
		v4 = k;
		v14 = (l64(a2)[first(&v4) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			'b7: {
				if ((0u32 < a1)) {
					(v26, v27) = (0u32, splat64(0u64 as u64));
					'l6: loop {
						v31 = lda_u32(add64(a2, splat64((((v26 as u64)).wrapping_mul(4u64)) as u64)), v4);
						v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
						v34 = (16u32.wrapping_mul(v26) as u64);
						v36 = orr_r(v27, shl64(v32, (v34 as u32) % 64));
						v37 = any(&v4);
						if v37 {
							v54 = v26.wrapping_add(1u32);
							if v37 {
								if ((v54 < a1)) {
									(v26, v27) = (v54, v36);
									continue 'l6;
								} else {
									v39 = v36;
									break 'b7;
								}
							} else {
								v39 = v36;
								break 'b7;
							}
						} else {
							v39 = v36;
							break 'b7;
						}
					}
				} else {
					v39 = splat64(0u64 as u64);
					break 'b7;
				}
			}
			v40 = cat_w(a0, R([vdupq_n_u32(0); 1]));
			v44 = mul64(eor_r(v40, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
			v46 = eor_r(v44, mul64(v39, splat64(14029467366897019727u64 as u64)));
			v50 = lo::<1, 2>(shr64(eor_r(v46, shr64(v46, (29u64 as u32) % 64)), (32u64 as u32) % 64));
			v24 = v50;
			break 'b5;
		} else {
			v22 = i73e4cf5adc7a590f(cx, fp.wrapping_add(0), v4, a0, a1, v14);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `phase_digests`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id62806e293a3e538(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v1: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v98: R<2>;
	let mut v100: R<1>;
	v1 = k;
	v19 = lda_u64(a1, v1);
	v21 = lda_u32_o(add64(v19, splat64(0u64 as u64)), v1);
	(v23, v24) = (0u32, splat64(0u64 as u64));
	'l1: loop {
		'b4: {
			v27 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v23) as u32), a4);
			v29 = clt_r(add_r(splat(v23 as u32), a4), splat(64u32 as u32));
			v32 = and_r(v29, clt_r(v27, v21));
			v33 = and_r(v1, v32);
			v34 = any(&v33);
			if v34 {
				v41 = lda_u64(a1, v33);
				v43 = lda_u32(add64(a1, splat64(36u64 as u64)), v33);
				v44 = mul_r(splat(4u32 as u32), v27);
				v48 = lda_u32(add64(v41, cat_w(add_r(v43, v44), R([vdupq_n_u32(0); 1]))), v33);
				v49 = i840aec6b37f780ce(cx, fp.wrapping_add(16384), v33, a0, v48);
				v50 = bsl_w(v33, v49, splat64(0u64 as u64));
				v51 = lda_u64(a1, v33);
				v53 = lda_u32(add64(a1, splat64(40u64 as u64)), v33);
				v57 = lda_u32(add64(v51, cat_w(add_r(v53, v44), R([vdupq_n_u32(0); 1]))), v33);
				v59 = ceq_r(v57, splat(1u32 as u32));
				v60 = bic_r(v33, v59);
				v63 = bsl_w(v33, bsl_w(v60, sub64(splat64(0u64 as u64), v50), v50), splat64(0u64 as u64));
				v66 = v63;
				break 'b4;
			} else {
				v66 = splat64(0u64 as u64);
				break 'b4;
			}
		}
		'b7: {
			v67 = fla((fp as u64).wrapping_add(15360), 4);
			i39c8aefea44b8d9d(cx, fp.wrapping_add(16384), v1, v66, a4, a5, a6);
			v69 = fla((fp as u64).wrapping_add(19456), 4);
			cpyw((fp as u64).wrapping_add(15360), (fp as u64).wrapping_add(19456), &v1, 16);
			v72 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			v74 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			if v34 {
				v76 = lda_u64(a2, v33);
				v78 = lda_u32(add64(a2, splat64(8u64 as u64)), v33);
				v82 = add64(v76, cat_w(add_r(v78, mul_r(splat(8u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
				sta_u64(v82, v33, add64(v24, v72));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		'b12: {
			v87 = add64(v24, v74);
			v88 = any(&v1);
			if v88 {
				v90 = v23.wrapping_add(a5);
				if v88 {
					if ((v90 < 64u32)) {
						(v23, v24) = (v90, v87);
						continue 'l1;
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
		v37 = ceq_r(a4, splat(0u32 as u32));
		v38 = and_r(v1, v37);
		v39 = any(&v38);
		if v39 {
			v98 = lda_u64(a2, v38);
			v100 = lda_u32(add64(a2, splat64(12u64 as u64)), v38);
			sta_u64_o(add64(v98, cat_w(add_r(v100, splat(8u32.wrapping_mul(a3) as u32)), R([vdupq_n_u32(0); 1]))), v38, v87);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_retract_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id65925ab6713d037(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i870994e0b7b7b3d6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id65bf0da763fdcca(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v0 = k;
		v11 = add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1])));
		v12 = lda_u32(v11, v0);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u32(v11, v17);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `rr_view`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6c6a46e58fde32a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v24: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v78: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u64;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u8;
	let mut v91: u32;
	let mut v93: u8;
	let mut v94: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v100: u8;
	let mut v103: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v148: u32;
	let mut v168: u8;
	let mut v169: u32;
	let mut v173: u32;
	let mut v150: u64;
	let mut v199: u32;
	let mut v154: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v207: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v137: u32;
	let mut v211: u64;
	let mut v216: u32;
	let mut v138: u64;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v226: u32;
	let mut v236: u32;
	let mut v239: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v224: u32;
	v24 = k;
	v48 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v55 = any(&v24);
			if v55 {
				v78 = v50.wrapping_add(1u32);
				if v55 {
					if ((v78 < 34u32)) {
						v50 = v78;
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
		'b29: {
			'b13: {
				v57 = a2.wrapping_add(4u64);
				v59 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v57 as u64)) as *mut u32).write_unaligned(v59);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v65 = a2.wrapping_add(92u64);
				v67 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v65 as u64)) as *mut u32).write_unaligned(v67);
				v69 = a2.wrapping_add(100u64);
				v71 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v69 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
				v75 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v75 == 1414548820u32)) {
					v106 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v106 == 927092801u32)) {
						'b17: {
							v110 = a0.wrapping_add(60u64);
							v111 = (((v110 as u64)) as *const u32).read_unaligned();
							v112 = (v111 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v115 = a2.wrapping_add(20u64);
							v117 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v115 as u64)) as *mut u32).write_unaligned(v117);
							v119 = a2.wrapping_add(24u64);
							v121 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v119 as u64)) as *mut u32).write_unaligned(v121);
							v123 = a2.wrapping_add(28u64);
							v125 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v123 as u64)) as *mut u32).write_unaligned(v125);
							v127 = a2.wrapping_add(32u64);
							v128 = (((v110 as u64)) as *const u32).read_unaligned();
							(((v127 as u64)) as *mut u32).write_unaligned(v128);
							v130 = a2.wrapping_add(36u64);
							v132 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v130 as u64)) as *mut u32).write_unaligned(v132);
							v134 = a2.wrapping_add(40u64);
							if v112 {
								v148 = 12u32;
								break 'b17;
							} else {
								v148 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v134 as u64)) as *mut u32).write_unaligned(v148);
							v150 = a2.wrapping_add(44u64);
							if v112 {
								v154 = 2863311531u32;
								break 'b25;
							} else {
								v154 = 2290649225u32;
								break 'b25;
							}
						}
						(((v150 as u64)) as *mut u32).write_unaligned(v154);
						v156 = a2.wrapping_add(96u64);
						v158 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v156 as u64)) as *mut u32).write_unaligned(v158);
						v161 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v137 = v161;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v87 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v88 = (v87 as u32);
			v90 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v91 = (v90 as u32);
			v93 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v94 = (v93 as u32);
			v96 = (v88 | v91.wrapping_shl(4u32 as u32));
			v98 = (v96 | v94.wrapping_shl(8u32 as u32));
			v100 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v103 = (v98 | (((v100 as u32)).wrapping_shl(12u32 as u32)));
			(v163, v164) = (0u32, v103);
			'l16: loop {
				'b24: {
					v168 = (((a0.wrapping_add(((32u32.wrapping_add(v163) as u64))) as u64)) as *const u8).read_unaligned();
					v169 = (v168 as u32);
					v173 = (v164 | v169.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v163)) as u32));
					if v55 {
						v199 = v163.wrapping_add(1u32);
						if v55 {
							if ((v199 < 4u32)) {
								(v163, v164) = (v199, v173);
								continue 'l16;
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
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v173);
				v179 = a2.wrapping_add(20u64);
				v181 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v179 as u64)) as *mut u32).write_unaligned(v181);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v185 = a2.wrapping_add(28u64);
				v186 = 1u32.wrapping_add(v88);
				(((v185 as u64)) as *mut u32).write_unaligned(v186);
				v188 = a2.wrapping_add(32u64);
				v189 = v186.wrapping_add(v91);
				(((v188 as u64)) as *mut u32).write_unaligned(v189);
				v191 = a2.wrapping_add(36u64);
				(((v191 as u64)) as *mut u32).write_unaligned(v189.wrapping_add(v94));
				v194 = a2.wrapping_add(40u64);
				v196 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v194 as u64)) as *mut u32).write_unaligned(v196);
				v207 = 0u32;
				'l28: loop {
					'b36: {
						v211 = a2.wrapping_add((((11u32.wrapping_add(v207) as u64)).wrapping_mul(4u64)));
						v216 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v207)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v211 as u64)) as *mut u32).write_unaligned(v216);
						if v55 {
							v226 = v207.wrapping_add(1u32);
							if v55 {
								if ((v226 < 8u32)) {
									v207 = v226;
									continue 'l28;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v219 = a2.wrapping_add(96u64);
					v221 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v219 as u64)) as *mut u32).write_unaligned(v221);
					v224 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v137 = v224;
					break 'b29;
				}
			}
		}
		'b37: {
			v138 = a2.wrapping_add(120u64);
			v141 = lt64(splat64(((v137 as u64)) as u64), a1);
			v142 = and_r(v24, v141);
			v143 = bic_r(v24, v141);
			v144 = any(&v142);
			if v144 {
				v236 = v137.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v239 = v236;
				break 'b37;
			} else {
				v239 = v48;
				break 'b37;
			}
		}
		(((v138 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v143, splat(0u32 as u32), splat(v239 as u32)))[last(&v24)] as u32));
		return ;
	}
}

/// `semi_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id757ee2dbca724d6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: bool, a3: R<1>, a4: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: R<2>;
	let mut v6: R<1>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u32;
	let mut v52: i32;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: u32;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v88: R<1>;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v102: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v127: R<1>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	'b5: {
		v0 = k;
		v175 = fla((fp as u64).wrapping_add(0), 4);
		v176 = (fp as u64).wrapping_add(0);
		v177 = a4.wrapping_sub(v176);
		v178 = add64(v175, splat64(v177 as u64));
		v6 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v19 = (fp as u64).wrapping_add(6656);
		v20 = (fp as u64).wrapping_add(9984);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v22 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v22 as u32)));
		v25 = (fp as u64).wrapping_add(9988);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (fp as u64).wrapping_add(10240);
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v32 = (fp as u64).wrapping_add(6912);
		core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 8);
		v35 = (fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v46 = (fp as u64).wrapping_add(7424);
		core::ptr::copy((v20 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v50 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v50 != 0u32)) as i32);
		v53 = (((v19 as u64)) as *const u32).read_unaligned();
		v54 = i5866c96a60c2fac4(cx, fp.wrapping_add(9728), v0, a0, splat(v53 as u32), a3);
		v55 = (fp as u64).wrapping_add(6660);
		v56 = (((v55 as u64)) as *const u32).read_unaligned();
		v57 = i5866c96a60c2fac4(cx, fp.wrapping_add(9728), v0, a0, splat(v56 as u32), a3);
		v60 = and_r(v54, ceq_r(v57, R([vdupq_n_u32(0); 1])));
		v61 = and_r(v0, v60);
		v62 = any(&v61);
		if v62 {
			'b6: {
				v64 = (((v19 as u64)) as *const u32).read_unaligned();
				{ let v = splat(v64 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v61, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
				v66 = (!a2);
				if v66 {
					v88 = splat(if v66 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v75 = (((v35 as u64)) as *const u32).read_unaligned();
					v77 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v78 = (((v19 as u64)) as *const u32).read_unaligned();
					v80 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v81 = i59dd7146e4432b86(cx, fp.wrapping_add(9728), v61, a0, splat(v78 as u32), a3, splat(v80 as u32));
					v82 = if26c78974309488c(cx, fp.wrapping_add(16896), v61, a0, v75, v77, v81);
					v86 = bsl_r(v61, cne_r(and_r(cne_r(v82, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v66 { u32::MAX } else { 0 }));
					v88 = v86;
					break 'b6;
				}
			}
			v89 = v88;
			v90 = bic_r(v61, v89);
			v91 = bsl_r(v90, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v69, v70) = (v61, v91);
			break 'b5;
		} else {
			(v69, v70) = (v6, splat(v16 as u32));
			break 'b5;
		}
	}
	'b11: {
		v71 = bic_r(v0, v69);
		v72 = any(&v71);
		if v72 {
			'b14: {
				v93 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
				v95 = and_r(v57, v93);
				v96 = and_r(v71, v95);
				v97 = any(&v96);
				if v97 {
					'b15: {
						v102 = (((v55 as u64)) as *const u32).read_unaligned();
						{ let v = splat(v102 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v96, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v104 = (!a2);
						if v104 {
							v127 = splat(if v104 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v113 = (fp as u64).wrapping_add(7172);
							v114 = (((v113 as u64)) as *const u32).read_unaligned();
							v116 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v117 = (((v55 as u64)) as *const u32).read_unaligned();
							v119 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v120 = i59dd7146e4432b86(cx, fp.wrapping_add(9728), v96, a0, splat(v117 as u32), a3, splat(v119 as u32));
							v121 = if26c78974309488c(cx, fp.wrapping_add(16896), v96, a0, v114, v116, v120);
							v125 = bsl_r(v96, cne_r(and_r(cne_r(v121, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v104 { u32::MAX } else { 0 }));
							v127 = v125;
							break 'b15;
						}
					}
					v128 = v127;
					v129 = bic_r(v96, v128);
					v131 = bsl_r(v96, bsl_r(v129, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v70);
					v132 = orr_r(v69, v96);
					(v107, v108) = (v132, v131);
					break 'b14;
				} else {
					(v107, v108) = (v69, v70);
					break 'b14;
				}
			}
			v109 = bic_r(v71, v107);
			v110 = any(&v109);
			if v110 {
				v136 = orr_r(v93, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v137 = and_r(v109, v136);
				v138 = bsl_r(v137, splat((0i64 as i32) as u32), v108);
				v139 = orr_r(v107, v137);
				v140 = bic_r(v109, v139);
				v141 = any(&v140);
				if v141 {
					v144 = (((v55 as u64)) as *const u32).read_unaligned();
					{ let v = splat(v144 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v177 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v146 = (((v55 as u64)) as *const u32).read_unaligned();
					v148 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v149 = i59dd7146e4432b86(cx, fp.wrapping_add(9728), v140, a0, splat(v146 as u32), a3, splat(v148 as u32));
					v150 = (((v35 as u64)) as *const u32).read_unaligned();
					v151 = a1.wrapping_add(44u64);
					v152 = (((v151 as u64)) as *const u32).read_unaligned();
					v153 = if26c78974309488c(cx, fp.wrapping_add(16896), v140, a0, v150, v152, v149);
					v155 = and_r(cne_r(v153, splat(4294967295u32 as u32)), splat(1));
					v156 = (fp as u64).wrapping_add(7172);
					v157 = (((v156 as u64)) as *const u32).read_unaligned();
					v158 = (((v151 as u64)) as *const u32).read_unaligned();
					v159 = if26c78974309488c(cx, fp.wrapping_add(16896), v140, a0, v157, v158, v149);
					v161 = and_r(cne_r(v159, splat(4294967295u32 as u32)), splat(1));
					v163 = ceq_r(v161, v155);
					v164 = and_r(v140, v163);
					v165 = bsl_r(v164, splat((0i64 as i32) as u32), v138);
					v166 = orr_r(v139, v164);
					v167 = bic_r(v140, v166);
					v169 = cne_r(v161, splat(v52 as u32));
					v170 = bic_r(v167, v169);
					v172 = bsl_r(v167, bsl_r(v170, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v165);
					v100 = v172;
					break 'b11;
				} else {
					v100 = v138;
					break 'b11;
				}
			} else {
				v100 = v108;
				break 'b11;
			}
		} else {
			v100 = v70;
			break 'b11;
		}
	}
	return v100;
}

/// `wave_seed_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7ab0b302a122fc1(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i26247de43f7c3ead(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7ac07b92e2cca31(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `enc_sample`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7ba16174fe82f3a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<1>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v69: i64;
	let mut v70: i64;
	let mut v71: i64;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: bool;
	let mut v79: u64;
	let mut v115: u32;
	let mut v84: u32;
	let mut v85: i64;
	let mut v86: i64;
	let mut v87: i64;
	let mut v88: u32;
	let mut v89: u64;
	let mut v106: i64;
	let mut v107: i64;
	let mut v108: i64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v111: bool;
	let mut v122: u32;
	let mut v214: u32;
	let mut v125: i64;
	let mut v129: i64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v140: i64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: i64;
	let mut v158: i64;
	let mut v164: i64;
	let mut v170: i64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v177: u64;
	let mut v184: u32;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: u64;
	let mut v197: u64;
	let mut v199: bool;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	'b4: {
		v2 = k;
		v29 = a0.wrapping_add(248u64);
		v30 = (((v29 as u64)) as *const u64).read_unaligned();
		v31 = (fp as u64).wrapping_add(12800);
		v32 = (fp as u64).wrapping_add(15616);
		i738380096a4887aa(cx, fp.wrapping_add(26112), v2, v30, a4);
		v34 = (fp as u64).wrapping_add(29696);
		core::ptr::copy((v34 as u64) as *const u8, (v31 as u64) as *mut u8, 88);
		(((v31 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v38 = (fp as u64).wrapping_add(12808);
		v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v38 as u64)) as *mut i64).write_unaligned(v39);
		v41 = (fp as u64).wrapping_add(12816);
		(((v41 as u64)) as *mut i64).write_unaligned(v39);
		v43 = v31.wrapping_add(40u64);
		v44 = (!0u64);
		v45 = (fp as u64).wrapping_add(26624);
		v46 = v45.wrapping_add(0u64);
		(((v46 as u64)) as *mut u64).write_unaligned(v44);
		v48 = v45.wrapping_add(8u64);
		(((v48 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v50 = (fp as u64).wrapping_add(18432);
		core::ptr::copy((v45 as u64) as *const u8, (v43 as u64) as *mut u8, 16);
		v53 = v31.wrapping_add(56u64);
		(((v46 as u64)) as *mut u64).write_unaligned(0u64);
		(((v48 as u64)) as *mut i64).write_unaligned(v39);
		v56 = (fp as u64).wrapping_add(18944);
		core::ptr::copy((v45 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
		v59 = (fp as u64).wrapping_add(12872);
		(((v59 as u64)) as *mut u64).write_unaligned(0u64);
		v61 = (fp as u64).wrapping_add(12880);
		(((v61 as u64)) as *mut u32).write_unaligned(0u32);
		v63 = (fp as u64).wrapping_add(12884);
		v64 = iadf286a6a38b92ab(cx, fp.wrapping_add(26112), v2, a3);
		(((v63 as u64)) as *mut u32).write_unaligned(v64);
		if ((0u32 < a3)) {
			(v68, v69, v70, v71, v72, v73) = (0u32, (9223372036854775807i64 as i64), v39, v39, 0u32, 0u64);
			'l3: loop {
				'b7: {
					v74 = v68.checked_div(128u32).unwrap_or(0);
					v75 = v74.wrapping_mul(128u32);
					v76 = v68.wrapping_add(256u32);
					v77 = (v76 < a3);
					if v77 {
						v115 = v76;
						break 'b7;
					} else {
						v115 = a3;
						break 'b7;
					}
				}
				'b11: {
					if ((v75 < v115)) {
						(v84, v85, v86, v87, v88, v89) = (v74, v69, v70, v71, v72, v73);
						'l10: loop {
							'b16: {
								v90 = (fp as u64).wrapping_add(26112);
								core::ptr::copy((v29 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
								v92 = (fp as u64).wrapping_add(26148);
								v93 = (((v92 as u64)) as *const u32).read_unaligned();
								v94 = (fp as u64).wrapping_add(26200);
								v95 = (((v94 as u64)) as *const u32).read_unaligned();
								v101 = v93.wrapping_add(a1.wrapping_mul(v95).wrapping_add(v84).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
								v103 = a3.wrapping_sub(v84.wrapping_mul(128u32));
								if ((128u32 < v103)) {
									v122 = 128u32;
									break 'b16;
								} else {
									v122 = v103;
									break 'b16;
								}
							}
							'b23: {
								v125 = (((v30.wrapping_add(((v101 as u64))) as u64)) as *const i64).read_unaligned();
								v129 = (((v30.wrapping_add(((v101.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
								v130 = (fp as u64).wrapping_add(20992);
								v134 = (((v30.wrapping_add(((v101.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v130 as u64)) as *mut u64).write_unaligned(v134);
								v136 = (fp as u64).wrapping_add(21000);
								v140 = (((v30.wrapping_add(((v101.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v136 as u64)) as *mut i64).write_unaligned(v140);
								v142 = (fp as u64).wrapping_add(21504);
								v146 = (((v30.wrapping_add(((v101.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v142 as u64)) as *mut u64).write_unaligned(v146);
								v148 = (fp as u64).wrapping_add(21512);
								v152 = (((v30.wrapping_add(((v101.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v148 as u64)) as *mut i64).write_unaligned(v152);
								if ((v125 < v85)) {
									v158 = v125;
									break 'b23;
								} else {
									v158 = v85;
									break 'b23;
								}
							}
							'b26: {
								(((v31 as u64)) as *mut i64).write_unaligned(v158);
								if ((v129 > v86)) {
									v164 = v129;
									break 'b26;
								} else {
									v164 = v86;
									break 'b26;
								}
							}
							'b29: {
								(((v38 as u64)) as *mut i64).write_unaligned(v164);
								if ((v125 > v87)) {
									v170 = v125;
									break 'b29;
								} else {
									v170 = v87;
									break 'b29;
								}
							}
							(((v41 as u64)) as *mut i64).write_unaligned(v170);
							v172 = (fp as u64).wrapping_add(22016);
							ic5ed25bc908be1b3(cx, fp.wrapping_add(26112), v2, v43, v130);
							v174 = (fp as u64).wrapping_add(27648);
							core::ptr::copy((v174 as u64) as *const u8, (v43 as u64) as *mut u8, 16);
							v177 = (fp as u64).wrapping_add(22528);
							i592f47db4070d111(cx, fp.wrapping_add(26112), v2, v53, v142);
							core::ptr::copy((v174 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
							v184 = (((v30.wrapping_add(((v101.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
							v186 = v88.wrapping_add(((v184 & 65535u32)));
							(((v61 as u64)) as *mut u32).write_unaligned(v186);
							v188 = (v122 as u64);
							v189 = (v129 as u64);
							v192 = (v189.wrapping_sub(((v125 as u64))).leading_zeros() as u64);
							v197 = v89.wrapping_add(v188.wrapping_mul(((64u32.wrapping_sub(((v192 as u32))) as u64))));
							(((v59 as u64)) as *mut u64).write_unaligned(v197);
							v199 = any(&v2);
							if v199 {
								v201 = v84.wrapping_add(1u32);
								if v199 {
									'b36: {
										v204 = v201.wrapping_mul(128u32);
										if v77 {
											v209 = v76;
											break 'b36;
										} else {
											v209 = a3;
											break 'b36;
										}
									}
									if ((v204 < v209)) {
										(v84, v85, v86, v87, v88, v89) = (v201, v158, v164, v170, v186, v197);
										continue 'l10;
									} else {
										(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
										break 'b11;
									}
								} else {
									(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
									break 'b11;
								}
							} else {
								(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
								break 'b11;
							}
						}
					} else {
						(v106, v107, v108, v109, v110) = (v69, v70, v71, v72, v73);
						break 'b11;
					}
				}
				v111 = any(&v2);
				if v111 {
					v214 = v68.wrapping_add(2048u32);
					if v111 {
						if ((v214 < a3)) {
							(v68, v69, v70, v71, v72, v73) = (v214, v106, v107, v108, v109, v110);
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
		} else {
			break 'b4;
		}
	}
	v79 = (fp as u64).wrapping_add(23040);
	core::ptr::copy((v31 as u64) as *const u8, (v79 as u64) as *mut u8, 88);
	return ;
}

/// `k0_pass_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7f6f6d5aa5c82fc(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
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
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = iabaf43ccc515798b(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

