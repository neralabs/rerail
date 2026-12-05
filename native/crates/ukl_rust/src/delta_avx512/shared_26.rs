//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e7c2c955d85b14b(cx: Cx) {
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
	ib3f665aa3252a592(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e89f204fdb4a938(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i3098582e8d20e4fc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ec97c1c724de101(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v16: u64;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v30: u64;
	let mut v37: u64;
	let mut v35: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v52: R<2>;
	'b3: {
		v4 = k;
		v16 = 0u64;
		v21 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v21.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32);
		v25 = 1u32.wrapping_add(a3);
		v27 = ibe45b0e42b28cd72(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v25, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		if ((v24 >= 8u32)) {
			v30 = (!0u64);
			v37 = v30;
			break 'b3;
		} else {
			v35 = 1u64.wrapping_shl(((v24.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v37 = v35;
			break 'b3;
		}
	}
	'b6: {
		v40 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v4, a0, v27, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v24 as u32)), 8u32);
		v41 = and_r(v40, splat64(v37 as u64));
		v43 = eq64(v41, splat64(v37 as u64));
		v44 = and_r(v4, v43);
		v45 = bic_r(v4, v43);
		v46 = any(&v44);
		if v46 {
			v49 = i8b1d34e0f99c1ade(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v44, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v52 = v49;
			break 'b6;
		} else {
			v52 = splat64(v16 as u64);
			break 'b6;
		}
	}
	return bsl_w(v45, v41, v52);
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f01b31a8262c054(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v133: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68 as u64)) as *mut u32).write_unaligned(0u32);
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v60, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v60, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v60, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v60, v105);
							if v107 {
								v133 = a1.wrapping_add((((v76.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = ibd40e1099b66eaf8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v43;
								break 'b25;
							}
						}
						v142 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v140 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v83, a3, v142);
						if v61 {
							v145 = v76.wrapping_add(1u32);
							if v61 {
								if ((v145 < v46)) {
									v76 = v145;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `anti_rows_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f04bcbffc6fd0a3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v110: R<1>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 1])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words1(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f628ccb328c4c0a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v19)) as u32), a4), 1u32);
		v24 = lo::<1, 2>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words1(v39)[first(&v34) & 15] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words1(a7)[first(&v43) & 15] as u32);
					v45 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f86c6bd36572194(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v1); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return v12;
}

/// `wave_gate_pick_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f95a3b9082c1d6d(cx: Cx) {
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
	if5728e0f27b697a2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fdf1bf6f30cb239(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v20: i64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u32;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v93: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		v23 = a6.wrapping_add(324u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v28 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v24 as u32), a7), splat(0u32 as u32))));
		v31 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v2, v28), 1);
		v33 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v35 = add_r(splat(v33 as u32), mul_r(splat(4u32 as u32), v31));
		v38 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v35), 1);
		v39 = add_r(v38, splat(20u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v39), 1);
		v44 = cne_r(v42, splat(0u32 as u32));
		v45 = and_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			v48 = fla((cx.fp as u64).wrapping_add(37376), 256);
			cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 256), [(a0 as u64); 16], &v45, 176);
			v50 = fla((cx.fp as u64).wrapping_add(37552), 256);
			{ let i = words1(iota(0)); stj_u64(v45, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(37552)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v52 = fla((cx.fp as u64).wrapping_add(37560), 256);
			{ let i = words1(iota(0)); stj_u64(v45, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(37560)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v54 = fla((cx.fp as u64).wrapping_add(37568), 256);
			{ let i = words1(iota(0)); stj_u64(v45, splat64(a6 as u64), |j| (((cx.fp as u64).wrapping_add(37568)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v56 = fla((cx.fp as u64).wrapping_add(37576), 256);
			{ let i = words1(iota(0)); stj_u32(v45, a7, |j| (((cx.fp as u64).wrapping_add(37576)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			cpy(at((cx.fp as u64).wrapping_add(37376).wrapping_add(208u64), iota(0), 256), [(a5 as u64); 16], &v45, 48);
			v60 = fla((cx.fp as u64).wrapping_add(45568), 256);
			cpyb((cx.fp as u64).wrapping_add(45568), (cx.fp as u64).wrapping_add(37376), &v45, 256);
			v62 = fla((cx.fp as u64).wrapping_add(9216), 256);
			cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(45568), &v45, 256);
			v68 = i62b2274c52b36959(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v45, v62, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v71, v72) = (v45, v68);
			break 'b3;
		} else {
			(v71, v72) = (v14, splat64(v20 as u64));
			break 'b3;
		}
	}
	'b6: {
		v73 = bic_r(v2, v71);
		v74 = any(&v73);
		if v74 {
			v76 = (((v23 as u64)) as *const u32).read_unaligned();
			v80 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v76 as u32), a7), splat(1u32 as u32))));
			v83 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v73, v80), 1);
			v84 = fla((cx.fp as u64).wrapping_add(17664), 168);
			v85 = fla((cx.fp as u64).wrapping_add(23040), 168);
			ifc3ff1432c96f84d(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v73, a0, a2, v83, a3);
			v87 = fla((cx.fp as u64).wrapping_add(40960), 168);
			cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(40960), &v73, 168);
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(23040), &v73, 168);
			v93 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v83), splat(0u32 as u32))));
			v96 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v73, v93), 1);
			v97 = v96;
			v102 = i54172f70b5efe9de(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v73, splat64(a1 as u64), v84, v97, splat64(a6 as u64), a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v103 = bsl_w(v73, v102, v72);
			v106 = v103;
			break 'b6;
		} else {
			v106 = v72;
			break 'b6;
		}
	}
	return v106;
}

