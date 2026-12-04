//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `order_seal_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4556ec68b928515(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a3)[first(&v0)] as u64);
		v16 = eq64(a3, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = fla(cx.fp as u64 + 7424, 144);
				v22 = fla(cx.fp as u64 + 12032, 144);
				v23 = any(&v13);
				if v23 {
					i19f38aa96d30bec1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
					v30 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				} else {
					i775841d21b379631(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v10, a1, a2);
					v34 = fla(cx.fp as u64 + 31744, 144);
					cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
			v39 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v40 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, splat(v39 as u32));
			v41 = fla(cx.fp as u64 + 7560, 144);
			v42 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
			v43 = v42;
			v44 = bic_r(v0, v43);
			v45 = bsl_r(v44, splat(1u32 as u32), splat(0u32 as u32));
			v27 = v45;
			break 'b5;
		} else {
			v25 = ia30761fdbb4f36ca(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, v14, a4, a5);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `rel_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib48b9aef8a6e4c15(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: bool) -> R<1> {
	let mut v4: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v95: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v114: R<1>;
	let mut v120: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v122: R<1>;
	let mut v142: R<1>;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
		v26 = cgt_r(v24, splat(1u32 as u32));
		v27 = bic_r(v4, v26);
		v28 = bsl_r(v27, splat(1u32 as u32), v24);
		if ((a4 > 16u32)) {
			v33 = a4;
			break 'b3;
		} else {
			v33 = 16u32;
			break 'b3;
		}
	}
	'b7: {
		v35 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = i43def261913ab84d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(v51, v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v62 = add_r(v35, mul_r(splat(16u32 as u32), v51));
							{ let i = words1(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v76 = bsl_r(v71, add_r(v51, splat(1u32 as u32)), v51);
								(v50, v51) = (v71, v76);
								continue 'l6;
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
				'b19: {
					if v44 {
						if ((0u32 < v36)) {
							v79 = 0u32;
							'l20: loop {
								v80 = add_r(v37, splat(v79 as u32));
								{ let i = words1(v80); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v95 = v79.wrapping_add(8u32);
									if v44 {
										if ((v95 < v36)) {
											v79 = v95;
											continue 'l20;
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
					} else {
						break 'b19;
					}
				}
				'b27: {
					i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v104 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v106 = ceq_r(v104, splat(4294967295u32 as u32));
						v107 = and_r(v43, v106);
						v108 = orr_r(v42, v107);
						v109 = bic_r(v43, v108);
						v110 = any(&v109);
						if v110 {
							(v118, v119) = (v109, splat(0u32 as u32));
							'l30: loop {
								'b37: {
									v120 = any(&v118);
									if v120 {
										v127 = clt_r(v119, v28);
										v128 = and_r(v118, v127);
										v129 = any(&v128);
										if v129 {
											v133 = add_r(v104, mul_r(splat(8u32 as u32), v119));
											{ let i = words1(v133); stj_u64(v128, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v137 = bic_r(v128, v108);
											v138 = any(&v137);
											if v138 {
												v142 = bsl_r(v137, add_r(v119, splat(1u32 as u32)), v119);
												(v118, v119) = (v137, v142);
												continue 'l30;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								}
								v122 = add_r(a3, splat(216u32 as u32));
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v109, a0, v122, v104, mul_r(splat(8u32 as u32), v24), 1u32);
								v113 = v109;
								break 'b27;
							}
						} else {
							v113 = v109;
							break 'b27;
						}
					} else {
						v113 = v43;
						break 'b27;
					}
				}
				v114 = bsl_r(v113, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v114;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `merge_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4955e8fbfeb6774(cx: Cx) {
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
	iea14dad7916d4b33(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4a47c8dbde396a9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `probe_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4b4a9fedea8d699(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: i64;
	let mut v31: i64;
	let mut v29: i64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v51: i64;
	'b7: {
		v2 = k;
		v15 = a0.wrapping_add(176u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((v16 == 0u64)) {
			if ((a1 == 0u32)) {
				v26 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v31 = v26;
				break 'b7;
			} else {
				v29 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v31 = v29;
				break 'b7;
			}
		} else {
			v21 = a0.wrapping_add(300u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((v22 != 4294967295u32)) {
				v33 = (((v15 as u64)) as *const u64).read_unaligned();
				v34 = (((v21 as u64)) as *const u32).read_unaligned();
				v39 = (((v33.wrapping_add(((v34.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const i64).read_unaligned();
				v31 = v39;
				break 'b7;
			} else {
				v41 = (((v15 as u64)) as *const u64).read_unaligned();
				v43 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
				v45 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
				v51 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v2, v41, v43, ((((v45.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
				v31 = v51;
				break 'b7;
			}
		}
	}
	return v31;
}

/// `member_kill`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4d172eda33d2b1a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v40: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v84: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v86: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = ibc76f91b322d8604(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v3, v19, 0u32, add_r(splat(v28 as u32), a2), 1u32, 0u64);
			v32 = lo::<1, 2>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = i1e6ecc623586b89d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = i3273add54b1f5b3e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v37, v20, a2);
					v44 = bsl_r(v37, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v35);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v35;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = bic_r(v3, v49);
			v51 = any(&v50);
			if v51 {
				v53 = fla(cx.fp as u64 + 8448, 368);
				v54 = fla(cx.fp as u64 + 20224, 368);
				iac10e25997a404e6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, a0, v22, v20, a2, v24);
				v56 = fla(cx.fp as u64 + 52224, 368);
				cpy(at((cx.fp as u64 + 20224), iota(0), 368), at((cx.fp as u64 + 52224), iota(0), 368), &v50, 368);
				cpy(at((cx.fp as u64 + 8448), iota(0), 368), at((cx.fp as u64 + 20224), iota(0), 368), &v50, 368);
				v59 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, v53);
				(v62, v63, v64, v65) = (v50, v59, v49, splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								(v81, v82, v83) = (v75, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
								'l15: loop {
									'b20: {
										v84 = any(&v81);
										if v84 {
											v97 = and_r(clt_r(v82, splat(v24 as u32)), v83);
											v98 = and_r(v81, v97);
											v99 = any(&v98);
											if v99 {
												v103 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v98, add64(v53, splat64(184u64 as u64)), v63, v82);
												v104 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v98, v20, a2, v82);
												v106 = bsl_r(v98, eq64(v103, v104), v83);
												v107 = bic_r(v98, v64);
												v108 = any(&v107);
												if v108 {
													v112 = bsl_r(v107, add_r(v82, splat(1u32 as u32)), v82);
													(v81, v82, v83) = (v107, v112, v106);
													continue 'l15;
												} else {
													v86 = v106;
													break 'b20;
												}
											} else {
												v86 = v83;
												break 'b20;
											}
										} else {
											v86 = v83;
											break 'b20;
										}
									}
									v87 = bic_r(v75, v64);
									v88 = v86;
									v89 = and_r(v87, v88);
									v90 = bsl_r(v89, v63, v65);
									v91 = orr_r(v64, v89);
									v92 = bic_r(v75, v91);
									v93 = any(&v92);
									if v93 {
										v115 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v92, v53);
										v116 = bsl_r(v92, v115, v63);
										(v62, v63, v64, v65) = (v92, v116, v91, v90);
										continue 'l9;
									} else {
										(v68, v69) = (v91, v90);
										break 'b14;
									}
								}
							} else {
								(v68, v69) = (v64, v65);
								break 'b14;
							}
						} else {
							(v68, v69) = (v64, v65);
							break 'b14;
						}
					}
					v70 = bic_r(v50, v68);
					v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
					v40 = v71;
					break 'b3;
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4f229a510a30cc4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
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
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = ife1f43cf1784de7f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `po_kind`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4f8a4612d653cda(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<1>;
	let mut v15: R<2>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = ib94d2d4cbda3e331(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v9, v14, 4u32);
	return v15;
}

/// `src_diff`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib536189a5ef826ce(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: i32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v88: R<1>;
	let mut v107: R<1>;
	'b5: {
		v2 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i32;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add64(a0, splat64(176u64 as u64));
				v18 = lda_u64(v17, v2);
				v20 = ne64(v18, splat64(0u64 as u64));
				v21 = and_r(v2, v20);
				v22 = any(&v21);
				if v22 {
					v28 = lda_u64(v17, v21);
					v30 = lda_u64(add64(v28, splat64(600u64 as u64)), v21);
					v36 = lda_u32(add64(v28, add64(v30, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v21);
					(v39, v40) = (v21, v36);
					break 'b6;
				} else {
					(v39, v40) = (v5, splat(v8 as u32));
					break 'b6;
				}
			}
			v41 = bic_r(v2, v39);
			v42 = any(&v41);
			if v42 {
				'b11: {
					v44 = fla(cx.fp as u64 + 7680, 80);
					v45 = fla(cx.fp as u64 + 7168, 4);
					v46 = fla(cx.fp as u64 + 7424, 1);
					v47 = fla(cx.fp as u64 + 10240, 80);
					v48 = (l64(a0)[first(&v41)] as u64);
					v50 = eq64(a0, splat64(v48 as u64));
					v51 = bic_r(v41, v50);
					v52 = (l64(v45)[first(&v41)] as u64);
					v54 = eq64(v45, splat64(v52 as u64));
					v55 = bic_r(v41, v54);
					v56 = orr_r(v51, v55);
					v57 = (l64(v46)[first(&v41)] as u64);
					v59 = eq64(v46, splat64(v57 as u64));
					v60 = bic_r(v41, v59);
					v61 = orr_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						i483b86730e6fd396(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, a0, a1, v45, v46);
						v66 = fla(cx.fp as u64 + 29696, 80);
						cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 29696), iota(0), 80), &v41, 80);
						break 'b11;
					} else {
						ief8be17ef2a063bf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, v48, a1, v52, v57);
						v70 = fla(cx.fp as u64 + 29696, 80);
						cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 29696), iota(0), 80), &v41, 80);
						break 'b11;
					}
				}
				'b16: {
					cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v41, 80);
					v74 = cne_r(ld_u8(((cx.fp as u64 + 7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
					v75 = v74;
					v76 = bic_r(v41, v75);
					v77 = any(&v76);
					if v77 {
						'b17: {
							v79 = fla(cx.fp as u64 + 7744, 80);
							v80 = cne_r(ld_u8(((cx.fp as u64 + 7744)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
							v81 = v80;
							v82 = and_r(v76, v81);
							v83 = bic_r(v76, v81);
							v84 = any(&v82);
							if v84 {
								v90 = ld_u64(((cx.fp as u64 + 7680)) as *const u8, iota(0), 80);
								v91 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(8 * r))));
								v92 = fla(cx.fp as u64 + 7724, 80);
								v93 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
								v94 = sub_r(v91, v93);
								v96 = lda_u64(add64(v90, splat64(600u64 as u64)), v82);
								v102 = lda_u32(add64(v90, add64(v96, cat_w(mul_r(splat(4u32 as u32), v94), R([vdupq_n_u32(0); 1])))), v82);
								v105 = v102;
								break 'b17;
							} else {
								v105 = splat(v8 as u32);
								break 'b17;
							}
						}
						v107 = bsl_r(v76, bsl_r(v83, splat((1i64 as i32) as u32), v105), splat((-1i64 as i32) as u32));
						v87 = v107;
						break 'b16;
					} else {
						v87 = splat((-1i64 as i32) as u32);
						break 'b16;
					}
				}
				v88 = bsl_r(v41, v87, v40);
				v26 = v88;
				break 'b5;
			} else {
				v26 = v40;
				break 'b5;
			}
		} else {
			v24 = ie3ad88e6ee72564f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5438bb704f2251a(cx: Cx) {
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
	ie2bf68f1f26be5b4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `state_layers`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5669ecf1d376eef(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a2)[first(&v1)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28) = (v1, splat(a1 as u32), splat(0u32 as u32));
			'l3: loop {
				v29 = any(&v26);
				if v29 {
					v31 = cne_r(v27, splat(4294967295u32 as u32));
					v34 = and_r(v31, clt_r(v28, splat(65u32 as u32)));
					v35 = and_r(v26, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v40 = bsl_r(v35, add_r(v28, splat(1u32 as u32)), v28);
							v43 = add64(a2, mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
							v44 = fla(cx.fp as u64 + 6656, 80);
							v45 = (l64(a0)[first(&v35)] as u64);
							v47 = eq64(a0, splat64(v45 as u64));
							v48 = bic_r(v35, v47);
							v49 = any(&v48);
							if v49 {
								ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, a0, v27);
								v53 = fla(cx.fp as u64 + 18432, 80);
								cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v35, 80);
								break 'b11;
							} else {
								i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, v45, v27);
								v57 = fla(cx.fp as u64 + 18432, 80);
								cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v35, 80);
								break 'b11;
							}
						}
						cpy(l64(v43), at((cx.fp as u64 + 6656), iota(0), 80), &v35, 80);
						if v36 {
							v67 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v40, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), splat64(52u64 as u64)), v35);
							v68 = bsl_r(v35, v67, v27);
							(v26, v27, v28) = (v35, v68, v40);
							continue 'l3;
						} else {
							v24 = v40;
							break 'b4;
						}
					} else {
						v24 = v28;
						break 'b4;
					}
				} else {
					v24 = v28;
					break 'b4;
				}
			}
		} else {
			v22 = iad9f006a8082243c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, v14);
			v24 = splat(v22 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `wv_present`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5677be681055cf2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v124: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v197: R<1>;
	let mut v221: R<1>;
	'b5: {
		v3 = k;
		v28 = (l64(a0)[first(&v3)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = (l64(a1)[first(&v3)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(a2)[first(&v3)] as u64);
		v39 = eq64(a2, splat64(v37 as u64));
		v40 = bic_r(v3, v39);
		v41 = orr_r(v36, v40);
		v42 = any(&v41);
		if v42 {
			v50 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v3);
			v51 = sub_r(v50, splat(1u32 as u32));
			v52 = i0f4fb58d71d2573b(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, a1, a3, a5, a6, v51);
			v53 = add64(a2, splat64(44u64 as u64));
			v54 = lda_u32(v53, v3);
			v55 = ceq_r(v54, splat(4u32 as u32));
			v56 = v55;
			v57 = and_r(v3, v56);
			v58 = add64(a2, splat64(36u64 as u64));
			v59 = lda_u32(v58, v57);
			v61 = and_r(v55, ceq_r(v59, splat(1u32 as u32)));
			v62 = v61;
			v63 = and_r(v3, v62);
			v64 = add64(a2, splat64(40u64 as u64));
			v65 = lda_u32(v64, v63);
			v69 = and_r(v61, lt64s(cat_w(v65, R([vdupq_n_u32(0); 1])), v52));
			v70 = and_r(v3, v69);
			v71 = bic_r(v3, v70);
			v72 = any(&v71);
			if v72 {
				v78 = lda_u32(v53, v71);
				v79 = ceq_r(v78, splat(4u32 as u32));
				v80 = v79;
				v81 = and_r(v71, v80);
				v82 = lda_u32(v58, v81);
				v84 = and_r(v79, ceq_r(v82, splat(1u32 as u32)));
				v85 = v84;
				v86 = and_r(v71, v85);
				v87 = lda_u32(v64, v86);
				v90 = and_r(v84, eq64(v52, cat_w(v87, R([vdupq_n_u32(0); 1]))));
				(v93, v94) = (v71, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v95 = any(&v93);
						if v95 {
							v108 = clt_r(v94, v51);
							v109 = and_r(v93, v108);
							v110 = any(&v109);
							if v110 {
								v113 = fla(cx.fp as u64 + 9472, 128);
								v116 = add64(v113, mul64(cat_w(v94, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
								v117 = i0f4fb58d71d2573b(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v109, a0, a1, a3, a5, a6, v94);
								sta_u64(v116, v109, v117);
								v119 = bic_r(v109, v70);
								v120 = any(&v119);
								if v120 {
									v124 = bsl_r(v119, add_r(v94, splat(1u32 as u32)), v94);
									(v93, v94) = (v119, v124);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v97 = fla(cx.fp as u64 + 9472, 128);
					v98 = i01ca9b91ff56f488(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v71, a0, a1, a2, a4, v97, v51);
					v100 = ceq_r(v98, splat(0u32 as u32));
					v101 = and_r(v71, v100);
					v102 = bsl_r(v101, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v103 = orr_r(v70, v101);
					v104 = bic_r(v71, v103);
					v105 = any(&v104);
					if v105 {
						v129 = cne_r(and_r(v98, splat(2147483648u32 as u32)), splat(0u32 as u32));
						v130 = and_r(v104, v129);
						v132 = bsl_r(v130, ceq_r(v90, R([vdupq_n_u32(0); 1])), v102);
						v133 = orr_r(v103, v130);
						v134 = bic_r(v104, v133);
						v135 = any(&v134);
						if v135 {
							'b20: {
								v139 = sub_r(and_r(v98, splat(268435455u32 as u32)), splat(1u32 as u32));
								v140 = a7;
								v141 = and_r(v134, v140);
								v142 = any(&v141);
								if v142 {
									v146 = lda_u64(add64(a2, splat64(8u64 as u64)), v141);
									v151 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v141);
									v153 = bsl_r(v141, cge_r(v139, v151), a7);
									v156 = v153;
									break 'b20;
								} else {
									v156 = a7;
									break 'b20;
								}
							}
							'b23: {
								v157 = v156;
								v158 = and_r(v134, v157);
								v159 = any(&v158);
								if v159 {
									v162 = lda_u64(add64(a2, splat64(8u64 as u64)), v158);
									v168 = lda_u32(add64(v162, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v158);
									v170 = bsl_r(v158, clt_r(v139, v168), v156);
									v173 = v170;
									break 'b23;
								} else {
									v173 = v156;
									break 'b23;
								}
							}
							'b28: {
								v174 = v173;
								v175 = and_r(v134, v174);
								v176 = any(&v175);
								if v176 {
									'b29: {
										v178 = lda_u32(v53, v175);
										v179 = ceq_r(v178, splat(2u32 as u32));
										v180 = v179;
										v181 = and_r(v175, v180);
										v182 = lda_u32(v58, v181);
										v184 = and_r(v179, ceq_r(v182, splat(1u32 as u32)));
										v185 = v184;
										v186 = and_r(v175, v185);
										v188 = lda_u32(add64(a2, splat64(32u64 as u64)), v186);
										v190 = and_r(v184, cne_r(v188, splat(0u32 as u32)));
										v191 = v190;
										v192 = bic_r(v175, v191);
										v193 = any(&v192);
										if v193 {
											v199 = lda_u64(a2, v192);
											v201 = lda_u32(add64(a2, splat64(24u64 as u64)), v192);
											v206 = lda_u32(add64(v199, mul64(cat_w(add_r(v201, a4), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v192);
											v207 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v192, a0, v206);
											v209 = lda_u64(add64(v207, splat64(600u64 as u64)), v192);
											v215 = lda_u32(add64(v207, add64(v209, cat_w(mul_r(splat(4u32 as u32), v139), R([vdupq_n_u32(0); 1])))), v192);
											v217 = bsl_r(v192, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v215.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v190);
											v220 = v217;
											break 'b29;
										} else {
											v220 = v190;
											break 'b29;
										}
									}
									v221 = bsl_r(v175, v220, v173);
									v196 = v221;
									break 'b28;
								} else {
									v196 = v173;
									break 'b28;
								}
							}
							v197 = bsl_r(v134, v196, v132);
							v76 = v197;
							break 'b5;
						} else {
							v76 = v132;
							break 'b5;
						}
					} else {
						v76 = v102;
						break 'b5;
					}
				}
			} else {
				v76 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v74 = i4522e4565768779d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v28, v32, v37, a3, a4, a5, a6, a7);
			v76 = v74;
			break 'b5;
		}
	}
	return v76;
}

/// `consolidate_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib58cafd7dad140de(cx: Cx) {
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
	ibf69509bd1304844(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_digests_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib58fe099d8307607(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	'b3: {
		v3 = k;
		v11 = fla(cx.fp as u64 + 7424, 216);
		v12 = fla(cx.fp as u64 + 14336, 216);
		i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, true);
		v14 = fla(cx.fp as u64 + 46080, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v17 = fla(cx.fp as u64 + 21248, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v19);
		v21 = fla(cx.fp as u64 + 7636, 216);
		v22 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v23 = fla(cx.fp as u64 + 23296, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v20, v22);
			v34 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v38);
		v40 = fla(cx.fp as u64 + 26112, 64);
		cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v42 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v3);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
			v51 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
			v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v47);
			v57 = bsl_r(v47, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v53, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), splat(0u32 as u32));
			v60 = v57;
			break 'b6;
		} else {
			v60 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v60;
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5a60f2c3e7a8eb6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v2)] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i9b2e6d746c9de7e4(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v28 = ne64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
			v29 = bic_r(v2, v28);
			v30 = any(&v29);
			if v30 {
				v37 = lo::<1, 2>(shr64(v25, (1u64 as u32) % 64));
				v39 = clt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v29, v39);
				v42 = bsl_r(v29, bsl_r(v40, v37, splat(1u32 as u32)), splat(1u32 as u32));
				v34 = v42;
				break 'b5;
			} else {
				v34 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v32 = i5f4716e507afe359(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, v18, a3);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `po_price`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5b84f2559bea712(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v171: R<1>;
	let mut v174: R<2>;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v214: R<1>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v23 = fla(cx.fp as u64 + 9472, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v25 = fla(cx.fp as u64 + 9480, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v27 = fla(cx.fp as u64 + 9488, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v29 = fla(cx.fp as u64 + 9496, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v31 = fla(cx.fp as u64 + 9504, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v33 = fla(cx.fp as u64 + 9512, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v35 = fla(cx.fp as u64 + 9516, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v37 = i3fd960472ed44aa2(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v38 = fla(cx.fp as u64 + 11264, 4);
		v39 = i513eb84b1df6746f(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2, a3, v38);
		v40 = add64(a1, splat64(16u64 as u64));
		v41 = lda_u64(v40, v3);
		v42 = add64(a1, splat64(56u64 as u64));
		v43 = lda_u32(v42, v3);
		v44 = add_r(v43, splat(1448u32 as u32));
		v49 = lda_u32(add64(v41, cat_w(add_r(v44, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
		v50 = ceq_r(v49, v39);
		v51 = lda_u64(v40, v3);
		v52 = lda_u32(v42, v3);
		v53 = add_r(v52, splat(936u32 as u32));
		v58 = lda_u64(add64(v51, cat_w(add_r(v53, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
		v59 = i2653057454e44419(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v60 = ceq_r(v59, R([vdupq_n_u32(0); 1]));
		v61 = v60;
		v62 = and_r(v3, v61);
		v63 = any(&v62);
		if v63 {
			v65 = i546983b26bae2812(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v62, a0, a1, a2);
			v66 = lda_u64(a1, v62);
			v68 = lda_u32(add64(v66, splat64(424u64 as u64)), v62);
			v71 = bsl_r(v62, eq64(v65, cat_w(v68, R([vdupq_n_u32(0); 1]))), v60);
			v74 = v71;
			break 'b3;
		} else {
			v74 = v60;
			break 'b3;
		}
	}
	'b6: {
		v75 = v74;
		v76 = and_r(v3, v75);
		v77 = any(&v76);
		if v77 {
			{ let i = words1(iota(0)); stj_u32(v76, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v80 = v50;
			v81 = and_r(v76, v80);
			v82 = bic_r(v76, v80);
			v84 = lt64(v58, splat64(65536u64 as u64));
			v85 = bic_r(v81, v84);
			{ let i = words1(iota(0)); stj_u64(v76, bsl_w(v82, splat64(65536u64 as u64), bsl_w(v85, splat64(65536u64 as u64), v58)), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v76, orr_r(bsl_r(v82, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v92 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
			{ let i = words1(iota(0)); stj_u64(v76, v92, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v94 = fla(cx.fp as u64 + 14336, 48);
			cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v76, 48);
			v98 = v76;
			break 'b6;
		} else {
			v98 = v15;
			break 'b6;
		}
	}
	v99 = bic_r(v3, v98);
	v100 = any(&v99);
	if v100 {
		'b11: {
			v102 = fla(cx.fp as u64 + 12544, 4);
			v103 = fla(cx.fp as u64 + 12800, 4);
			v104 = icc1cf87ac40175fa(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v99, a0, a1, a2, v102, v103);
			v105 = ceq_r(v104, splat(4294967295u32 as u32));
			v106 = v105;
			v107 = and_r(v99, v106);
			v108 = any(&v107);
			if v108 {
				v111 = lda_u64(a1, v107);
				v112 = i8cda7d07c573549e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, a0, a1, a2);
				v113 = i3fd960472ed44aa2(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, a0, a1, a2);
				v114 = i9a7c904f268fd79a(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, v111, v112, v113);
				v116 = bsl_r(v107, cne_r(v114, splat(4294967295u32 as u32)), v105);
				v119 = v116;
				break 'b11;
			} else {
				v119 = v105;
				break 'b11;
			}
		}
		v120 = v119;
		v121 = and_r(v99, v120);
		v122 = fla(cx.fp as u64 + 14336, 48);
		cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v121, 48);
		v124 = orr_r(v98, v121);
		v125 = bic_r(v99, v124);
		v126 = any(&v125);
		if v126 {
			'b18: {
				v128 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(8 * r))));
				v130 = cne_r(v128, splat(4294967295u32 as u32));
				v131 = and_r(v125, v130);
				v132 = bic_r(v125, v130);
				v133 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(8 * r))));
				v134 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12544)) as *const u32).add(8 * r))));
				v135 = bsl_r(v132, v134, v133);
				v136 = fla(cx.fp as u64 + 11520, 4);
				v137 = i8e9b3ea99df132b5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, v37, v39, v136);
				{ let i = words1(iota(0)); stj_u32(v125, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v139 = i93c5f9fc8bd39113(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, a0, v135, splat64(0u64 as u64), splat(0u32 as u32));
				{ let i = words1(iota(0)); stj_u64(v125, v139, |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v141 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(8 * r))));
				v143 = id32d7ae4e3b89ce0(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, a0, v135, v137, v141, add64(v23, splat64(32u64 as u64)));
				{ let i = words1(iota(0)); stj_u64(v125, v143, |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v145 = i2653057454e44419(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v125, a0, a1, a2);
				v147 = ceq_r(v145, R([vdupq_n_u32(0); 1]));
				v148 = and_r(v125, v147);
				v149 = any(&v148);
				if v149 {
					'b19: {
						{ let i = words1(iota(0)); stj_u64(v148, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words1(iota(0)); stj_u32(v148, splat(5u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v154 = v50;
						v155 = and_r(v148, v154);
						v156 = any(&v155);
						if v156 {
							v164 = lt64(v58, splat64(65536u64 as u64));
							v165 = bic_r(v155, v164);
							{ let i = words1(iota(0)); stj_u64(v155, bsl_w(v165, splat64(65536u64 as u64), v58), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words1(iota(0)); stj_u32(v155, splat(7u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v171 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u32(v148, orr_r(v171, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v174 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v148, v174, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v148, 48);
					v177 = orr_r(v124, v148);
					v159 = v177;
					break 'b18;
				} else {
					v159 = v124;
					break 'b18;
				}
			}
			v160 = bic_r(v125, v159);
			v161 = any(&v160);
			if v161 {
				'b26: {
					v179 = ld_u64(((cx.fp as u64 + 9496)) as *const u8, iota(0), 48);
					v180 = fla(cx.fp as u64 + 13568, 4);
					v181 = ib8711c2b2885aa93(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v160, a0, a1, a2, v135, v39, v179, v180);
					v182 = v50;
					v183 = bic_r(v160, v182);
					{ let i = words1(iota(0)); stj_u64(v160, bsl_w(v183, v181, v58), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v186 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13568)) as *const u32).add(8 * r))));
					{ let i = words1(iota(0)); stj_u32(v160, bsl_r(v183, v186, splat(7u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v189 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(8 * r))));
					v191 = cne_r(v189, splat(0u32 as u32));
					v192 = and_r(v160, v191);
					v193 = any(&v192);
					if v193 {
						'b27: {
							v196 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
							v198 = lt64(splat64(65536u64 as u64), v196);
							v199 = and_r(v192, v198);
							v200 = any(&v199);
							if v200 {
								{ let i = words1(iota(0)); stj_u64(v199, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v214 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
						{ let i = words1(iota(0)); stj_u32(v192, orr_r(v214, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v203 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v160, v203, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v205 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(8 * r))));
					v207 = cne_r(v205, splat(0u32 as u32));
					v208 = bic_r(v160, v207);
					v209 = any(&v208);
					if v209 {
						v218 = i2951e0e48174d3fd(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v208, a0, a1, a2, a3, v181);
						v219 = bsl_w(v208, v218, splat64(18446744073709551615u64 as u64));
						v222 = v219;
						break 'b30;
					} else {
						v222 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v224 = ne64(v222, splat64(18446744073709551615u64 as u64));
					v225 = and_r(v160, v224);
					v226 = any(&v225);
					if v226 {
						{ let i = words1(iota(0)); stj_u64(v225, v222, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v160, 48);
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

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib61f7b50331d2028(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	'b5: {
		v4 = k;
		v15 = (l64(a0)[first(&v4)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v4, v17);
		v19 = (l64(a3)[first(&v4)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				if ((((v27.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v37 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v38 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v37 as u32));
					v40 = lda_u32(add64(v38, splat64(320u64 as u64)), v4);
					v41 = add_r(splat(320u32 as u32), v40);
					v43 = lda_u32(add64(v38, splat64(616u64 as u64)), v4);
					v45 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v41, v43).0[r], vdupq_n_s32(-2))));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = cgt_r(v48, splat(0u32 as u32));
			v51 = and_r(v4, v50);
			v52 = bsl_r(v51, v48, splat(0u32 as u32));
			v34 = v52;
			break 'b5;
		} else {
			v32 = i82141349528a2365(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v15, a1, a2, v19, a4, a5);
			v34 = splat(v32 as u32);
			break 'b5;
		}
	}
	return v34;
}

/// `sk_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib627b372fdb7fa2a(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v8: u8;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u8;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: u8;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b5: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u8;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(8u64 as u64));
				v17 = lda_u32(v16, v2);
				v19 = lda_u32(add64(a0, splat64(12u64 as u64)), v2);
				v21 = cge_r(v17, v19);
				v22 = and_r(v2, v21);
				v23 = any(&v22);
				if v23 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v22, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					(v33, v34) = (v22, 0u8);
					break 'b6;
				} else {
					(v33, v34) = (v4, v8);
					break 'b6;
				}
			}
			v35 = bic_r(v2, v33);
			v36 = any(&v35);
			if v36 {
				v38 = lda_u64(a0, v35);
				v39 = lda_u32(v16, v35);
				sta_u32(v16, v35, add_r(v39, splat(1u32 as u32)));
				v44 = lda_u8(add64(v38, cat_w(v39, R([vdupq_n_u32(0); 1]))), v35);
				v45 = bsl_r(v35, v44, splat(v34 as u32));
				v27 = v45;
				break 'b5;
			} else {
				v27 = splat(v34 as u32);
				break 'b5;
			}
		} else {
			v25 = i1a290e22f3b18bfb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `wave_retract_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib64bd6c0a412a1cb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v54 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v77 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v100 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib651098b13ec34c8(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v61: u64;
	let mut v70: R<2>;
	let mut v80: R<2>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v89: u32;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v107: R<2>;
	let mut v99: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v121: R<2>;
	let mut v116: u32;
	let mut v119: u32;
	let mut v124: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v122: R<2>;
	let mut v138: u32;
	let mut v140: u32;
	let mut v145: u32;
	let mut v147: i32;
	let mut v148: u32;
	let mut v149: bool;
	let mut v151: u32;
	let mut v133: u32;
	let mut v153: u32;
	let mut v157: u32;
	let mut v155: u32;
	let mut v134: bool;
	let mut v175: u32;
	let mut v179: R<2>;
	let mut v159: u32;
	let mut v163: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v165: u32;
	let mut v166: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v22 = (a3 as u64);
		v24 = (((a2 & 63u32)) as u64);
		v27 = (v22.wrapping_shr(v24 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v29 = 63u32.wrapping_sub(((v27 as u32)));
		v35 = v22.wrapping_sub(1u64.wrapping_shl(((((v29 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v24 as u32));
		v36 = a2.wrapping_add(v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = v36.wrapping_add(v37);
		v39 = (v38 & 63u32);
		v42 = (v35.wrapping_shr(((v39 as u64)) as u32) as u32);
		v44 = v29.wrapping_shl(2u32 as u32).wrapping_add(v42);
		if ((v39 < 32u32)) {
			v48 = 1u32.wrapping_shl(((v38 & 31u32)) as u32);
			v51 = v48;
			break 'b3;
		} else {
			v51 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v53 = v51.wrapping_add(((18446744073709551615u64 as u32)));
		v55 = (((v35 as u32)) & v53);
		v61 = (((a0.wrapping_add(((a1.wrapping_add(v44.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v61 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v70 = i08d805556ce46720(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, splat(a1.wrapping_add(((((v61 as u32)) & v37))) as u32), splat(v55 as u32));
			v80 = v70;
			break 'b6;
		} else {
			'b11: {
				v74 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v75 = ife1f43cf1784de7f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, splat(a1 as u32), splat(a2 as u32), splat(a3 as u32));
				if ((((((v74 == 4u32)) as i32)) != (0i64 as i32))) {
					'b12: {
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v75), 1);
						v85 = cat_w(v84, R([vdupq_n_u32(0); 1]));
						v89 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((((v89 == 0u32)) as i32)) != (0i64 as i32))) {
							v107 = v85;
							break 'b12;
						} else {
							'b15: {
								if ((((((v89 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
									v111 = sx64(v84);
									v121 = v111;
									break 'b15;
								} else {
									v116 = a1.wrapping_add((((((v89 as i32)) as u32)).wrapping_shl(3u32 as u32)));
									v119 = (((a0.wrapping_add(((v116 as u64))) as u64)) as *const u32).read_unaligned();
									(v124, v125, v126, v127, v128) = (0u32, v119, v10, v10, v10);
									'l16: loop {
										'b21: {
											if ((((((v124 < v125)) as i32)) != (0i64 as i32))) {
												'b22: {
													v138 = v124.wrapping_add(v125.wrapping_sub(v124).wrapping_shr(1u32 as u32));
													v140 = if any(&v4) { v138.wrapping_shl(3u32 as u32) } else { v126 };
													v145 = (((a0.wrapping_add(((v116.wrapping_add(v140).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v147 = (((v145 <= a3)) as i32);
													v148 = v138.wrapping_add(1u32);
													v149 = (v147 != (0i64 as i32));
													if v149 {
														v153 = if any(&v4) { v148 } else { v127 };
														v157 = v153;
														break 'b22;
													} else {
														v155 = if any(&v4) { v124 } else { v127 };
														v157 = v155;
														break 'b22;
													}
												}
												'b27: {
													if v149 {
														v159 = if any(&v4) { v125 } else { v128 };
														v163 = v159;
														break 'b27;
													} else {
														v161 = if any(&v4) { v138 } else { v128 };
														v163 = v161;
														break 'b27;
													}
												}
												v164 = if any(&v4) { v157 } else { v124 };
												v165 = if any(&v4) { v163 } else { v125 };
												v166 = any(&v4);
												if v166 {
													(v124, v125, v126, v127, v128) = (v164, v165, v140, v157, v163);
													continue 'l16;
												} else {
													v133 = 0u32;
													break 'b21;
												}
											} else {
												v151 = if any(&v4) { v124 } else { 0u32 };
												v133 = v151;
												break 'b21;
											}
										}
										v134 = any(&v4);
										if v134 {
											v175 = (((a0.wrapping_add(((v116.wrapping_add(v133.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											v179 = bsl_w(v4, orr_r(splat64((((v175 as u64)).wrapping_shl(32u64 as u32)) as u64), v85), splat64(0u64 as u64));
											v121 = v179;
											break 'b15;
										} else {
											v121 = splat64(0u64 as u64);
											break 'b15;
										}
									}
								}
							}
							v122 = bsl_w(v4, v121, splat64(0u64 as u64));
							v107 = v122;
							break 'b12;
						}
					}
					v108 = bsl_w(v4, v107, splat64(0u64 as u64));
					v98 = v108;
					break 'b11;
				} else {
					v96 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v75), 1);
					v98 = v96;
					break 'b11;
				}
			}
			v99 = bsl_w(v4, v98, splat64(0u64 as u64));
			v80 = v99;
			break 'b6;
		}
	}
	return v80;
}

/// `wv_port`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6656c89c59325e9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b3: {
		v1 = k;
		v15 = idfa923f27bfe9909(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i0bc2f4c1a9b54129(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v28, a0, a1, a2, a3, a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `src_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6a3b947c84ec242(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: bool;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v40: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v108: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v77: R<1>;
	v0 = k;
	v8 = 0u32;
	v13 = false;
	v14 = mul_r(a4, splat(16u32 as u32));
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v14); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v14);
	v18 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
	v20 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v23 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v20), 1);
	v25 = add_r(v16, sub_r(a5, v18));
	v28 = clt_r(sub_r(a3, v16), v14);
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, add_r(v16, v14), a3);
	(v33, v34, v35, v36, v37) = (v0, v16, splat(v8 as u32), splat(if v13 { u32::MAX } else { 0 }), v25);
	'l1: loop {
		'b6: {
			v38 = any(&v33);
			if v38 {
				v43 = clt_r(v34, v31);
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					'b10: {
						v49 = ceq_r(v34, v18);
						v50 = and_r(v44, v49);
						v51 = bic_r(v44, v50);
						v52 = any(&v51);
						if v52 {
							v57 = clt_r(sub_r(v31, v34), a4);
							v58 = and_r(v51, v57);
							v59 = bic_r(v51, v57);
							v60 = bsl_r(v58, v31, v35);
							v62 = bsl_r(v59, add_r(v34, a4), v60);
							(v69, v70, v71, v72) = (v51, v34, v62, v36);
							'l9: loop {
								'b17: {
									v73 = any(&v69);
									if v73 {
										v80 = clt_r(v70, v71);
										v81 = and_r(v69, v80);
										v82 = any(&v81);
										if v82 {
											v86 = R(core::array::from_fn(|r| vshlq_u32(add_r(v70, v71).0[r], vdupq_n_s32(-1))));
											v88 = add_r(a2, mul_r(splat(4u32 as u32), v86));
											v91 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v88), 1);
											v92 = ida2176c1484ec52b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v81, a0, v91, v23);
											v93 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v92.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v94 = ceq_r(v92, splat((0i64 as i32) as u32));
											v98 = bsl_r(v81, orr_r(v93, and_r(v94, clt_r(v91, v23))), v72);
											v99 = v98;
											v100 = and_r(v81, v99);
											v101 = bic_r(v81, v99);
											v103 = bsl_r(v100, add_r(v86, splat(1u32 as u32)), v70);
											v104 = bsl_r(v101, v86, v71);
											(v69, v70, v71, v72) = (v81, v103, v104, v98);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v77 = bsl_r(v51, add_r(v37, sub_r(v70, v34)), v37);
								(v65, v66, v67) = (v62, v72, v77);
								break 'b10;
							}
						} else {
							(v65, v66, v67) = (v35, v36, v37);
							break 'b10;
						}
					}
					if v45 {
						v108 = bsl_r(v44, add_r(v34, a4), v34);
						(v33, v34, v35, v36, v37) = (v44, v108, v65, v66, v67);
						continue 'l1;
					} else {
						v40 = v67;
						break 'b6;
					}
				} else {
					v40 = v37;
					break 'b6;
				}
			} else {
				v40 = v37;
				break 'b6;
			}
		}
		return v40;
	}
}

/// `po_waits_on`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6da7282be877fb1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: bool, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v16: bool;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v147: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v143: R<1>;
	'b4: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v16 = false;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a1)[first(&v4)] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			(v33, v34, v35, v36) = (v4, splat(0u32 as u32), v12, splat(if v16 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = lda_u32(add64(a1, splat64(52u64 as u64)), v33);
						v47 = clt_r(v34, v45);
						v48 = and_r(v33, v47);
						v49 = any(&v48);
						if v49 {
							'b12: {
								v52 = ceq_r(v34, a2);
								v53 = v52;
								v54 = bic_r(v48, v53);
								if a4 {
									v61 = bsl_r(v54, eq64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v34, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
									v64 = v61;
									break 'b12;
								} else {
									v64 = splat(if a4 { u32::MAX } else { 0 });
									break 'b12;
								}
							}
							'b15: {
								v65 = orr_r(v52, v64);
								v66 = v65;
								v67 = bic_r(v48, v66);
								v68 = any(&v67);
								if v68 {
									v70 = i2653057454e44419(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v67, a0, a1, v34);
									v72 = bsl_r(v67, ceq_r(v70, R([vdupq_n_u32(0); 1])), v65);
									v75 = v72;
									break 'b15;
								} else {
									v75 = v65;
									break 'b15;
								}
							}
							'b20: {
								v76 = v75;
								v77 = and_r(v48, v76);
								v78 = bic_r(v48, v77);
								v79 = bic_r(v78, v35);
								v80 = any(&v79);
								if v80 {
									'b21: {
										v82 = a5;
										v83 = and_r(v79, v82);
										v84 = any(&v83);
										if v84 {
											v92 = i8cda7d07c573549e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v83, a0, a1, v34);
											v94 = eq64(v92, a6);
											v95 = and_r(v83, v94);
											v96 = bsl_r(v95, splat(if true { u32::MAX } else { 0 }), v36);
											v97 = orr_r(v35, v95);
											v98 = bic_r(v83, v77);
											v99 = bic_r(v98, v97);
											v100 = orr_r(v77, v99);
											(v103, v104, v105) = (v100, v97, v96);
											break 'b21;
										} else {
											(v103, v104, v105) = (v77, v35, v36);
											break 'b21;
										}
									}
									v106 = bic_r(v79, v103);
									v107 = bic_r(v106, v104);
									v108 = any(&v107);
									if v108 {
										v110 = i3fd960472ed44aa2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v107, a0, a1, v34);
										(v113, v114, v115, v116) = (v107, splat(0u32 as u32), v105, v104);
										'l26: loop {
											v117 = any(&v113);
											if v117 {
												v120 = clt_r(v114, v110);
												v121 = and_r(v113, v120);
												v122 = any(&v121);
												if v122 {
													v125 = fla(cx.fp as u64 + 11008, 8);
													v126 = (words1(v114)[first(&v121)] as u32);
													v127 = i70bdbe00a8329543(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v121, a0, a1, v34, v126, v125);
													v128 = ceq_r(v127, splat(1u32 as u32));
													v129 = v128;
													v130 = and_r(v121, v129);
													v131 = ld64n((cx.fp as u64 + 11008) as u64);
													v134 = and_r(v128, eq64(v131, a6));
													v135 = and_r(v121, v134);
													v136 = bsl_r(v135, splat(if true { u32::MAX } else { 0 }), v115);
													v137 = orr_r(v116, v135);
													v138 = bic_r(v121, v137);
													v139 = any(&v138);
													if v139 {
														v143 = bsl_r(v138, add_r(v114, splat(1u32 as u32)), v114);
														(v113, v114, v115, v116) = (v138, v143, v136, v137);
														continue 'l26;
													} else {
														(v87, v88) = (v137, v136);
														break 'b20;
													}
												} else {
													(v87, v88) = (v116, v115);
													break 'b20;
												}
											} else {
												(v87, v88) = (v116, v115);
												break 'b20;
											}
										}
									} else {
										(v87, v88) = (v104, v105);
										break 'b20;
									}
								} else {
									(v87, v88) = (v35, v36);
									break 'b20;
								}
							}
							v89 = bic_r(v48, v87);
							v90 = any(&v89);
							if v90 {
								v147 = bsl_r(v89, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36) = (v89, v147, v87, v88);
								continue 'l3;
							} else {
								(v39, v40) = (v87, v88);
								break 'b9;
							}
						} else {
							(v39, v40) = (v35, v36);
							break 'b9;
						}
					} else {
						(v39, v40) = (v35, v36);
						break 'b9;
					}
				}
				v41 = bic_r(v4, v39);
				v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v40);
				v31 = v42;
				break 'b4;
			}
		} else {
			v29 = i33a91c0e5e4eceb2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, v21, a2, a3, a4, a5, a6);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `wave_head_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6f5a8f30cee3637(cx: Cx) {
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
	i9b40124961b2db5e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_region`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib771c4a98e47dd8c(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	v0 = k;
	v20 = (l64(a0)[first(&v0)] as u64);
	v22 = eq64(a0, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = any(&v23);
	if v24 {
		v26 = lda_u64(a0, v0);
		v27 = add64(a0, splat64(60u64 as u64));
		v28 = lda_u32(v27, v0);
		v31 = lda_u32(add64(v26, cat_w(v28, R([vdupq_n_u32(0); 1]))), v0);
		v32 = lda_u32(v27, v0);
		v33 = add_r(v32, splat(64u32 as u32));
		v35 = add_r(v33, mul_r(v31, splat(32u32 as u32)));
		v36 = lda_u64(a0, v0);
		sta_u32(add64(v36, cat_w(v35, R([vdupq_n_u32(0); 1]))), v0, splat(a1 as u32));
		v40 = lda_u64(a0, v0);
		sta_u32(add64(v40, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a2 as u32));
		v45 = lda_u64(a0, v0);
		v48 = add64(v45, cat_w(add_r(v35, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
		v49 = lda_u64(a0, v0);
		v50 = lda_u32(v27, v0);
		v54 = lda_u32(add64(v49, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v48, v0, v54);
		v56 = lda_u64(a0, v0);
		sta_u32(add64(v56, cat_w(add_r(v35, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a3 as u32));
		v61 = lda_u64(a0, v0);
		sta_u32(add64(v61, cat_w(add_r(v35, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a4 as u32));
		v66 = lda_u64(a0, v0);
		sta_u32(add64(v66, cat_w(add_r(v35, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a5 as u32));
		v71 = lda_u64(a0, v0);
		sta_u32(add64(v71, cat_w(add_r(v35, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a6 as u32));
		v76 = lda_u64(a0, v0);
		sta_u32(add64(v76, cat_w(add_r(v35, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a7 as u32));
		v81 = lda_u64(a0, v0);
		v82 = lda_u32(v27, v0);
		v84 = add64(v81, cat_w(v82, R([vdupq_n_u32(0); 1])));
		sta_u32(v84, v0, add_r(v31, splat(1u32 as u32)));
		v87 = lda_u64(a0, v0);
		v88 = lda_u32(v27, v0);
		v91 = add64(v87, cat_w(add_r(v88, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
		v92 = lda_u32(v91, v0);
		sta_u32(v91, v0, add_r(v92, splat(a2 as u32)));
		return ;
	} else {
		ic957bdc685004f76(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v20, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `killed_above`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib776de64d4957d7c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v22: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v54: R<1>;
	'b4: {
		v2 = k;
		v12 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
		v13 = i400254d01123e9e7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v12, a3);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			(v24, v25, v26, v27) = (v17, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v16);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(v25, a1);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v44 = i2d1a07cf9addf4a9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, add64(splat64(a0 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), v12, a2, a3);
							v45 = v44;
							v46 = and_r(v37, v45);
							v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v26);
							v48 = orr_r(v27, v46);
							v49 = bic_r(v37, v48);
							v50 = any(&v49);
							if v50 {
								v54 = bsl_r(v49, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26, v27) = (v49, v54, v47, v48);
								continue 'l3;
							} else {
								(v30, v31) = (v48, v47);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v17, v30);
				v33 = bsl_r(v32, splat(if false { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v22;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7a2253fd7a086c2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	'b5: {
		v2 = k;
		v16 = (l64(a0)[first(&v2)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a1)[first(&v2)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a2)[first(&v2)] as u64);
		v27 = eq64(a2, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			'b6: {
				v32 = i7f02f10b1be4c7ca(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
				v34 = lo::<1, 2>(shr64(v32, (32u64 as u32) % 64));
				v35 = lo::<1, 2>(v32);
				v40 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
				v43 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v40)), v35);
				v44 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v34, v43, 1u32);
				v45 = lo::<1, 2>(v44);
				v46 = cge_r(v45, splat(240u32 as u32));
				v49 = and_r(v46, cne_r(v45, splat(255u32 as u32)));
				v50 = bic_r(v2, v49);
				v52 = bsl_r(v50, splat(0u32 as u32), sub_r(v45, splat(239u32 as u32)));
				v53 = sub_r(a3, v52);
				v55 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v34, sub_r(v43, v52), 1u32);
				v56 = lo::<1, 2>(v55);
				v58 = ceq_r(v56, splat(255u32 as u32));
				v59 = and_r(v2, v58);
				v60 = any(&v59);
				if v60 {
					v66 = i1631c2f4704d742e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v59, a0, a1, a2, 4u32, v53);
					v67 = bsl_r(v59, v66, v56);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			v71 = ceq_r(v70, splat(0u32 as u32));
			v74 = orr_r(v71, cgt_r(v70, v53));
			v75 = bic_r(v2, v74);
			v77 = bsl_r(v75, sub_r(v53, v70), splat(4294967295u32 as u32));
			v64 = v77;
			break 'b5;
		} else {
			v62 = ic1604c0999bfca0b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, v20, v25, a3);
			v64 = v62;
			break 'b5;
		}
	}
	return v64;
}

/// `po_subset`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7b20f6475d83591(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			(v21, v22, v23) = (v2, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				v24 = any(&v21);
				if v24 {
					v27 = clt_r(v22, a2);
					v28 = and_r(v21, v27);
					v29 = any(&v28);
					if v29 {
						v36 = lda_u8(add64(a0, cat_w(add_r(add_r(a1, splat(114688u32 as u32)), v22), R([vdupq_n_u32(0); 1]))), v28);
						v41 = ne64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
						v42 = and_r(v28, v41);
						v45 = bsl_r(v42, orr_r(v23, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))))), v23);
						if v29 {
							v49 = bsl_r(v28, add_r(v22, splat(1u32 as u32)), v22);
							(v21, v22, v23) = (v28, v49, v45);
							continue 'l3;
						} else {
							v19 = v45;
							break 'b4;
						}
					} else {
						v19 = v23;
						break 'b4;
					}
				} else {
					v19 = v23;
					break 'b4;
				}
			}
		} else {
			v17 = i7f5f1aef27173f59(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1, a2, a3);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib80fe1ffddf7d9ac(cx: Cx) {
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
	iaba4d6528441246d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

