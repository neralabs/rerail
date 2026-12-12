//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a9af0a5e14ba524(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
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
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i0955eacec399914a(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `layer_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7acbdd3063e0bc19(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v6) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = i9312600e2c3a4a18(cx, fp.wrapping_add(1536), v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v10 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32_o(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32_o(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = i899aa7b497dbbd07(cx, fp.wrapping_add(0), v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `merge_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ad6c88fc25258d6(cx: Cx) {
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
	iff0ebe6eb4dd2e6a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ix_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ad71fba7295f190(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64) {
	let mut v1: R<1>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: u64;
	let mut v23: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: u64;
	let mut v46: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v14 = fla((fp as u64).wrapping_add(7168), 288);
		v15 = fla((fp as u64).wrapping_add(16384), 20);
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			v22 = (fp as u64).wrapping_add(16384);
			v23 = (fp as u64).wrapping_add(44032);
			if99bbad6d82e66d7(cx, fp.wrapping_add(34304), v1, a0, v22.wrapping_sub(v23));
			break 'b3;
		} else {
			v27 = (fp as u64).wrapping_add(16384);
			v28 = (fp as u64).wrapping_add(44032);
			i8be99e67e4606fc5(cx, fp.wrapping_add(34304), v1, v16, v27.wrapping_sub(v28));
			break 'b3;
		}
	}
	'b6: {
		cpy(at((fp as u64).wrapping_add(7168), iota(0), 288), at((fp as u64).wrapping_add(16384), iota(0), 20), &v1, 20);
		v34 = lda_u64_o(add64(a1, splat64(336u64 as u64)), v1);
		v35 = lo::<1, 2>(v34);
		v36 = add64(v14, splat64(40u64 as u64));
		v37 = fla((fp as u64).wrapping_add(17152), 248);
		v38 = (l64(a1)[first(&v1) & 7] as u64);
		v40 = eq64(a1, splat64(v38 as u64));
		v41 = bic_r(v1, v40);
		v42 = orr_r(v19, v41);
		v43 = any(&v42);
		if v43 {
			v45 = (fp as u64).wrapping_add(17152);
			v46 = (fp as u64).wrapping_add(51712);
			i967f7f3663ee98f7(cx, fp.wrapping_add(34304), v1, a0, a1, v45.wrapping_sub(v46));
			break 'b6;
		} else {
			v50 = (fp as u64).wrapping_add(17152);
			v51 = (fp as u64).wrapping_add(51712);
			ic0ae043ee8f5df4c(cx, fp.wrapping_add(34304), v1, v16, v38, v50.wrapping_sub(v51));
			break 'b6;
		}
	}
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(40u64), iota(0), 288), at((fp as u64).wrapping_add(17152), iota(0), 248), &v1, 248);
	v56 = id451d1abaada4451(cx, fp.wrapping_add(34304), v1, v36);
	v60 = lda_u32_o(add64(a1, cat_w(add_r(v35, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
	(v62, v63) = (v1, splat(1u32 as u32));
	'l7: loop {
		'b12: {
			v64 = any(&v62);
			if v64 {
				v83 = clt_r(v63, v56);
				v84 = and_r(v62, v83);
				v85 = any(&v84);
				if v85 {
					v89 = bsl_r(v84, mul_r(v63, splat(2u32 as u32)), v63);
					(v62, v63) = (v84, v89);
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v66 = fla((fp as u64).wrapping_add(25088), 288);
		v67 = add64(splat64(a2 as u64), v66);
		v68 = add64(v67, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 288), at((fp as u64).wrapping_add(7168).wrapping_add(0u64), iota(0), 288), &v1, 20);
		cpy(at((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(40u64), iota(0), 288), at((fp as u64).wrapping_add(7168).wrapping_add(40u64), iota(0), 288), &v1, 248);
		stj_u32(v1, v35, |j| (((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 288)) as *mut u8);
		stj_u32(v1, v56, |j| (((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 288)) as *mut u8);
		stj_u32(v1, v60, |j| (((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 288)) as *mut u8);
		stj_u32(v1, v63, |j| (((fp as u64).wrapping_add(25088).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 288)) as *mut u8);
		return ;
	}
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b62087a6382782b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64) {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<2>;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = i3da52405010071fc(cx, fp.wrapping_add(18432), v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = i3da52405010071fc(cx, fp.wrapping_add(18432), v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = i3da52405010071fc(cx, fp.wrapping_add(18432), v0, a0, ((v54 as u32)));
	v57 = fla((fp as u64).wrapping_add(6400), 184);
	v58 = (fp as u64).wrapping_add(6400);
	v59 = (fp as u64).wrapping_add(26112);
	i93f22e4c96c86be4(cx, fp.wrapping_add(18432), v0, v22, v28, v36, v42, v48, v56, a2, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(12288), 184);
	cpyb((fp as u64).wrapping_add(12288).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(6400), &v0, 184);
	return ;
}

/// `wv_cemit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b6d011d130e8012(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: bool, a5: R<1>, a6: R<1>, a7: R<1>, a8: R<2>, a9: R<1>, a10: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	'b5: {
		v0 = k;
		v18 = (l64(a0)[first(&v0) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = (l64(a8)[first(&v0) & 7] as u64);
		v24 = eq64(a8, splat64(v22 as u64));
		v25 = bic_r(v0, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			if ((!a4)) {
				v35 = i73fc007295305bc5(cx, fp.wrapping_add(12800), v0, a0, a1, a2, a5, a6, a8, a9, a10);
				v33 = v35;
				break 'b5;
			} else {
				'b8: {
					v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
					v42 = lda_u32_o(add64(v38, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
					v43 = sub_r(v42, splat(1u32 as u32));
					v44 = id76b2dcb410319af(cx, fp.wrapping_add(12800), v0, a0, a1, a2, v43);
					v45 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
					v46 = v45;
					v47 = bic_r(v0, v46);
					v48 = any(&v47);
					if v48 {
						v51 = lda_u64(add64(a0, splat64(184u64 as u64)), v47);
						v52 = ie899a2b9ed4755a0(cx, fp.wrapping_add(12800), v47, a0, v51, a3, a7, a5, v43);
						v53 = i3a26cfce9c0d89dd(cx, fp.wrapping_add(12800), v47, a0, a1, a2, v43);
						v55 = bsl_r(v47, eq64(v52, v53), v45);
						v58 = v55;
						break 'b8;
					} else {
						v58 = v45;
						break 'b8;
					}
				}
				'b11: {
					v59 = v58;
					v60 = and_r(v0, v59);
					v61 = any(&v60);
					if v61 {
						v63 = i73fc007295305bc5(cx, fp.wrapping_add(12800), v60, a0, a1, a2, a5, a6, a8, a9, a10);
						v64 = bsl_r(v60, v63, a10);
						v67 = v64;
						break 'b11;
					} else {
						v67 = a10;
						break 'b11;
					}
				}
				'b14: {
					v68 = i29940b8a87e8beef(cx, fp.wrapping_add(12800), v0, a0, a1, a2);
					v69 = v68;
					v70 = and_r(v0, v69);
					v71 = any(&v70);
					if v71 {
						v74 = i963c4cc828d1f90a(cx, fp.wrapping_add(12800), v70, a0, a1, a3, splat(2u32 as u32), sub_r(R([vdupq_n_u32(0); 1]), a6));
						v75 = i9e476a9a5f748a2a(cx, fp.wrapping_add(12800), v70, a0, a1, a2, a3, v74, a7, a5);
						v77 = bsl_r(v70, ceq_r(v75, R([vdupq_n_u32(0); 1])), v68);
						v80 = v77;
						break 'b14;
					} else {
						v80 = v68;
						break 'b14;
					}
				}
				v81 = v80;
				v82 = and_r(v0, v81);
				v83 = any(&v82);
				if v83 {
					v85 = orr_r(a5, splat(1073741824u32 as u32));
					v87 = i73fc007295305bc5(cx, fp.wrapping_add(12800), v82, a0, a1, a2, v85, sub_r(R([vdupq_n_u32(0); 1]), a6), a8, a9, v67);
					v88 = bsl_r(v82, v87, v67);
					v33 = v88;
					break 'b5;
				} else {
					v33 = v67;
					break 'b5;
				}
			}
		} else {
			v31 = i7d46749eea9861b1(cx, fp.wrapping_add(0), v0, v18, a1, a2, a3, a4, a5, a6, a7, v22, a9, a10);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `chg_reaches`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b798359dfffa64e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: bool) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v19: bool;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v72: R<1>;
	let mut v35: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v63: u32;
	let mut v69: u32;
	let mut v81: u32;
	let mut v83: bool;
	let mut v92: u32;
	let mut v101: bool;
	let mut v104: u32;
	let mut v112: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v122: u32;
	let mut v134: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v219: u64;
	let mut v155: R<2>;
	let mut v220: u64;
	let mut v157: R<2>;
	let mut v221: u64;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v167: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v172: R<1>;
	let mut v191: R<1>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v216: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v19 = false;
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = i002423e5ccfb5acb(cx, fp.wrapping_add(4608), v2, a0, a1);
		v28 = i002423e5ccfb5acb(cx, fp.wrapping_add(4608), v2, a0, a2);
		if ((v27 == 4294967295u32)) {
			v72 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v28 == 4294967295u32)) {
				v72 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			} else {
				v35 = 2u32.wrapping_mul(v22);
				v37 = v35.wrapping_add(v24.wrapping_mul(2u32));
				v43 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v37.wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v43 == 0u32)) {
					v72 = splat(if false { u32::MAX } else { 0 });
					break 'b3;
				} else {
					v52 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v37.wrapping_add(v28))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v52 == 0u32)) {
						v72 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					} else {
						v57 = v35.wrapping_add(v24.wrapping_mul(5u32));
						v63 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
						v69 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(v28))) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v27 == v28)) {
							v81 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v35.wrapping_add(v24.wrapping_mul(6u32)).wrapping_add(v63))) as u64))) as u64)) as *const u32).read_unaligned();
							v83 = (((v81 & 4u32)) != 0u32);
							v72 = splat(if v83 { u32::MAX } else { 0 });
							break 'b3;
						} else {
							if ((v63 == v69)) {
								v72 = splat(if true { u32::MAX } else { 0 });
								break 'b3;
							} else {
								if a3 {
									v72 = splat(if false { u32::MAX } else { 0 });
									break 'b3;
								} else {
									'b19: {
										if ((0u32 < v24)) {
											v92 = 0u32;
											'l18: loop {
												(((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v35.wrapping_add(v24.wrapping_mul(4u32)).wrapping_add(v92))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
												v101 = any(&v2);
												if v101 {
													v122 = v92.wrapping_add(1u32);
													if v101 {
														if ((v122 < v24)) {
															v92 = v122;
															continue 'l18;
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												} else {
													break 'b19;
												}
											}
										} else {
											break 'b19;
										}
									}
									v104 = v35.wrapping_add(v24.wrapping_mul(7u32));
									(((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v104.wrapping_add(0u32))) as u64))) as u64)) as *mut u32).write_unaligned(v27);
									v112 = v35.wrapping_add(v24.wrapping_mul(4u32));
									(((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v112.wrapping_add(v27))) as u64))) as u64)) as *mut u32).write_unaligned(1u32);
									(v130, v131, v132, v133) = (v2, splat(1u32 as u32), splat(if v19 { u32::MAX } else { 0 }), v8);
									'l22: loop {
										'b31: {
											v134 = any(&v130);
											if v134 {
												v140 = cgt_r(v131, splat(0u32 as u32));
												v141 = and_r(v130, v140);
												v142 = any(&v141);
												if v142 {
													v145 = sub_r(v131, splat(1u32 as u32));
													v146 = bsl_r(v141, v145, v131);
													v149 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), add_r(splat(v104 as u32), v145)));
													v152 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v141, v149), 1);
													v153 = fla((fp as u64).wrapping_add(3072), 4);
													v219 = (fp as u64).wrapping_add(3072);
													{ let v = v152; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
													v155 = fla((fp as u64).wrapping_add(3328), 4);
													v220 = (fp as u64).wrapping_add(3328);
													{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
													v157 = fla((fp as u64).wrapping_add(3584), 4);
													v221 = (fp as u64).wrapping_add(3584);
													{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
													v159 = ic6fa5b9cc20f8de6(cx, fp.wrapping_add(4608), v141, splat64(a0 as u64), v219, v220, v221);
													(v162, v163, v164, v165, v166) = (v141, v159, v132, v133, v146);
													'l32: loop {
														'b37: {
															v167 = any(&v162);
															if v167 {
																v175 = cne_r(v163, splat(4294967295u32 as u32));
																v176 = and_r(v162, v175);
																v177 = any(&v176);
																if v177 {
																	'b42: {
																		v181 = ceq_r(v163, splat(v28 as u32));
																		v182 = and_r(v176, v181);
																		v183 = bsl_r(v182, splat(if true { u32::MAX } else { 0 }), v164);
																		v184 = orr_r(v165, v182);
																		v185 = bic_r(v176, v184);
																		v186 = any(&v185);
																		if v186 {
																			v191 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), add_r(splat(v112 as u32), v163)));
																			v193 = add64(splat64(v20 as u64), cat_w(v191, R([vdupq_n_u32(0); 1])));
																			v194 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v185, v191), 1);
																			v196 = cne_r(v194, splat(0u32 as u32));
																			v197 = and_r(v185, v196);
																			v198 = bic_r(v185, v197);
																			v199 = bic_r(v198, v184);
																			v200 = any(&v199);
																			if v200 {
																				{ let i = words1(v191); stj_u32(v199, splat(1u32 as u32), |j| ((0u64.wrapping_add((v20 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v207 = bsl_r(v199, add_r(v166, splat(1u32 as u32)), v166);
																				v210 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), add_r(splat(v104 as u32), v166)));
																				{ let i = words1(v210); stj_u32(v199, v163, |j| ((0u64.wrapping_add((v20 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v203 = v207;
																				break 'b42;
																			} else {
																				v203 = v166;
																				break 'b42;
																			}
																		} else {
																			v203 = v166;
																			break 'b42;
																		}
																	}
																	if v186 {
																		v216 = ic6fa5b9cc20f8de6(cx, fp.wrapping_add(4608), v185, splat64(a0 as u64), v219, v220, v221);
																		(v162, v163, v164, v165, v166) = (v185, v216, v183, v184, v203);
																		continue 'l32;
																	} else {
																		(v169, v170, v171) = (v184, v203, v183);
																		break 'b37;
																	}
																} else {
																	(v169, v170, v171) = (v165, v166, v164);
																	break 'b37;
																}
															} else {
																(v169, v170, v171) = (v165, v166, v164);
																break 'b37;
															}
														}
														v172 = bic_r(v141, v169);
														(v130, v131, v132, v133) = (v172, v170, v171, v169);
														continue 'l22;
													}
												} else {
													break 'b31;
												}
											} else {
												break 'b31;
											}
										}
										v136 = bic_r(v2, v133);
										v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v132);
										v72 = v137;
										break 'b3;
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v72;
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b9117230f02e608(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32, a4: u64) {
	let mut v2: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	'b3: {
		v2 = k;
		v30 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v42 = clt_r(a1, splat(v30 as u32));
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v48 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v49 = bic_r(v43, v48);
			v51 = bsl_r(v43, bsl_r(v49, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v54 = v51;
			break 'b3;
		} else {
			v54 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		if v44 {
			v58 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v59 = bic_r(v43, v58);
			v60 = sub_r(a1, splat(v30 as u32));
			v63 = bsl_r(v43, bsl_r(v59, sub_r(v60, splat(v32 as u32)), v60), splat(0u32 as u32));
			v66 = v63;
			break 'b6;
		} else {
			v66 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v67 = (v34 == 2u32);
		if v67 {
			v69 = a3.wrapping_shl(12u32 as u32);
			v72 = v69;
			break 'b9;
		} else {
			v72 = 0u32;
			break 'b9;
		}
	}
	'b14: {
		if v67 {
			v74 = v36.wrapping_sub(v72);
			if ((4096u32 < v74)) {
				v78 = 4096u32;
				break 'b14;
			} else {
				v78 = v74;
				break 'b14;
			}
		} else {
			v78 = v36;
			break 'b14;
		}
	}
	v79 = v72.checked_div(128u32).unwrap_or(0);
	v85 = add_r(splat(v38 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v40 as u32)), splat(v79 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v86 = fla((fp as u64).wrapping_add(5120), 32);
	v87 = add64(splat64(a4 as u64), v86);
	stj_u32(v2, v54, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(a2 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v66, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v72 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v78 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v85, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b9dfe391923f999(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = if2df532800ae89be(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i720aec2f37b17d3a(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `ch_karity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ba42569b72b4940(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	'b3: {
		v0 = k;
		v12 = cne_r(a4, splat(4294967295u32 as u32));
		v15 = and_r(v12, clt_r(a5, splat(64u32 as u32)));
		v16 = and_r(v0, v15);
		v17 = bic_r(v0, v15);
		v22 = lda_u8_o(add64(a3, cat_w(add_r(add_r(a4, splat(256u32 as u32)), a5), R([vdupq_n_u32(0); 1]))), v16);
		v24 = bsl_r(v17, splat(255u32 as u32), v22);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v30 = icd80d6676def6945(cx, fp.wrapping_add(10752), v27, a0, a1, a2, a6);
			v31 = bsl_r(v27, v30, v24);
			v34 = v31;
			break 'b3;
		} else {
			v34 = v24;
			break 'b3;
		}
	}
	return v34;
}

/// `wave_seed_seed`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bd05dd1e4556f05(cx: Cx) {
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
	iebb68edda60b0b3b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c1899b783c9f9a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = id7877f4a81529438(cx, fp.wrapping_add(3072), v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `merge_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c6fe19e1cad76d9(cx: Cx) {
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
	i64326df288d6bee6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_encwords_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c85421194ad2007(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b3: {
		v3 = k;
		v14 = (fp as u64).wrapping_add(7424);
		v15 = (fp as u64).wrapping_add(52736);
		ic1330ad1bec6ca81(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true, v14.wrapping_sub(v15));
		v19 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v21);
		v23 = (fp as u64).wrapping_add(21248);
		v24 = (fp as u64).wrapping_add(35840);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(32768), v3, v22, v19, v23.wrapping_sub(v24));
		v27 = (((v20 as u64)) as *const u32).read_unaligned();
		v28 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v27);
		v30 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v31 = i3da52405010071fc(cx, fp.wrapping_add(32768), v3, a0, v30);
		v32 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v23 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (fp as u64).wrapping_add(28928);
		v38 = (fp as u64).wrapping_add(46592);
		i6f16174e505e7481(cx, fp.wrapping_add(32768), v3, v31, v14, v36, v37.wrapping_sub(v38));
		v42 = (((v37.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v44 = (((v37.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v37.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v23 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v48 = (((v32 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			if ((v46 != 0u32)) {
				v61 = (((v42.wrapping_add(((v44.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v56 = v61;
				break 'b3;
			} else {
				v56 = 0u32;
				break 'b3;
			}
		}
	}
	return v56;
}

/// `intern_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cc53c8913aa67d1(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `room_of_room_of`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d1d592941f3a4e0(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i630205dcbe00bcfb(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wv_cemit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d46749eea9861b1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: bool, a5: R<1>, a6: R<1>, a7: R<1>, a8: u64, a9: R<1>, a10: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: R<1>;
	let mut v37: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	'b3: {
		v0 = k;
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		if ((!a4)) {
			v24 = ib2af3a54f6073a00(cx, fp.wrapping_add(12800), v0, a0, a1, a2, a5, a6, a8, a9, a10);
			v37 = v24;
			break 'b3;
		} else {
			'b6: {
				v26 = add_r(a2, splat(8u32 as u32));
				v29 = ldg_u32_o((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v0, v26), 1);
				v30 = sub_r(v29, splat(1u32 as u32));
				v31 = i5009a7f5434c8428(cx, fp.wrapping_add(12800), v0, a0, a1, a2, v30);
				v32 = ceq_r(v31, R([vdupq_n_u32(0); 1]));
				v33 = v32;
				v34 = bic_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v39 = i51703446e5a1ccb5(cx, fp.wrapping_add(12800), v34, a0, v21, a3, a7, a5, v30);
					v40 = i66cf8812ea28942c(cx, fp.wrapping_add(12800), v34, a0, a1, a2, v30);
					v42 = bsl_r(v34, eq64(v39, v40), v32);
					v45 = v42;
					break 'b6;
				} else {
					v45 = v32;
					break 'b6;
				}
			}
			'b9: {
				v46 = v45;
				v47 = and_r(v0, v46);
				v48 = any(&v47);
				if v48 {
					v50 = ib2af3a54f6073a00(cx, fp.wrapping_add(12800), v47, a0, a1, a2, a5, a6, a8, a9, a10);
					v51 = bsl_r(v47, v50, a10);
					v54 = v51;
					break 'b9;
				} else {
					v54 = a10;
					break 'b9;
				}
			}
			'b12: {
				v55 = iac8d1bdfa7d957ac(cx, fp.wrapping_add(12800), v0, a0, a1, a2);
				v56 = v55;
				v57 = and_r(v0, v56);
				v58 = any(&v57);
				if v58 {
					v61 = ic29fa4b1e276faa0(cx, fp.wrapping_add(12800), v57, a0, a1, a3, 2u32, sub_r(R([vdupq_n_u32(0); 1]), a6));
					v62 = ib4f92f4c6d367b54(cx, fp.wrapping_add(12800), v57, a0, a1, a2, a3, v61, a7, a5);
					v64 = bsl_r(v57, ceq_r(v62, R([vdupq_n_u32(0); 1])), v55);
					v67 = v64;
					break 'b12;
				} else {
					v67 = v55;
					break 'b12;
				}
			}
			v68 = v67;
			v69 = and_r(v0, v68);
			v70 = any(&v69);
			if v70 {
				v72 = orr_r(a5, splat(1073741824u32 as u32));
				v74 = ib2af3a54f6073a00(cx, fp.wrapping_add(12800), v69, a0, a1, a2, v72, sub_r(R([vdupq_n_u32(0); 1]), a6), a8, a9, v54);
				v75 = bsl_r(v69, v74, v54);
				v37 = v75;
				break 'b3;
			} else {
				v37 = v54;
				break 'b3;
			}
		}
	}
	return v37;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d75390afe33e9a3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = add_r(splat(v23 as u32), mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 7] as u32);
			v38 = (words1(a2)[first(&v36) & 7] as u32);
			v39 = i30d46f862dc6f224(cx, fp.wrapping_add(3072), v36, a0, v37, v13, v38);
			v40 = bsl_w(v36, splat64(v39 as u64), v29);
			v41 = bic_r(v27, v36);
			(v27, v28, v29) = (v41, v36, v40);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d83d61847d5a696(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v11: R<2>;
	v0 = k;
	v5 = id603fd89e6e2b108(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	v7 = (fp as u64).wrapping_add(6400);
	v8 = (fp as u64).wrapping_add(18432);
	ib98c7d81f1ec0611(cx, fp.wrapping_add(9728), v0, a0, v5, v7.wrapping_sub(v8));
	v11 = iaeac84f1e04a0895(cx, fp.wrapping_add(9728), v0, v6, a2, a3);
	return v11;
}

/// `enc_sizes`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7da12cfeac72bd62(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v9: R<1>;
	let mut v28: u32;
	let mut v29: i64;
	let mut v31: i64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: i64;
	let mut v37: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v45: bool;
	let mut v50: bool;
	let mut v48: bool;
	let mut v52: u64;
	let mut v56: i64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u64;
	let mut v71: u64;
	let mut v73: i64;
	let mut v74: i64;
	let mut v76: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v102: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v92: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u32;
	let mut v124: u64;
	let mut v125: bool;
	let mut v127: u64;
	let mut v135: u64;
	let mut v133: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v148: u64;
	let mut v141: u64;
	let mut v146: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u64;
	let mut v161: u64;
	let mut v164: u32;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v176: u64;
	let mut v182: u64;
	let mut v184: u64;
	let mut v189: u64;
	let mut v194: u64;
	let mut v195: u64;
	let mut v200: u64;
	let mut v201: u64;
	'b3: {
		v9 = k;
		v28 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0 as u64)) as *const i64).read_unaligned();
		v31 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v32 = a0.wrapping_add(40u64);
		v33 = (((v32 as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v37 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v41 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v42 = (fp as u64).wrapping_add(3328);
		core::ptr::copy((a0 as u64) as *const u8, (v42 as u64) as *mut u8, 88);
		v44 = (fp as u64).wrapping_add(3416);
		v45 = (v28 == 0u32);
		if v45 {
			v50 = v45;
			break 'b3;
		} else {
			v48 = (v29 == v31);
			v50 = v48;
			break 'b3;
		}
	}
	'b6: {
		(((v44 as u64)) as *mut u8).write_unaligned((v50 as u8));
		v52 = v42.wrapping_add(96u64);
		if v45 {
			v56 = (0i64 as i64);
			break 'b6;
		} else {
			v56 = v29;
			break 'b6;
		}
	}
	v57 = (fp as u64).wrapping_add(11264);
	v58 = (fp as u64).wrapping_add(18432);
	i1e8dd18ce32e7a9d(cx, fp.wrapping_add(15872), v9, v28, v56, v57.wrapping_sub(v58));
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 64);
	if v50 {
		core::ptr::copy((v42 as u64) as *const u8, (a2 as u64) as *mut u8, 248);
		return ;
	} else {
		'b13: {
			v65 = a0.wrapping_add(56u64);
			v66 = (fp as u64).wrapping_add(14080);
			v67 = (fp as u64).wrapping_add(17408);
			i89e8214821db93dc(cx, fp.wrapping_add(15872), v9, v65, v32, v66.wrapping_sub(v67));
			v71 = (((v66.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v73 = (((v66.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
			v74 = (v33 as i64);
			v76 = (v74.wrapping_shr((63i64 as i64) as u32) == v35);
			v77 = (fp as u64).wrapping_add(3560);
			v78 = (!0u64);
			(((v77 as u64)) as *mut u64).write_unaligned(v78);
			v80 = (fp as u64).wrapping_add(3504);
			(((v80 as u64)) as *mut u32).write_unaligned(64u32);
			v82 = (fp as u64).wrapping_add(3512);
			(((v82 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			if ((v73 == (0i64 as i64))) {
				if v76 {
					v88 = (v71.leading_zeros() as u64);
					v90 = 64u32.wrapping_sub(((v88 as u32)));
					(((v80 as u64)) as *mut u32).write_unaligned(v90);
					v92 = (v28 as u64);
					v97 = v92.wrapping_mul(((v90 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
					(((v77 as u64)) as *mut u64).write_unaligned(v97);
					(((v82 as u64)) as *mut i64).write_unaligned(v74);
					v102 = v97;
					break 'b13;
				} else {
					v102 = v78;
					break 'b13;
				}
			} else {
				v102 = v78;
				break 'b13;
			}
		}
		'b16: {
			v103 = (fp as u64).wrapping_add(3488);
			v104 = (v31 as u64);
			v105 = (v29 as u64);
			v107 = (v104.wrapping_sub(v105).leading_zeros() as u64);
			v109 = 64u32.wrapping_sub(((v107 as u32)));
			(((v103 as u64)) as *mut u32).write_unaligned(v109);
			v111 = (fp as u64).wrapping_add(3520);
			v112 = (v28 as u64);
			v113 = (v109 as u64);
			v117 = v112.wrapping_mul(v113).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			(((v111 as u64)) as *mut u64).write_unaligned(v117);
			v119 = (fp as u64).wrapping_add(3492);
			v120 = (v112.leading_zeros() as u64);
			v122 = 64u32.wrapping_sub(((v120 as u32)));
			(((v119 as u64)) as *mut u32).write_unaligned(v122);
			v124 = (fp as u64).wrapping_add(3528);
			v125 = (v37 > a1);
			if v125 {
				v127 = v78.checked_div(4u64).unwrap_or(0);
				v135 = v127;
				break 'b16;
			} else {
				v133 = (((((v37 as u64)).wrapping_mul(v113)).wrapping_add(63u64)).checked_div(64u64).unwrap_or(0)).wrapping_add(1u64);
				v135 = v133;
				break 'b16;
			}
		}
		'b19: {
			(((v124 as u64)) as *mut u64).write_unaligned(v135);
			v137 = (fp as u64).wrapping_add(3536);
			if v125 {
				v139 = v78.checked_div(4u64).unwrap_or(0);
				v148 = v139;
				break 'b19;
			} else {
				v141 = (v37 as u64);
				v146 = v141.wrapping_mul(((v122 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v148 = v146;
				break 'b19;
			}
		}
		'b22: {
			(((v137 as u64)) as *mut u64).write_unaligned(v148);
			v152 = v28.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v153 = (fp as u64).wrapping_add(3496);
			v156 = ((((v39 as u64)).wrapping_sub(v105)).leading_zeros() as u64);
			v158 = 64u32.wrapping_sub(((v156 as u32)));
			(((v153 as u64)) as *mut u32).write_unaligned(v158);
			v160 = (fp as u64).wrapping_add(3500);
			v161 = (v41.leading_zeros() as u64);
			v164 = 7u32.wrapping_add(64u32.wrapping_sub(((v161 as u32))));
			(((v160 as u64)) as *mut u32).write_unaligned(v164);
			v166 = (fp as u64).wrapping_add(3544);
			v168 = v41.checked_div(64u64).unwrap_or(0).wrapping_add(2u64);
			(((v166 as u64)) as *mut u64).write_unaligned(v168);
			v170 = (fp as u64).wrapping_add(3552);
			v171 = (v152 as u64);
			v176 = v171.wrapping_mul(((v158 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v182 = v176.wrapping_add(v171.wrapping_mul(((v164 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			(((v170 as u64)) as *mut u64).write_unaligned(v182);
			v184 = v135.wrapping_add(v148);
			if ((v184 < v117)) {
				v189 = v184;
				break 'b22;
			} else {
				v189 = v117;
				break 'b22;
			}
		}
		'b25: {
			if ((v102 < v189)) {
				v194 = v102;
				break 'b25;
			} else {
				v194 = v189;
				break 'b25;
			}
		}
		'b28: {
			v195 = v168.wrapping_add(v182);
			if ((v195 < v194)) {
				v200 = v195;
				break 'b28;
			} else {
				v200 = v194;
				break 'b28;
			}
		}
		v201 = (fp as u64).wrapping_add(3568);
		(((v201 as u64)) as *mut u64).write_unaligned(v200);
		core::ptr::copy((v42 as u64) as *const u8, (a2 as u64) as *mut u8, 248);
		return ;
	}
}

/// `wv_port`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7da92d5d07036177(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v33: u32;
	let mut v35: bool;
	let mut v37: u32;
	let mut v38: bool;
	let mut v41: bool;
	let mut v43: bool;
	let mut v44: bool;
	let mut v47: bool;
	let mut v49: bool;
	let mut v50: bool;
	let mut v53: bool;
	let mut v57: u32;
	'b3: {
		v1 = k;
		v15 = i30301b46d7b191fd(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3, a4, a5);
		v16 = a2.wrapping_add(324u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = id4db7cafcfdc378e(cx, fp.wrapping_add(3072), v1, a0, v24, a4);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((v33 as i32)) < (0i64 as i32));
		if v35 {
			v37 = i02af931f98c06bb8(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3, a4);
			v38 = (v37 == 4294967295u32);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v35;
			break 'b3;
		}
	}
	'b6: {
		if v41 {
			v43 = i33084e78f8138e49(cx, fp.wrapping_add(3072), v1, a0, v25);
			v44 = (!v43);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v41;
			break 'b6;
		}
	}
	'b9: {
		if v47 {
			v49 = ida988ace0bc172d4(cx, fp.wrapping_add(3072), v1, a0, v25);
			v50 = (!v49);
			v53 = v50;
			break 'b9;
		} else {
			v53 = v47;
			break 'b9;
		}
	}
	'b12: {
		if v53 {
			v57 = 2147483648u32;
			break 'b12;
		} else {
			v57 = 0u32;
			break 'b12;
		}
	}
	return ((v15 | v57));
}

/// `consolidate_xpasses_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7df71646984a5f52(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v93: R<1>;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v110: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: bool;
	let mut v127: u32;
	let mut v146: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u32;
	let mut v143: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7680), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v44)) {
					v65 = 0u32;
					'l8: loop {
						'b13: {
							v71 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v72 = a4.wrapping_add(v71);
							v73 = a5.wrapping_add(v71);
							v77 = v72.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v78 = (((v77 as u64)) as *const u32).read_unaligned();
							v79 = (v78 == 0u32);
							if v79 {
								v93 = splat(if v79 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v90 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 0u32);
									if v91 {
										v104 = splat(if v91 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v102 = bsl_r(v60, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
										v104 = v102;
										break 'b18;
									}
								}
								v105 = bsl_r(v60, v104, splat(if v79 { u32::MAX } else { 0 }));
								v93 = v105;
								break 'b13;
							}
						}
						'b19: {
							v94 = v93;
							v95 = and_r(v60, v94);
							v96 = any(&v95);
							if v96 {
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v95, v72, 0u32);
								v110 = v95;
								break 'b19;
							} else {
								v110 = v35;
								break 'b19;
							}
						}
						'b24: {
							v111 = bic_r(v60, v110);
							v112 = bic_r(v111, v59);
							v113 = any(&v112);
							if v113 {
								'b25: {
									v118 = a1.wrapping_add((((v65.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v121 = a2.wrapping_add(((v65.wrapping_mul(v49) as u64)));
									v122 = i573cf05e68b00b9d(cx, fp.wrapping_add(20480), v112, v50, v118, v121, v72, v73);
									if v122 {
										v127 = 1u32;
										break 'b25;
									} else {
										v127 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v77 as u64)) as *mut u32).write_unaligned(v127);
									if v122 {
										v133 = v72.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v134 = (((v133 as u64)) as *const u32).read_unaligned();
										(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v122 {
										v140 = ieba900b2eaf22d9b(cx, fp.wrapping_add(20480), v112, v50, v118, v121, v72, v73);
										v143 = v140;
										break 'b37;
									} else {
										v143 = 0u32;
										break 'b37;
									}
								}
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v112, v72, v143);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v61 {
							v146 = v65.wrapping_add(1u32);
							if v61 {
								if ((v146 < v44)) {
									v65 = v146;
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v61 {
			if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `work_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e58f0dc5a9ddae0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v1: R<1>;
	let mut v24: u32;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	v1 = k;
	v24 = (!63u32);
	v27 = a0.wrapping_add(((((623u32 & v24)) as u64)));
	v30 = a1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v31 = 4u32.wrapping_mul(a1);
	v34 = (64u32.wrapping_add(v31).wrapping_add(63u32) & v24);
	v37 = (v34.wrapping_add(v31).wrapping_add(63u32) & v24);
	v40 = (v37.wrapping_add(v31).wrapping_add(63u32) & v24);
	v42 = 4u32.wrapping_mul(v30.wrapping_add(1u32));
	v45 = (v40.wrapping_add(v42).wrapping_add(63u32) & v24);
	v48 = (v45.wrapping_add(v42).wrapping_add(63u32) & v24);
	v51 = (v48.wrapping_add(v31).wrapping_add(63u32) & v24);
	v54 = (v51.wrapping_add(v31).wrapping_add(63u32) & v24);
	v57 = (v54.wrapping_add(v31).wrapping_add(63u32) & v24);
	v59 = 4u32.wrapping_mul(a1.wrapping_add(1u32));
	v62 = (v57.wrapping_add(v59).wrapping_add(63u32) & v24);
	v65 = (v62.wrapping_add(v31).wrapping_add(63u32) & v24);
	v68 = (v65.wrapping_add(v59).wrapping_add(63u32) & v24);
	v69 = (fp as u64).wrapping_add(3072);
	v70 = a2.wrapping_add(v69);
	(((v70.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v27);
	(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v70.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v30);
	(((v70.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(64u32);
	(((v70.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v34);
	(((v70.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v37);
	(((v70.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v40);
	(((v70.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v45);
	(((v70.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v48);
	(((v70.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v51);
	(((v70.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v54);
	(((v70.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v57);
	(((v70.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v62);
	(((v70.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v65);
	(((v70.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v68);
	return ;
}