/// `parts_seal`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7046b51db5579c80(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: bool;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v51: u32;
	let mut v147: bool;
	let mut v144: R<1>;
	let mut v54: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v138: u32;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v204: u64;
	let mut v209: u64;
	let mut v65: bool;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v201: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: R<1>;
	let mut v87: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v94: R<1>;
	let mut v130: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v124: R<1>;
	'b3: {
		v4 = k;
		v17 = ceq_r(a2, splat(0u32 as u32));
		v18 = and_r(v4, v17);
		v19 = any(&v18);
		if v19 {
			(((a4.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a1);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b7: {
		v27 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((1u32 < v27)) {
			v31 = 1u32;
			'l6: loop {
				v32 = v31.wrapping_shl(1u32 as u32);
				v33 = any(&v4);
				if v33 {
					if ((v32 < v27)) {
						v31 = v32;
						continue 'l6;
					} else {
						v35 = v32;
						break 'b7;
					}
				} else {
					v35 = v32;
					break 'b7;
				}
			}
		} else {
			v35 = 1u32;
			break 'b7;
		}
	}
	v44 = 2u32;
	'l10: loop {
		'b17: {
			v45 = any(&v4);
			if v45 {
				v48 = ((v44 <= v35));
				if v48 {
					'b24: {
						v51 = v44.wrapping_shr(1u32 as u32);
						if v45 {
							if ((v51 > 0u32)) {
								v54 = v51;
								'l28: loop {
									(v63, v64) = (v4, a2);
									'l35: loop {
										'b43: {
											v65 = any(&v63);
											if v65 {
												v70 = clt_r(v64, splat(v35.checked_div(2u32).unwrap_or(0) as u32));
												v71 = and_r(v63, v70);
												v72 = any(&v71);
												if v72 {
													'b48: {
														v75 = bsl_r(v71, { let w0 = words1(v64); let w1 = words1(splat(v54 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
														v76 = bsl_r(v71, { let w0 = words1(v64); let w1 = words1(splat(v54 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
														v77 = (v54 == v51);
														if v77 {
															v81 = add_r(mul_r(v75, splat(v44 as u32)), v76);
															v87 = v81;
															break 'b48;
														} else {
															v85 = add_r(mul_r(mul_r(v75, splat(2u32 as u32)), splat(v54 as u32)), v76);
															v87 = v85;
															break 'b48;
														}
													}
													'b54: {
														if v77 {
															v92 = sub_r(sub_r(add_r(mul_r(v75, splat(v44 as u32)), splat(v44 as u32)), splat(1u32 as u32)), v76);
															v96 = v92;
															break 'b54;
														} else {
															v94 = add_r(v87, splat(v54 as u32));
															v96 = v94;
															break 'b54;
														}
													}
													'b63: {
														v98 = cge_r(v96, splat(v27 as u32));
														v99 = and_r(v71, v98);
														v100 = bic_r(v71, v99);
														v101 = any(&v100);
														if v101 {
															v104 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v87));
															v106 = add64(splat64(a0 as u64), cat_w(v104, R([vdupq_n_u32(0); 1])));
															v107 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v100, v104), 1);
															v109 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v96));
															v111 = add64(splat64(a0 as u64), cat_w(v109, R([vdupq_n_u32(0); 1])));
															v112 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v100, v109), 1);
															v114 = lt64s(v112, v107);
															v115 = and_r(v100, v114);
															v116 = any(&v115);
															if v116 {
																{ let i = words1(v104); stj_u64(v115, v112, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																{ let i = words1(v109); stj_u64(v115, v107, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																break 'b63;
															} else {
																break 'b63;
															}
														} else {
															break 'b63;
														}
													}
													if v72 {
														v124 = add_r(v64, splat(a3 as u32));
														(v63, v64) = (v71, v124);
														continue 'l35;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
										'b49: {
											if v45 {
												break 'b49;
											} else {
												break 'b49;
											}
										}
										if v45 {
											v130 = v54.wrapping_shr(1u32 as u32);
											if v45 {
												if ((v130 > 0u32)) {
													v54 = v130;
													continue 'l28;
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
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					if v45 {
						v138 = v44.wrapping_shl(1u32 as u32);
						v44 = v138;
						continue 'l10;
					} else {
						(v141, v142) = (0u32, splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v141, v142) = (0u32, splat(0u32 as u32));
					break 'b17;
				}
			} else {
				(v141, v142) = (0u32, splat(0u32 as u32));
				break 'b17;
			}
		}
		'l17: loop {
			'b27: {
				if v45 {
					v147 = ((v141 < v27));
					if v147 {
						'b36: {
							v150 = add_r(splat(v141 as u32), a2);
							v151 = clt_r(v150, splat(v27 as u32));
							v152 = v151;
							v153 = and_r(v4, v152);
							v154 = bic_r(v4, v152);
							v156 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v150));
							v159 = ld_u64(base_on(&v153, 0u64.wrapping_add((a0 as u64))), ix_on(v153, v156), 1);
							v160 = bsl_w(v154, splat64((0i64 as i64) as u64), v159);
							v161 = ceq_r(v150, splat(0u32 as u32));
							v162 = v161;
							v163 = bic_r(v153, v162);
							v166 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v150, splat(1u32 as u32))));
							v169 = ld_u64(base_on(&v163, 0u64.wrapping_add((a0 as u64))), ix_on(v163, v166), 1);
							v172 = and_r(v151, orr_r(v161, ne64(v169, v160)));
							v173 = fla((cx.fp as u64).wrapping_add(2816), 8);
							v174 = v172;
							v175 = bic_r(v4, v174);
							v176 = bsl_r(v175, splat(0u32 as u32), splat(1u32 as u32));
							v177 = fla((cx.fp as u64).wrapping_add(3072), 8);
							i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v4, v176, a2, a3, a4);
							v179 = fla((cx.fp as u64).wrapping_add(7680), 8);
							cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(7680), &v4, 8);
							cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(3072), &v4, 8);
							v183 = and_r(v4, v174);
							v184 = any(&v183);
							if v184 {
								v187 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
								v190 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(v142, v187)));
								{ let i = words1(v190); stj_u64(v183, v160, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b36;
							} else {
								break 'b36;
							}
						}
						v196 = fla((cx.fp as u64).wrapping_add(2820), 8);
						v197 = ld_u32(((cx.fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
						v198 = add_r(v142, v197);
						if v45 {
							v201 = v141.wrapping_add(a3);
							(v141, v142) = (v201, v198);
							continue 'l17;
						} else {
							v144 = v198;
							break 'b27;
						}
					} else {
						v144 = v142;
						break 'b27;
					}
				} else {
					v144 = v142;
					break 'b27;
				}
			}
			if v19 {
				v204 = a0.wrapping_add(320u64);
				(((v204 as u64)) as *mut u64).write_unaligned((l64(cat_w(add_r(splat(16u32 as u32), mul_r(splat(8u32 as u32), v144)), R([vdupq_n_u32(0); 1])))[last(&v18)] as u64));
				v209 = a0.wrapping_add(328u64);
				(((v209 as u64)) as *mut u64).write_unaligned((l64(cat_w(v144, R([vdupq_n_u32(0); 1])))[last(&v18)] as u64));
				return v144;
			} else {
				return v144;
			}
		}
	}
}

/// `kill_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7051e51e14f90f07(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v35: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v91: R<1>;
	let mut v76: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v67: R<1>;
	v0 = k;
	v11 = mul_r(a4, splat(16u32 as u32));
	v13 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v11); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v11);
	v15 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v20 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), v11);
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, v11), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), a4);
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, a4), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v81 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v76)), R([vdupq_n_u32(0); 1]))), v71);
											v82 = i05d9677596ca2477(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v91 = add_r(v31, a4);
						(v30, v31, v32) = (v39, v91, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i705a0be1b70bc50f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v59: R<1>;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v119: R<1>;
	let mut v124: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v147: R<1>;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v159: u64;
	let mut v161: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v178: R<1>;
	let mut v179: u32;
	let mut v180: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v250: R<1>;
	let mut v251: u32;
	let mut v189: u32;
	let mut v192: u32;
	let mut v196: u32;
	let mut v200: u32;
	let mut v201: bool;
	let mut v252: bool;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v302: R<1>;
	let mut v303: u32;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v261: u32;
	let mut v264: u64;
	let mut v265: u32;
	let mut v267: bool;
	let mut v304: bool;
	let mut v217: u32;
	let mut v221: u32;
	let mut v222: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v228: R<1>;
	let mut v272: u32;
	let mut v277: u32;
	let mut v281: u32;
	let mut v282: bool;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v352: R<1>;
	let mut v353: u32;
	let mut v240: bool;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v231: u64;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v235: u32;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v313: u32;
	let mut v317: u32;
	let mut v318: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v324: u32;
	let mut v326: bool;
	let mut v354: bool;
	let mut v245: R<1>;
	let mut v247: u32;
	let mut v291: u32;
	let mut v329: bool;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v387: R<1>;
	let mut v388: u32;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v363: u32;
	let mut v367: u32;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v394: bool;
	let mut v299: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v409: u32;
	let mut v412: u32;
	let mut v416: u32;
	let mut v420: u32;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v349: u32;
	let mut v384: u32;
	let mut v429: bool;
	let mut v440: R<1>;
	let mut v441: u32;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: u32;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v447: bool;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v582: bool;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v557: u32;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v460: u32;
	let mut v464: u32;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v478: u32;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v484: u32;
	let mut v599: u32;
	let mut v602: u32;
	let mut v606: u32;
	let mut v610: u32;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v618: R<1>;
	let mut v619: u64;
	let mut v620: u32;
	let mut v621: u64;
	let mut v623: u32;
	let mut v624: u64;
	let mut v626: u64;
	let mut v628: i64;
	let mut v629: i32;
	let mut v630: u32;
	let mut v632: u32;
	let mut v635: i64;
	let mut v636: u32;
	let mut v637: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: bool;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v660: bool;
	let mut v674: R<1>;
	let mut v675: u32;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v1019: u64;
	let mut v1021: u32;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: bool;
	let mut v554: u32;
	let mut v505: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v684: bool;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v1029: u64;
	let mut v513: bool;
	let mut v516: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: bool;
	let mut v977: u32;
	let mut v530: u32;
	let mut v534: u32;
	let mut v535: bool;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v541: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v692: u32;
	let mut v697: u32;
	let mut v701: u32;
	let mut v702: u32;
	let mut v706: u32;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v720: u32;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v726: u32;
	let mut v547: bool;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v552: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v748: u64;
	let mut v749: u32;
	let mut v752: R<1>;
	let mut v753: u32;
	let mut v754: R<1>;
	let mut v974: u32;
	let mut v755: bool;
	let mut v780: bool;
	let mut v757: R<1>;
	let mut v784: R<1>;
	let mut v787: R<1>;
	let mut v758: R<1>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v772: u64;
	let mut v773: u32;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: u32;
	let mut v778: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: bool;
	let mut v816: R<1>;
	let mut v818: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v792: bool;
	let mut v895: R<1>;
	let mut v896: u32;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v832: R<1>;
	let mut v834: R<1>;
	let mut v839: bool;
	let mut v800: u32;
	let mut v802: R<1>;
	let mut v805: R<1>;
	let mut v899: bool;
	let mut v844: u32;
	let mut v845: u32;
	let mut v846: bool;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: bool;
	let mut v852: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: bool;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v858: bool;
	let mut v859: R<1>;
	let mut v862: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: bool;
	let mut v812: u32;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v931: R<1>;
	let mut v934: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: bool;
	let mut v863: R<1>;
	let mut v866: R<1>;
	let mut v868: R<1>;
	let mut v874: R<1>;
	let mut v943: R<1>;
	let mut v944: u32;
	let mut v945: u32;
	let mut v946: bool;
	let mut v947: R<1>;
	let mut v950: R<1>;
	let mut v966: R<1>;
	let mut v968: R<2>;
	let mut v969: R<1>;
	let mut v875: bool;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v954: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: bool;
	let mut v963: u32;
	let mut v880: R<1>;
	let mut v882: R<1>;
	let mut v888: R<1>;
	let mut v890: R<1>;
	v28 = k;
	v59 = R([vdupq_n_u32(0); 1]);
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (cx.fp as u64).wrapping_add(7936);
	v92 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v94 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v94 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	core::ptr::copy((v92 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v97 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v97 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v101 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v97);
			v105 = a1.wrapping_add((((v97.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v108 = a2.wrapping_add(((v97.wrapping_mul(v89) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = a4.wrapping_add(v114);
			v116 = a5.wrapping_add(v114);
			v119 = add_r(splat(a27.wrapping_sub(v101).wrapping_mul(16u32) as u32), a28);
			v124 = (((v115.wrapping_add((((0u32.wrapping_add(v90) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v119, splat(v124 as u32));
			v126 = v125;
			v127 = bic_r(v28, v126);
			v128 = any(&v127);
			if v128 {
				'b8: {
					v131 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v132 = (v131 != 0u32);
					if v132 {
						v147 = splat(if v132 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v143 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v145 = bsl_r(v127, splat(if ((v143 != 0u32)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
						v147 = v145;
						break 'b8;
					}
				}
				v148 = bsl_r(v127, v147, v125);
				v135 = v148;
				break 'b7;
			} else {
				v135 = v125;
				break 'b7;
			}
		}
		v136 = v135;
		v137 = and_r(v28, v136);
		v138 = bic_r(v28, v137);
		v139 = any(&v138);
		if v139 {
			v151 = cne_r(v119, splat(0u32 as u32));
			v152 = and_r(v138, v151);
			v153 = orr_r(v137, v152);
			v154 = bic_r(v138, v153);
			v155 = any(&v154);
			if v155 {
				v158 = (cx.fp as u64).wrapping_add(19968);
				v159 = (cx.fp as u64).wrapping_add(26624);
				ie33d8259c906257b(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v154, v91, v108);
				v161 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v161 as u64) as *const u8, (v159 as u64) as *mut u8, 208);
				core::ptr::copy((v159 as u64) as *const u8, (v158 as u64) as *mut u8, 208);
				v165 = (((v105.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v154, v91, v165);
				v167 = i8354de59e8e16fa5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v154, v91, v108);
				v169 = (((v166.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v171 = (((v166.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v173 = (((v166.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v174 = v166.wrapping_add(504u64);
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				(v178, v179) = (v154, 0u32);
				'l13: loop {
					'b18: {
						v180 = any(&v178);
						if v180 {
							v183 = splat(if ((v179 < v167)) { u32::MAX } else { 0 });
							v184 = and_r(v178, v183);
							v185 = any(&v184);
							if v185 {
								'b23: {
									v189 = 1200u32.wrapping_add(16u32.wrapping_mul(v179));
									v192 = (((v166.wrapping_add(((v189 as u64))) as u64)) as *const u32).read_unaligned();
									v196 = (((v166.wrapping_add(((v189.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v200 = (((v166.wrapping_add(((v189.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v201 = (v200 == 0u32);
									if v201 {
										v205 = bsl_r(v184, splat(if ((v196 > 0u32)) { u32::MAX } else { 0 }), splat(if v201 { u32::MAX } else { 0 }));
										v208 = v205;
										break 'b23;
									} else {
										v208 = splat(if v201 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								'b35: {
									v209 = v208;
									v210 = and_r(v184, v209);
									v211 = any(&v210);
									if v211 {
										'b40: {
											v217 = (((v166.wrapping_add(((v173.wrapping_add(4u32.wrapping_mul(v192)) as u64))) as u64)) as *const u32).read_unaligned();
											v221 = (((v166.wrapping_add(((v217.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v222 = (v221 != 0u32);
											v223 = splat(if v222 { u32::MAX } else { 0 });
											v224 = and_r(v210, v223);
											v225 = any(&v224);
											if v225 {
												v240 = i685a4db45d455737(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v224, v166, v217);
												v241 = bsl_r(v224, splat(if v240 { u32::MAX } else { 0 }), splat(if v222 { u32::MAX } else { 0 }));
												v244 = v241;
												break 'b40;
											} else {
												v244 = splat(if v222 { u32::MAX } else { 0 });
												break 'b40;
											}
										}
										v245 = bsl_r(v210, v244, splat(if false { u32::MAX } else { 0 }));
										v228 = v245;
										break 'b35;
									} else {
										v228 = splat(if false { u32::MAX } else { 0 });
										break 'b35;
									}
								}
								v231 = v166.wrapping_add(((v189.wrapping_add(8u32) as u64)));
								v232 = v228;
								v233 = bic_r(v184, v232);
								v235 = (words1(bsl_r(v233, splat(0u32 as u32), splat(1u32 as u32)))[first(&v184) & 15] as u32);
								(((v231 as u64)) as *mut u32).write_unaligned(v235);
								v237 = bic_r(v184, v153);
								v238 = any(&v237);
								if v238 {
									v247 = v179.wrapping_add(1u32);
									(v178, v179) = (v237, v247);
									continue 'l13;
								} else {
									(v250, v251) = (v154, 0u32);
									break 'b18;
								}
							} else {
								(v250, v251) = (v154, 0u32);
								break 'b18;
							}
						} else {
							(v250, v251) = (v154, 0u32);
							break 'b18;
						}
					}
					'l18: loop {
						'b26: {
							v252 = any(&v250);
							if v252 {
								v255 = splat(if ((v251 < v167)) { u32::MAX } else { 0 });
								v256 = and_r(v250, v255);
								v257 = any(&v256);
								if v257 {
									'b36: {
										v261 = 1200u32.wrapping_add(16u32.wrapping_mul(v251));
										v264 = v166.wrapping_add(((v261.wrapping_add(8u32) as u64)));
										v265 = (((v264 as u64)) as *const u32).read_unaligned();
										v267 = (((v265 & 1u32)) != 0u32);
										if v267 {
											v272 = (((v166.wrapping_add(((v261 as u64))) as u64)) as *const u32).read_unaligned();
											v277 = (((v166.wrapping_add(((v173.wrapping_add(4u32.wrapping_mul(v272)) as u64))) as u64)) as *const u32).read_unaligned();
											v281 = (((v166.wrapping_add(((v277.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v282 = ia2d45a2f053ab385(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v256, v166, v167, v173, v281, v281);
											v283 = bsl_r(v256, splat(if v282 { u32::MAX } else { 0 }), splat(if v267 { u32::MAX } else { 0 }));
											v286 = v283;
											break 'b36;
										} else {
											v286 = splat(if v267 { u32::MAX } else { 0 });
											break 'b36;
										}
									}
									'b49: {
										v287 = v286;
										v288 = and_r(v256, v287);
										v289 = any(&v288);
										if v289 {
											v291 = (((v264 as u64)) as *const u32).read_unaligned();
											(((v264 as u64)) as *mut u32).write_unaligned(((v291 | 2u32)));
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v296 = bic_r(v256, v153);
									v297 = any(&v296);
									if v297 {
										v299 = v251.wrapping_add(1u32);
										(v250, v251) = (v296, v299);
										continue 'l18;
									} else {
										(v302, v303) = (v154, 0u32);
										break 'b26;
									}
								} else {
									(v302, v303) = (v154, 0u32);
									break 'b26;
								}
							} else {
								(v302, v303) = (v154, 0u32);
								break 'b26;
							}
						}
						'l26: loop {
							'b39: {
								v304 = any(&v302);
								if v304 {
									v307 = splat(if ((v303 < v167)) { u32::MAX } else { 0 });
									v308 = and_r(v302, v307);
									v309 = any(&v308);
									if v309 {
										'b50: {
											v313 = 1200u32.wrapping_add(16u32.wrapping_mul(v303));
											v317 = (((v166.wrapping_add(((v313.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v318 = (v317 == 0u32);
											v319 = splat(if v318 { u32::MAX } else { 0 });
											v320 = and_r(v308, v319);
											v324 = (((base_on(&v320, (v166.wrapping_add(((v313.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v326 = (v318 & ((v324 > 0u32)));
											if v326 {
												v329 = i9ed6fa05a9777636(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v308, v166, v167, v173, v303);
												v330 = bsl_r(v308, splat(if v329 { u32::MAX } else { 0 }), splat(if v326 { u32::MAX } else { 0 }));
												v333 = v330;
												break 'b50;
											} else {
												v333 = splat(if v326 { u32::MAX } else { 0 });
												break 'b50;
											}
										}
										'b62: {
											v334 = v333;
											v335 = and_r(v308, v334);
											v336 = any(&v335);
											if v336 {
												v340 = v166.wrapping_add(((v313.wrapping_add(8u32) as u64)));
												v341 = (((v340 as u64)) as *const u32).read_unaligned();
												(((v340 as u64)) as *mut u32).write_unaligned(((v341 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v346 = bic_r(v308, v153);
										v347 = any(&v346);
										if v347 {
											v349 = v303.wrapping_add(1u32);
											(v302, v303) = (v346, v349);
											continue 'l26;
										} else {
											(v352, v353) = (v154, 0u32);
											break 'b39;
										}
									} else {
										(v352, v353) = (v154, 0u32);
										break 'b39;
									}
								} else {
									(v352, v353) = (v154, 0u32);
									break 'b39;
								}
							}
							'l39: loop {
								'b53: {
									v354 = any(&v352);
									if v354 {
										v357 = splat(if ((v353 < v167)) { u32::MAX } else { 0 });
										v358 = and_r(v352, v357);
										v359 = any(&v358);
										if v359 {
											'b63: {
												v363 = 1200u32.wrapping_add(16u32.wrapping_mul(v353));
												v367 = (((v166.wrapping_add(((v363.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v370 = splat(if ((((v367 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v371 = and_r(v358, v370);
												v372 = any(&v371);
												if v372 {
													(((v166.wrapping_add(((v363.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v381 = bic_r(v358, v153);
											v382 = any(&v381);
											if v382 {
												v384 = v353.wrapping_add(1u32);
												(v352, v353) = (v381, v384);
												continue 'l39;
											} else {
												(v387, v388, v389, v390, v391, v392, v393) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v387, v388, v389, v390, v391, v392, v393) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v387, v388, v389, v390, v391, v392, v393) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v394 = any(&v387);
										if v394 {
											v403 = splat(if ((v388 < v167)) { u32::MAX } else { 0 });
											v404 = and_r(v387, v403);
											v405 = any(&v404);
											if v405 {
												'b76: {
													v409 = 1200u32.wrapping_add(16u32.wrapping_mul(v388));
													v412 = (((v166.wrapping_add(((v409 as u64))) as u64)) as *const u32).read_unaligned();
													v416 = (((v166.wrapping_add(((v409.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v420 = (((v166.wrapping_add(((v409.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v422 = splat(if ((v420 != 0u32)) { u32::MAX } else { 0 });
													v423 = and_r(v404, v422);
													v424 = bic_r(v404, v423);
													v425 = bic_r(v424, v153);
													v426 = any(&v425);
													if v426 {
														v429 = i36190057e328deea(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v425, v166, v167, v173, v388);
														(v440, v441, v442, v443, v444, v445, v446) = (v425, 0u32, v389, v390, v391, v392, v393);
														'l75: loop {
															v447 = any(&v440);
															if v447 {
																v450 = splat(if ((v441 < v416)) { u32::MAX } else { 0 });
																v451 = and_r(v440, v450);
																v452 = any(&v451);
																if v452 {
																	'b101: {
																		'b97: {
																			v460 = (((v166.wrapping_add(((v173.wrapping_add(4u32.wrapping_mul(v412.wrapping_add(v441))) as u64))) as u64)) as *const u32).read_unaligned();
																			v464 = (((v166.wrapping_add(((v460.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v466 = splat(if ((v464 == 0u32)) { u32::MAX } else { 0 });
																			v467 = and_r(v451, v466);
																			v468 = bic_r(v451, v467);
																			v470 = splat(if ((v464 == 2u32)) { u32::MAX } else { 0 });
																			v471 = and_r(v468, v470);
																			v472 = bsl_r(v471, splat(3u32 as u32), splat(0u32 as u32));
																			v473 = orr_r(v467, v471);
																			v474 = bic_r(v468, v473);
																			v478 = (((base_on(&v474, (v166.wrapping_add(((v460.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v480 = splat(if ((v478 == 4294967295u32)) { u32::MAX } else { 0 });
																			v481 = bic_r(v474, v480);
																			v484 = (words1(bsl_r(v474, bsl_r(v481, splat(2u32 as u32), splat(1u32 as u32)), v472))[first(&v451) & 15] as u32);
																			if v429 {
																				if ((v484 == 3u32)) {
																					(v493, v494, v495, v496, v497) = (v442, v443, v444, v445, v446);
																					break 'b101;
																				} else {
																					break 'b97;
																				}
																			} else {
																				break 'b97;
																			}
																		}
																		if v452 {
																			'b115: {
																				if ((v484 == 0u32)) {
																					v505 = bsl_r(v451, add_r(v442, splat(1u32 as u32)), v442);
																					(v509, v510, v511, v512) = (v505, v443, v444, v445);
																					break 'b115;
																				} else {
																					if ((v484 == 1u32)) {
																						v516 = bsl_r(v451, add_r(v443, splat(1u32 as u32)), v443);
																						(v509, v510, v511, v512) = (v442, v516, v444, v445);
																						break 'b115;
																					} else {
																						if ((v484 == 2u32)) {
																							v521 = bsl_r(v451, add_r(v444, splat(1u32 as u32)), v444);
																							(v509, v510, v511, v512) = (v442, v443, v521, v445);
																							break 'b115;
																						} else {
																							v524 = bsl_r(v451, add_r(v445, splat(1u32 as u32)), v445);
																							(v509, v510, v511, v512) = (v442, v443, v444, v524);
																							break 'b115;
																						}
																					}
																				}
																			}
																			'b130: {
																				v513 = (v484 == 2u32);
																				if v513 {
																					'b133: {
																						v530 = (((v166.wrapping_add(((v460.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v534 = (((v166.wrapping_add(((v460.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v535 = (v530 == v534);
																						v536 = splat(if v535 { u32::MAX } else { 0 });
																						v537 = bic_r(v451, v536);
																						v538 = any(&v537);
																						if v538 {
																							v547 = ia2d45a2f053ab385(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v537, v166, v167, v173, v530, v534);
																							v548 = bsl_r(v537, splat(if v547 { u32::MAX } else { 0 }), splat(if v535 { u32::MAX } else { 0 }));
																							v551 = v548;
																							break 'b133;
																						} else {
																							v551 = splat(if v535 { u32::MAX } else { 0 });
																							break 'b133;
																						}
																					}
																					v552 = bsl_r(v451, v551, splat(if v513 { u32::MAX } else { 0 }));
																					v541 = v552;
																					break 'b130;
																				} else {
																					v541 = splat(if v513 { u32::MAX } else { 0 });
																					break 'b130;
																				}
																			}
																			v542 = v541;
																			v543 = and_r(v451, v542);
																			v545 = bsl_r(v543, add_r(v446, splat(1u32 as u32)), v446);
																			(v493, v494, v495, v496, v497) = (v509, v510, v511, v512, v545);
																			break 'b101;
																		} else {
																			(v493, v494, v495, v496, v497) = (v442, v443, v444, v445, v446);
																			break 'b101;
																		}
																	}
																	v498 = bic_r(v451, v153);
																	v499 = any(&v498);
																	if v499 {
																		v554 = v441.wrapping_add(1u32);
																		(v440, v441, v442, v443, v444, v445, v446) = (v498, v554, v493, v494, v495, v496, v497);
																		continue 'l75;
																	} else {
																		(v432, v433, v434, v435, v436) = (v493, v494, v495, v496, v497);
																		break 'b76;
																	}
																} else {
																	(v432, v433, v434, v435, v436) = (v442, v443, v444, v445, v446);
																	break 'b76;
																}
															} else {
																(v432, v433, v434, v435, v436) = (v442, v443, v444, v445, v446);
																break 'b76;
															}
														}
													} else {
														(v432, v433, v434, v435, v436) = (v389, v390, v391, v392, v393);
														break 'b76;
													}
												}
												v437 = bic_r(v404, v153);
												v438 = any(&v437);
												if v438 {
													v557 = v388.wrapping_add(1u32);
													(v387, v388, v389, v390, v391, v392, v393) = (v437, v557, v432, v433, v434, v435, v436);
													continue 'l53;
												} else {
													(v396, v397, v398, v399, v400) = (v432, v433, v434, v436, v435);
													break 'b66;
												}
											} else {
												(v396, v397, v398, v399, v400) = (v389, v390, v391, v393, v392);
												break 'b66;
											}
										} else {
											(v396, v397, v398, v399, v400) = (v389, v390, v391, v393, v392);
											break 'b66;
										}
									}
									if v155 {
										v561 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), v396));
										v563 = add_r(v561, mul_r(splat(4u32 as u32), v397));
										v565 = add_r(v563, mul_r(splat(4u32 as u32), v398));
										(v568, v569, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581) = (v154, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v399, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v582 = any(&v568);
												if v582 {
													v593 = splat(if ((v569 < v167)) { u32::MAX } else { 0 });
													v594 = and_r(v568, v593);
													v595 = any(&v594);
													if v595 {
														'b98: {
															v599 = 1200u32.wrapping_add(16u32.wrapping_mul(v569));
															v602 = (((v166.wrapping_add(((v599 as u64))) as u64)) as *const u32).read_unaligned();
															v606 = (((v166.wrapping_add(((v599.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v610 = (((v166.wrapping_add(((v599.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v612 = splat(if ((v610 != 0u32)) { u32::MAX } else { 0 });
															v613 = and_r(v594, v612);
															v614 = any(&v613);
															if v614 {
																v618 = bsl_r(v613, add_r(v570, splat(1u32 as u32)), v570);
																v619 = (cx.fp as u64).wrapping_add(20144);
																v620 = (((v619 as u64)) as *const u32).read_unaligned();
																v621 = (cx.fp as u64).wrapping_add(45568);
																core::ptr::copy((v91 as u64) as *const u8, (v621 as u64) as *mut u8, 176);
																v623 = i5fc1d2b40f2c34f8(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v621, v620, v569);
																v624 = (cx.fp as u64).wrapping_add(51968);
																iec779b117952a5b8(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v621, v623);
																v626 = (cx.fp as u64).wrapping_add(64000);
																core::ptr::copy((v626 as u64) as *const u8, (v624 as u64) as *mut u8, 80);
																v628 = i1921cb0d1fbc963d(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v624, v569, 0u32);
																v629 = (v628 as i32);
																v630 = (((v619 as u64)) as *const u32).read_unaligned();
																core::ptr::copy((v91 as u64) as *const u8, (v621 as u64) as *mut u8, 176);
																v632 = i5fc1d2b40f2c34f8(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v621, v630, v569);
																iec779b117952a5b8(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v621, v632);
																core::ptr::copy((v626 as u64) as *const u8, (v624 as u64) as *mut u8, 80);
																v635 = i1921cb0d1fbc963d(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v613, v624, v569, 1u32);
																v636 = (v635 as u32);
																v637 = ceq_r(v571, splat(0u32 as u32));
																v639 = orr_r(v637, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v629 as u32).0[r]), vreinterpretq_s32_u32(v572.0[r])))));
																v640 = ceq_r(splat(v629 as u32), v572);
																v644 = orr_r(v639, and_r(v640, clt_r(splat(v636 as u32), v573)));
																v645 = and_r(v613, v644);
																v646 = bsl_r(v645, splat(v629 as u32), v572);
																v647 = bsl_r(v645, splat(v636 as u32), v573);
																v648 = bsl_r(v645, splat(v610 as u32), v571);
																(v651, v652, v653, v654, v655) = (v613, v618, v648, v646, v647);
																break 'b98;
															} else {
																(v651, v652, v653, v654, v655) = (v59, v570, v571, v572, v573);
																break 'b98;
															}
														}
														'b112: {
															v656 = bic_r(v594, v651);
															v657 = bic_r(v656, v153);
															v658 = any(&v657);
															if v658 {
																v660 = i36190057e328deea(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v657, v166, v167, v173, v569);
																(v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v657, 0u32, v574, v575, v576, v577, v578, v579, v580, v581);
																'l111: loop {
																	v684 = any(&v674);
																	if v684 {
																		v687 = splat(if ((v675 < v606)) { u32::MAX } else { 0 });
																		v688 = and_r(v674, v687);
																		v689 = any(&v688);
																		if v689 {
																			'b137: {
																				'b136: {
																					v692 = v602.wrapping_add(v675);
																					v697 = (((v166.wrapping_add(((v173.wrapping_add(4u32.wrapping_mul(v692)) as u64))) as u64)) as *const u32).read_unaligned();
																					v701 = (((v166.wrapping_add(((v697.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v702 = v697.wrapping_add(48u32);
																					v706 = (((v166.wrapping_add(((v697.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v708 = splat(if ((v706 == 0u32)) { u32::MAX } else { 0 });
																					v709 = and_r(v688, v708);
																					v710 = bic_r(v688, v709);
																					v712 = splat(if ((v706 == 2u32)) { u32::MAX } else { 0 });
																					v713 = and_r(v710, v712);
																					v714 = bsl_r(v713, splat(3u32 as u32), splat(0u32 as u32));
																					v715 = orr_r(v709, v713);
																					v716 = bic_r(v710, v715);
																					v720 = (((base_on(&v716, (v166.wrapping_add(((v697.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v722 = splat(if ((v720 == 4294967295u32)) { u32::MAX } else { 0 });
																					v723 = bic_r(v716, v722);
																					v726 = (words1(bsl_r(v716, bsl_r(v723, splat(2u32 as u32), splat(1u32 as u32)), v714))[first(&v688) & 15] as u32);
																					if v660 {
																						if ((v726 == 3u32)) {
																							(v735, v736, v737, v738, v739, v740, v741, v742) = (v676, v677, v678, v679, v680, v681, v682, v683);
																							break 'b137;
																						} else {
																							break 'b136;
																						}
																					} else {
																						break 'b136;
																					}
																				}
																				if v689 {
																					v748 = v166.wrapping_add(((v697.wrapping_add(8u32) as u64)));
																					v749 = (((v748 as u64)) as *const u32).read_unaligned();
																					(v752, v753, v754) = (v688, 0u32, splat(4294967295u32 as u32));
																					'l142: loop {
																						'b147: {
																							v755 = any(&v752);
																							if v755 {
																								'b148: {
																									v780 = (v753 < 8u32);
																									if v780 {
																										v784 = bsl_r(v752, ceq_r(v754, splat(4294967295u32 as u32)), splat(if v780 { u32::MAX } else { 0 }));
																										v787 = v784;
																										break 'b148;
																									} else {
																										v787 = splat(if v780 { u32::MAX } else { 0 });
																										break 'b148;
																									}
																								}
																								v788 = v787;
																								v789 = and_r(v752, v788);
																								v790 = any(&v789);
																								if v790 {
																									'b161: {
																										v792 = (v749 != 0u32);
																										if v792 {
																											v800 = (((v166.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v753))) as u64))) as u64)) as *const u32).read_unaligned();
																											v802 = bsl_r(v789, splat(if ((v800 == v749)) { u32::MAX } else { 0 }), splat(if v792 { u32::MAX } else { 0 }));
																											v805 = v802;
																											break 'b161;
																										} else {
																											v805 = splat(if v792 { u32::MAX } else { 0 });
																											break 'b161;
																										}
																									}
																									v806 = v805;
																									v807 = and_r(v789, v806);
																									v808 = bsl_r(v807, splat(v753 as u32), v754);
																									v809 = bic_r(v789, v153);
																									v810 = any(&v809);
																									if v810 {
																										v812 = v753.wrapping_add(1u32);
																										(v752, v753, v754) = (v809, v812, v808);
																										continue 'l142;
																									} else {
																										v757 = v808;
																										break 'b147;
																									}
																								} else {
																									v757 = v754;
																									break 'b147;
																								}
																							} else {
																								v757 = v754;
																								break 'b147;
																							}
																						}
																						'b153: {
																							v758 = bic_r(v688, v153);
																							if any(&v758) { (((v166.wrapping_add(((v697.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v757)[last(&v758)] as u32)); }
																							v763 = ceq_r(v757, splat(4294967295u32 as u32));
																							v764 = (v726 == 0u32);
																							v766 = and_r(v763, splat(if v764 { u32::MAX } else { 0 }));
																							v767 = and_r(v758, v766);
																							v769 = bsl_r(v767, add_r(v676, splat(1u32 as u32)), v676);
																							v772 = v166.wrapping_add(((v697.wrapping_add(28u32) as u64)));
																							v773 = (((base_on(&v758, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																							v775 = cgt_r(splat(v773 as u32), v677);
																							v776 = and_r(v758, v775);
																							v777 = (((base_on(&v776, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																							v778 = bsl_r(v776, splat(v777 as u32), v677);
																							if v764 {
																								v816 = bsl_r(v758, add_r(v678, splat(1u32 as u32)), v678);
																								v818 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), v678));
																								{ let i = words1(v818); stj_u32(v758, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v825, v826, v827, v828, v829) = (v816, v679, v680, v681, v682);
																								break 'b153;
																							} else {
																								if ((v726 == 1u32)) {
																									v832 = bsl_r(v758, add_r(v679, splat(1u32 as u32)), v679);
																									v834 = add_r(v561, mul_r(splat(4u32 as u32), v679));
																									{ let i = words1(v834); stj_u32(v758, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v825, v826, v827, v828, v829) = (v678, v832, v680, v681, v682);
																									break 'b153;
																								} else {
																									'b166: {
																										v839 = (v726 == 2u32);
																										if v839 {
																											'b172: {
																												v844 = (((base_on(&v758, (v166.wrapping_add(((v702.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v845 = (((base_on(&v758, (v748 as u64)) as u64)) as *const u32).read_unaligned();
																												v846 = (v844 == v845);
																												v847 = splat(if v846 { u32::MAX } else { 0 });
																												v848 = bic_r(v758, v847);
																												v849 = any(&v848);
																												if v849 {
																													v858 = ia2d45a2f053ab385(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v848, v166, v167, v173, v844, v845);
																													v859 = bsl_r(v848, splat(if v858 { u32::MAX } else { 0 }), splat(if v846 { u32::MAX } else { 0 }));
																													v862 = v859;
																													break 'b172;
																												} else {
																													v862 = splat(if v846 { u32::MAX } else { 0 });
																													break 'b172;
																												}
																											}
																											v863 = bsl_r(v758, v862, splat(if v839 { u32::MAX } else { 0 }));
																											v852 = v863;
																											break 'b166;
																										} else {
																											v852 = splat(if v839 { u32::MAX } else { 0 });
																											break 'b166;
																										}
																									}
																									'b179: {
																										v853 = v852;
																										v854 = and_r(v758, v853);
																										v855 = bic_r(v758, v853);
																										v856 = any(&v854);
																										if v856 {
																											v866 = bsl_r(v854, add_r(v680, splat(1u32 as u32)), v680);
																											v868 = add_r(v563, mul_r(splat(4u32 as u32), v680));
																											{ let i = words1(v868); stj_u32(v854, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v874 = v866;
																											break 'b179;
																										} else {
																											v874 = v680;
																											break 'b179;
																										}
																									}
																									v875 = any(&v855);
																									if v875 {
																										if v839 {
																											v880 = bsl_r(v855, add_r(v681, splat(1u32 as u32)), v681);
																											v882 = add_r(v563, mul_r(splat(4u32 as u32), v681));
																											{ let i = words1(v882); stj_u32(v855, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v825, v826, v827, v828, v829) = (v678, v679, v874, v880, v682);
																											break 'b153;
																										} else {
																											v888 = bsl_r(v855, add_r(v682, splat(1u32 as u32)), v682);
																											v890 = add_r(v565, mul_r(splat(4u32 as u32), v682));
																											{ let i = words1(v890); stj_u32(v855, splat(v692 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v825, v826, v827, v828, v829) = (v678, v679, v874, v681, v888);
																											break 'b153;
																										}
																									} else {
																										(v825, v826, v827, v828, v829) = (v678, v679, v874, v681, v682);
																										break 'b153;
																									}
																								}
																							}
																						}
																						(v895, v896, v897, v898) = (v758, 0u32, splat(v702 as u32), v683);
																						'l158: loop {
																							'b171: {
																								v899 = any(&v895);
																								if v899 {
																									v905 = splat(if ((v896 < v701)) { u32::MAX } else { 0 });
																									v906 = and_r(v895, v905);
																									v907 = any(&v906);
																									if v907 {
																										'b180: {
																											v912 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v897), 1);
																											v913 = add_r(v897, splat(4u32 as u32));
																											v916 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v913), 1);
																											v917 = add_r(v897, splat(8u32 as u32));
																											v920 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v917), 1);
																											v921 = add_r(v897, splat(12u32 as u32));
																											v924 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v921), 1);
																											v925 = add_r(v897, splat(28u32 as u32));
																											v928 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v906, v925), 1);
																											v929 = cne_r(v912, splat(5u32 as u32));
																											v931 = and_r(v929, cne_r(v912, splat(7u32 as u32)));
																											v934 = and_r(v931, ceq_r(and_r(v924, splat(255u32 as u32)), splat(255u32 as u32)));
																											v936 = and_r(v934, cne_r(v928, splat(0u32 as u32)));
																											v937 = v936;
																											v938 = and_r(v906, v937);
																											v939 = any(&v938);
																											if v939 {
																												v943 = orr_r(v920, R(core::array::from_fn(|r| vshlq_u32(v928.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v944 = (words1(v916)[first(&v938) & 15] as u32);
																												v945 = (words1(v943)[first(&v938) & 15] as u32);
																												v946 = idba57b2a73374499(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v938, v166, v169, v171, v944, v945);
																												v947 = bsl_r(v938, splat(if v946 { u32::MAX } else { 0 }), v936);
																												v950 = v947;
																												break 'b180;
																											} else {
																												v950 = v936;
																												break 'b180;
																											}
																										}
																										v951 = v950;
																										v952 = and_r(v906, v951);
																										v954 = bsl_r(v952, add_r(v898, splat(1u32 as u32)), v898);
																										v959 = bsl_r(v906, add_r(v897, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v920)))), v897);
																										v960 = bic_r(v906, v153);
																										v961 = any(&v960);
																										if v961 {
																											v963 = v896.wrapping_add(1u32);
																											(v895, v896, v897, v898) = (v960, v963, v959, v954);
																											continue 'l158;
																										} else {
																											(v901, v902) = (v959, v954);
																											break 'b171;
																										}
																									} else {
																										(v901, v902) = (v897, v898);
																										break 'b171;
																									}
																								} else {
																									(v901, v902) = (v897, v898);
																									break 'b171;
																								}
																							}
																							if v660 {
																								v966 = add_r(v901, splat(12u32 as u32));
																								v968 = add64(splat64(v166 as u64), cat_w(v966, R([vdupq_n_u32(0); 1])));
																								v969 = ld_u32(base_on(&v758, 0u64.wrapping_add((v166 as u64))), ix_on(v758, v966), 1);
																								{ let i = words1(v966); stj_u32(v758, orr_r(v969, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v735, v736, v737, v738, v739, v740, v741, v742) = (v769, v778, v825, v826, v827, v828, v829, v902);
																								break 'b137;
																							} else {
																								(v735, v736, v737, v738, v739, v740, v741, v742) = (v769, v778, v825, v826, v827, v828, v829, v902);
																								break 'b137;
																							}
																						}
																					}
																				} else {
																					(v735, v736, v737, v738, v739, v740, v741, v742) = (v676, v677, v678, v679, v680, v681, v682, v683);
																					break 'b137;
																				}
																			}
																			v743 = bic_r(v688, v153);
																			v744 = any(&v743);
																			if v744 {
																				v974 = v675.wrapping_add(1u32);
																				(v674, v675, v676, v677, v678, v679, v680, v681, v682, v683) = (v743, v974, v735, v736, v737, v738, v739, v740, v741, v742);
																				continue 'l111;
																			} else {
																				(v663, v664, v665, v666, v667, v668, v669, v670) = (v735, v736, v737, v738, v739, v740, v741, v742);
																				break 'b112;
																			}
																		} else {
																			(v663, v664, v665, v666, v667, v668, v669, v670) = (v676, v677, v678, v679, v680, v681, v682, v683);
																			break 'b112;
																		}
																	} else {
																		(v663, v664, v665, v666, v667, v668, v669, v670) = (v676, v677, v678, v679, v680, v681, v682, v683);
																		break 'b112;
																	}
																}
															} else {
																(v663, v664, v665, v666, v667, v668, v669, v670) = (v574, v575, v576, v577, v578, v579, v580, v581);
																break 'b112;
															}
														}
														v671 = bic_r(v594, v153);
														v672 = any(&v671);
														if v672 {
															v977 = v569.wrapping_add(1u32);
															(v568, v569, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581) = (v671, v977, v652, v653, v654, v655, v663, v664, v665, v666, v667, v668, v669, v670);
															continue 'l77;
														} else {
															(v584, v585, v586, v587, v588, v589, v590) = (v670, v652, v664, v663, v653, v654, v655);
															break 'b88;
														}
													} else {
														(v584, v585, v586, v587, v588, v589, v590) = (v581, v570, v575, v574, v571, v572, v573);
														break 'b88;
													}
												} else {
													(v584, v585, v586, v587, v588, v589, v590) = (v581, v570, v575, v574, v571, v572, v573);
													break 'b88;
												}
											}
											if v155 {
												'b106: {
													(((v166.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v584)[last(&v154)] as u32));
													(((v166.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v585)[last(&v154)] as u32));
													(((v166.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v586)[last(&v154)] as u32));
													(((v166.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v396)[last(&v154)] as u32));
													(((v174 as u64)) as *mut u32).write_unaligned(v175);
													(((v166.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v397)[last(&v154)] as u32));
													(((v166.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v561)[last(&v154)] as u32));
													(((v166.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v398)[last(&v154)] as u32));
													(((v166.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v563)[last(&v154)] as u32));
													(((v166.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v400)[last(&v154)] as u32));
													(((v166.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v565)[last(&v154)] as u32));
													(((v166.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v587)[last(&v154)] as u32));
													(((v166.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v399)[last(&v154)] as u32));
													v1006 = cne_r(v588, splat(0u32 as u32));
													v1007 = and_r(v154, v1006);
													v1008 = any(&v1007);
													if v1008 {
														(((v166.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v588)[last(&v1007)] as u32));
														(((v166.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v589)[last(&v1007)] as i32));
														(((v166.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v590)[last(&v1007)] as u32));
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v1019 = v116.wrapping_add(408u64);
												v1021 = (((v166.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1019 as u64)) as *mut u32).write_unaligned(v1021.wrapping_sub(320u32));
												v1025 = cne_r(v585, splat(0u32 as u32));
												v1026 = and_r(v154, v1025);
												v1027 = any(&v1026);
												if v1027 {
													v1029 = v116.wrapping_add(360u64);
													(((v1029 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v588))[last(&v1026)] as u32));
													return ;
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
							}
						}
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

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7076eb6d60808696(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v21: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v36: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	'b3: {
		v4 = k;
		if ((a3 == 0u32)) {
			v14 = (4294967295u32 as u64);
			v21 = v14;
			break 'b3;
		} else {
			v16 = a3.wrapping_sub(1u32);
			v17 = ia2f9f380143717ad(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a0, a1, a2, 0u32, v16);
			if ((((v17 & 1u64)) == 0u64)) {
				v23 = (v16 as u64);
				v21 = v23;
				break 'b3;
			} else {
				v26 = (v17.wrapping_shr(2u64 as u32) as u32);
				if ((v26.wrapping_sub(1u32) >= a3)) {
					v30 = (4294967295u32 as u64);
					v21 = v30;
					break 'b3;
				} else {
					v32 = a3.wrapping_sub(v26);
					if ((((v17 & 2u64)) != 0u64)) {
						v36 = (v32 as u64);
						v21 = v36;
						break 'b3;
					} else {
						if ((v32 == 0u32)) {
							v40 = (4294967295u32 as u64);
							v21 = v40;
							break 'b3;
						} else {
							v42 = 1u64.wrapping_shl(32u64 as u32);
							v44 = (v42 | ((v32 as u64)));
							v21 = v44;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v21;
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i708cbc3577f408ac(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = ib2b297e4a7467603(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = ib2b297e4a7467603(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v17, a1);
			v20 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `rr_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70caca3cd39382fa(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v135: R<2>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v166: R<2>;
	let mut v170: R<1>;
	'b5: {
		v5 = k;
		v23 = lda_u64(add64(a0, splat64(24u64 as u64)), v5);
		v24 = add64(a0, splat64(8u64 as u64));
		v25 = lda_u64(v24, v5);
		v26 = add64(a0, splat64(32u64 as u64));
		v27 = lda_u64(v24, v5);
		v28 = ia3c43880f37915fb(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v5, v25, v26, v27, a1);
		v33 = lda_u32(add64(v23, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v28)), R([vdupq_n_u32(0); 1]))), v5);
		v36 = cne_r(and_r(v33, splat(65535u32 as u32)), splat(44u32 as u32));
		v37 = and_r(v5, v36);
		v38 = bic_r(v5, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla((cx.fp as u64).wrapping_add(768), 24);
			v42 = fla((cx.fp as u64).wrapping_add(4608), 24);
			zrob((cx.fp as u64).wrapping_add(4608), &v38, 24);
			v44 = lda_u64(a0, v38);
			{ let i = words1(iota(0)); stj_u64(v38, v44, |j| (((cx.fp as u64).wrapping_add(4608)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v46 = fla((cx.fp as u64).wrapping_add(4616), 24);
			v47 = lda_u64(v24, v38);
			v48 = lda_u64(v24, v38);
			v49 = ibd9f5255b3ae14e1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v38, v47, v26, v48, a1);
			{ let i = words1(iota(0)); stj_u32(v38, v49, |j| (((cx.fp as u64).wrapping_add(4616)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v51 = fla((cx.fp as u64).wrapping_add(4620), 24);
			v52 = lda_u64(v24, v38);
			v53 = lda_u64(v24, v38);
			v54 = ifd75018b8e3b8359(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v38, v52, v26, v53, a1);
			{ let i = words1(iota(0)); stj_u32(v38, v54, |j| (((cx.fp as u64).wrapping_add(4620)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v56 = fla((cx.fp as u64).wrapping_add(4624), 24);
			{ let i = words1(iota(0)); stj_u8(v38, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(4624)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v58 = fla((cx.fp as u64).wrapping_add(5632), 24);
			cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(4608), &v38, 24);
			v60 = fla((cx.fp as u64).wrapping_add(1536), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v38, 24);
			cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v38, 24);
			v63 = fla((cx.fp as u64).wrapping_add(776), 24);
			v64 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
			v65 = fla((cx.fp as u64).wrapping_add(780), 24);
			v66 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v67 = clt_r(v64, v66);
			v68 = v67;
			v69 = and_r(v38, v68);
			v70 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v71 = cat_w(v64, R([vdupq_n_u32(0); 1]));
			v73 = lda_u8(add64(v70, v71), v69);
			v76 = and_r(v67, ceq_r(v73, splat((45i64 as i32) as u32)));
			v77 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v78 = clt_r(v64, v77);
			v79 = v78;
			v80 = and_r(v38, v79);
			v81 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v83 = lda_u8(add64(v81, v71), v80);
			v85 = ceq_r(v83, splat((45i64 as i32) as u32));
			v86 = v85;
			v87 = bic_r(v80, v86);
			v88 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v90 = lda_u8(add64(v88, v71), v87);
			v95 = and_r(v78, orr_r(v85, ceq_r(v90, splat((43i64 as i32) as u32))));
			v96 = and_r(v38, v95);
			v98 = bsl_r(v96, add_r(v64, splat(1u32 as u32)), v64);
			v99 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v101 = ceq_r(v98, v99);
			v102 = and_r(v38, v101);
			v103 = orr_r(v37, v102);
			v104 = bic_r(v38, v103);
			v105 = any(&v104);
			if v105 {
				v110 = v76;
				v111 = bic_r(v104, v110);
				v112 = bsl_w(v111, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v115, v116, v117, v118, v119) = (v104, v98, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v103);
				'l6: loop {
					'b11: {
						v120 = any(&v115);
						if v120 {
							v128 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
							v130 = clt_r(v116, v128);
							v131 = and_r(v115, v130);
							v132 = any(&v131);
							if v132 {
								v135 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
								v138 = lda_u8(add64(v135, cat_w(v116, R([vdupq_n_u32(0); 1]))), v131);
								v140 = sub_r(v138, splat(48u32 as u32));
								v141 = cgt_r(v140, splat(9u32 as u32));
								v142 = v141;
								v143 = bic_r(v131, v142);
								v144 = cat_w(v140, R([vdupq_n_u32(0); 1]));
								v145 = sub64(v112, v144);
								v149 = orr_r(v141, lt64(({ let w0 = l64(v145); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v117));
								v150 = and_r(v131, v149);
								v151 = bsl_r(v150, splat(if false { u32::MAX } else { 0 }), v118);
								v152 = orr_r(v119, v150);
								v153 = bic_r(v131, v152);
								v156 = bsl_w(v153, add64(mul64(v117, splat64(10u64 as u64)), v144), v117);
								v157 = any(&v153);
								if v157 {
									v161 = bsl_r(v153, add_r(v116, splat(1u32 as u32)), v116);
									(v115, v116, v117, v118, v119) = (v153, v161, v156, v151, v152);
									continue 'l6;
								} else {
									(v122, v123, v124) = (v152, v156, v151);
									break 'b11;
								}
							} else {
								(v122, v123, v124) = (v119, v117, v118);
								break 'b11;
							}
						} else {
							(v122, v123, v124) = (v119, v117, v118);
							break 'b11;
						}
					}
					v125 = bic_r(v104, v122);
					v126 = any(&v125);
					if v126 {
						v164 = bic_r(v125, v110);
						v166 = sub64(splat64(0u64 as u64), v123);
						sta_u64(a2, v125, bsl_w(v164, v123, v166));
						v170 = bsl_r(v125, splat(if true { u32::MAX } else { 0 }), v124);
						v108 = v170;
						break 'b5;
					} else {
						v108 = v124;
						break 'b5;
					}
				}
			} else {
				v108 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v108 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v108;
}

/// `merge_seal_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i710e4d01387dba17(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v110: R<1>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 1])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words1(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

