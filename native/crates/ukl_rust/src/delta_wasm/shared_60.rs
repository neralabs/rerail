//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_kf`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic055fe730bafc231(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64) {
	let mut v0: R<2>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	v0 = k;
	v24 = fla((fp as u64).wrapping_add(7936), 216);
	cpy(at((fp as u64).wrapping_add(7936), iota(0), 216), l64(a0), &v0, 176);
	v26 = lda_u64(a1, v0);
	v28 = eq64(v26, splat64(18446744073709551615u64 as u64));
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, (lo::<2, 4>(v26)), splat(4294967295u32 as u32));
	v33 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v35 = eq64(v33, splat64(18446744073709551615u64 as u64));
	v36 = bic_r(v0, v35);
	v38 = bsl_r(v36, (lo::<2, 4>(v33)), splat(4294967295u32 as u32));
	v40 = lda_u64(add64(a1, splat64(16u64 as u64)), v0);
	v42 = eq64(v40, splat64(18446744073709551615u64 as u64));
	v43 = bic_r(v0, v42);
	v45 = bsl_r(v43, (lo::<2, 4>(v40)), splat(4294967295u32 as u32));
	v47 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
	v49 = eq64(v47, splat64(18446744073709551615u64 as u64));
	v50 = bic_r(v0, v49);
	v52 = bsl_r(v50, (lo::<2, 4>(v47)), splat(4294967295u32 as u32));
	v54 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
	v56 = eq64(v54, splat64(18446744073709551615u64 as u64));
	v57 = bic_r(v0, v56);
	v59 = bsl_r(v57, (lo::<2, 4>(v54)), splat(4294967295u32 as u32));
	v61 = lda_u64(add64(a1, splat64(40u64 as u64)), v0);
	v63 = eq64(v61, splat64(18446744073709551615u64 as u64));
	v64 = bic_r(v0, v63);
	v66 = bsl_r(v64, (lo::<2, 4>(v61)), splat(4294967295u32 as u32));
	v68 = lda_u64(add64(a1, splat64(48u64 as u64)), v0);
	v70 = eq64(v68, splat64(18446744073709551615u64 as u64));
	v71 = bic_r(v0, v70);
	v73 = bsl_r(v71, (lo::<2, 4>(v68)), splat(4294967295u32 as u32));
	v75 = lda_u64(add64(a1, splat64(56u64 as u64)), v0);
	v77 = eq64(v75, splat64(18446744073709551615u64 as u64));
	v78 = bic_r(v0, v77);
	v80 = bsl_r(v78, (lo::<2, 4>(v75)), splat(4294967295u32 as u32));
	v82 = lda_u64(add64(a1, splat64(64u64 as u64)), v0);
	v84 = eq64(v82, splat64(18446744073709551615u64 as u64));
	v85 = bic_r(v0, v84);
	v87 = bsl_r(v85, (lo::<2, 4>(v82)), splat(4294967295u32 as u32));
	v88 = fla((fp as u64).wrapping_add(14848), 216);
	v89 = add64(splat64(a2 as u64), v88);
	v90 = add64(v89, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 216), at((fp as u64).wrapping_add(7936).wrapping_add(0u64), iota(0), 216), &v0, 176);
	stj_u32(v0, v31, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v38, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(180u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v45, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v52, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(188u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v59, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v66, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(196u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v73, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v80, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, v87, |j| (((fp as u64).wrapping_add(14848).wrapping_add((a2 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	return ;
}

/// `wave_head_write_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0562e9490e8d59d(cx: Cx) {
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
	i9db3dabbd19fe5b4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_rule_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic05bd93c3584d67c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v29: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v27: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v9 = (v8 == 4294967295u32);
		if v9 {
			v13 = splat(if v9 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b8: {
				if v9 {
					v29 = 0u32;
					break 'b8;
				} else {
					v19 = (fp as u64).wrapping_add(13568);
					v20 = (fp as u64).wrapping_add(25600);
					i9beb6ed61c631ff2(cx, fp.wrapping_add(16896), v0, a0, v8, v19.wrapping_sub(v20));
					v23 = fla((fp as u64).wrapping_add(13568), 80);
					v24 = (l64(v23)[first(&v0) & 7] as u64);
					core::ptr::copy((v24 as u64) as *const u8, (v19 as u64) as *mut u8, 80);
					v27 = (((v19.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v29 = v27;
					break 'b8;
				}
			}
			v30 = cge_r(a1, splat(v29 as u32));
			v13 = v30;
			break 'b3;
		}
	}
	'b9: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v32 = i4cb558f9553caf6a(cx, fp.wrapping_add(7680), v15, a0, v8, a1);
			v34 = bsl_r(v15, ceq_r(v32, R([vdupq_n_u32(0); 2])), v13);
			v37 = v34;
			break 'b9;
		} else {
			v37 = v13;
			break 'b9;
		}
	}
	v38 = v37;
	v39 = and_r(v0, v38);
	v40 = bic_r(v0, v39);
	return bsl_r(v40, a1, splat(4294967295u32 as u32));
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic07582859f682a39(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v60: u64;
	let mut v69: u64;
	let mut v79: u64;
	let mut v73: u32;
	let mut v74: u32;
	let mut v83: u32;
	let mut v84: u64;
	let mut v88: u32;
	let mut v95: u64;
	let mut v104: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v133: i32;
	let mut v134: u32;
	let mut v135: bool;
	let mut v120: u32;
	let mut v140: u32;
	let mut v121: bool;
	let mut v154: u32;
	let mut v157: u64;
	let mut v144: u32;
	let mut v145: bool;
	'b3: {
		v4 = k;
		v21 = (a3 as u64);
		v23 = (((a2 & 63u32)) as u64);
		v26 = (v21.wrapping_shr(v23 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v28 = 63u32.wrapping_sub(((v26 as u32)));
		v34 = v21.wrapping_sub(1u64.wrapping_shl(((((v28 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v23 as u32));
		v35 = a2.wrapping_add(v28);
		v36 = (18446744073709551614u64 as u32);
		v37 = v35.wrapping_add(v36);
		v38 = (v37 & 63u32);
		v41 = (v34.wrapping_shr(((v38 as u64)) as u32) as u32);
		v43 = v28.wrapping_shl(2u32 as u32).wrapping_add(v41);
		if ((v38 < 32u32)) {
			v47 = 1u32.wrapping_shl(((v37 & 31u32)) as u32);
			v50 = v47;
			break 'b3;
		} else {
			v50 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v52 = v50.wrapping_add(((18446744073709551615u64 as u32)));
		v54 = (((v34 as u32)) & v52);
		v60 = (((a0.wrapping_add(((a1.wrapping_add(v43.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v60 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v69 = i308631ac078b794e(cx, fp.wrapping_add(17408), v4, a0, a1.wrapping_add(((((v60 as u32)) & v36))), v54);
			v79 = v69;
			break 'b6;
		} else {
			v73 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v74 = ib63457bd003d313e(cx, fp.wrapping_add(17408), v4, a0, a1, a2, a3);
			if ((((((v73 == 4u32)) as i32)) != (0i64 as i32))) {
				v83 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u32).read_unaligned();
				v84 = (v83 as u64);
				v88 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((((((v88 == 0u32)) as i32)) != (0i64 as i32))) {
					v79 = v84;
					break 'b6;
				} else {
					if ((((((v88 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
						v104 = (((v83 as i32)) as u64);
						v79 = v104;
						break 'b6;
					} else {
						v109 = a1.wrapping_add((((((v88 as i32)) as u32)).wrapping_shl(3u32 as u32)));
						v112 = (((a0.wrapping_add(((v109 as u64))) as u64)) as *const u32).read_unaligned();
						(v114, v115) = (0u32, v112);
						'l13: loop {
							'b18: {
								if ((((((v114 < v115)) as i32)) != (0i64 as i32))) {
									'b19: {
										v125 = v114.wrapping_add(v115.wrapping_sub(v114).wrapping_shr(1u32 as u32));
										v131 = (((a0.wrapping_add(((v109.wrapping_add(v125.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v133 = (((v131 <= a3)) as i32);
										v134 = v125.wrapping_add(1u32);
										v135 = (v133 != (0i64 as i32));
										if v135 {
											v140 = v134;
											break 'b19;
										} else {
											v140 = v114;
											break 'b19;
										}
									}
									'b24: {
										if v135 {
											v144 = v115;
											break 'b24;
										} else {
											v144 = v125;
											break 'b24;
										}
									}
									v145 = any(&v4);
									if v145 {
										(v114, v115) = (v140, v144);
										continue 'l13;
									} else {
										v120 = 0u32;
										break 'b18;
									}
								} else {
									v120 = v114;
									break 'b18;
								}
							}
							v121 = any(&v4);
							if v121 {
								v154 = (((a0.wrapping_add(((v109.wrapping_add(v120.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v157 = ((((v154 as u64)).wrapping_shl(32u64 as u32)) | v84);
								v79 = v157;
								break 'b6;
							} else {
								v79 = 0u64;
								break 'b6;
							}
						}
					}
				}
			} else {
				v95 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u64).read_unaligned();
				v79 = v95;
				break 'b6;
			}
		}
	}
	return v79;
}

/// `order_rank_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0b3ee200b837d95(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v41: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v70: u64;
	let mut v72: u64;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v126: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v128: R<2>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v139: R<2>;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v155: u32;
	let mut v157: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: bool;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v174: u32;
	let mut v170: u32;
	let mut v176: u32;
	v6 = k;
	v41 = false;
	v46 = 0u32;
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7680);
	v55 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7680), 176);
	v59 = (l64(v58)[first(&v6) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v62 = cne_r(a27, splat(0u32 as u32));
	v63 = and_r(v6, v62);
	v64 = bic_r(v6, v63);
	v65 = any(&v64);
	if v65 {
		'b7: {
			if ((v47 == 0u32)) {
				v70 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v54 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
				v72 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v64, v70);
				if ((v72 != 0u64)) {
					(((v72.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v65 {
				if ((0u32 < v49)) {
					(v85, v86, v87) = (0u32, splat(v46 as u32), splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v126 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v122 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v124 = bsl_r(v64, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v126 = v124;
										break 'b19;
									}
								}
								v128 = bsl_r(v64, ceq_r(v126, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								v115 = v128;
								break 'b18;
							} else {
								v115 = splat(if v101 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v116 = v115;
							v117 = and_r(v64, v116);
							v118 = any(&v117);
							if v118 {
								v133 = v94.wrapping_add((((160u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
								v134 = (((v133 as u64)) as *const u32).read_unaligned();
								(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v139 = bic_r(v64, v116);
							if v118 {
								v144 = a1.wrapping_add((((v85.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
								v147 = a2.wrapping_add(((v85.wrapping_mul(v53) as u64)));
								v148 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v54 as u64) as *const u8, (v148 as u64) as *mut u8, 176);
								v150 = (fp as u64).wrapping_add(32512);
								v151 = (fp as u64).wrapping_add(52224);
								icd566750d73a3ea2(cx, fp.wrapping_add(37888), v117, v148, v144, v147, v150.wrapping_sub(v151));
								v155 = (((v150.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
								v157 = ((((v150.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
								v158 = bsl_r(v117, splat(v155 as u32), v86);
								v159 = bsl_r(v117, splat(if v157 { u32::MAX } else { 0 }), v87);
								v161 = (((v144.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v162 = if4efe24dd03617c6(cx, fp.wrapping_add(37888), v117, v148, v161);
								v163 = v157;
								if v163 {
									(v166, v167, v168) = (0u32, v158, v159);
									break 'b27;
								} else {
									v174 = v155;
									(v166, v167, v168) = (v174, v158, v159);
									break 'b27;
								}
							} else {
								(v166, v167, v168) = (v46, v86, v87);
								break 'b27;
							}
						}
						v170 = (words2(bsl_r(v139, splat(0u32 as u32), splat(v166 as u32)))[first(&v64) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v64, v94, v170);
						if v65 {
							v176 = v85.wrapping_add(1u32);
							if v65 {
								if ((v176 < v49)) {
									(v85, v86, v87) = (v176, v167, v168);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v64);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0c01509146f6054(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v16: R<2>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<4>;
	let mut v74: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v84: u64;
	let mut v87: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u32;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v184: R<4>;
	let mut v185: u64;
	let mut v188: u32;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v220: u32;
	let mut v221: u64;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v218: bool;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v260: u32;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v235: R<2>;
	let mut v237: R<4>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v250: u32;
	let mut v254: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v292: u32;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v312: u64;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v319: R<4>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v330: R<4>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v337: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v357: R<2>;
	let mut v359: u32;
	let mut v363: R<2>;
	v16 = k;
	v65 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3 as u64)) as *const u32).read_unaligned();
	v69 = (fp as u64).wrapping_add(7936);
	v70 = (fp as u64).wrapping_add(45568);
	ifda0216f638d56dc(cx, fp.wrapping_add(28672), v16, v69.wrapping_sub(v70));
	v73 = fla((fp as u64).wrapping_add(7936), 176);
	v74 = (l64(v73)[first(&v16) & 7] as u64);
	core::ptr::copy((v74 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	v76 = ic2c17aa8155b9af3(cx, fp.wrapping_add(28672), v16, a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v80 = ib9bd12cf59c960a7(cx, fp.wrapping_add(28672), v16, v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v65) as u64)).wrapping_mul(4u64)));
			v87 = a2.wrapping_add(((v76.wrapping_mul(v67) as u64)));
			v93 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v94 = a4.wrapping_add(v93);
			v95 = a5.wrapping_add(v93);
			v96 = v95.wrapping_add(360u64);
			v97 = (((v96 as u64)) as *const u32).read_unaligned();
			v98 = (v97 != 0u32);
			if v98 {
				v105 = v98;
				break 'b5;
			} else {
				v102 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v103 = (v102 != 0u32);
				v105 = v103;
				break 'b5;
			}
		}
		if v105 {
			return ;
		} else {
			v110 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(8u32) as u32), a28);
			v115 = (((v94.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v117 = cge_r(v110, splat(v115 as u32));
			v118 = and_r(v16, v117);
			v119 = bic_r(v16, v118);
			v120 = any(&v119);
			if v120 {
				v123 = (((v84.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v124 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v119, v69, v123);
				v126 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v127 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v119, v69, v126);
				v129 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v130 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v119, v69, v129);
				v132 = (((v84.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v133 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v119, v69, v132);
				v135 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v119, v69, v135);
				v138 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v139 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v119, v69, v138);
				v140 = v136.wrapping_add(324u64);
				v141 = (((v140 as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v141 as u32), v110), splat(3u32 as u32))));
				v148 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v119, v145), 1);
				v150 = cne_r(v148, splat(1610612737u32 as u32));
				v151 = and_r(v119, v150);
				v152 = orr_r(v118, v151);
				v153 = bic_r(v119, v152);
				v154 = any(&v153);
				if v154 {
					'b16: {
						v157 = (((v87 as u64)) as *const u32).read_unaligned();
						v159 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v160 = (((v140 as u64)) as *const u32).read_unaligned();
						v164 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v160 as u32), v110), splat(0u32 as u32))));
						v167 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v153, v164), 1);
						v168 = ie50afa1099bab5a1(cx, fp.wrapping_add(28672), v153, v124, v167, v157);
						v169 = id2c270e16102143f(cx, fp.wrapping_add(28672), v153, splat64(v124 as u64), v133, v136, v110, v157);
						v170 = ic4242ac48d57752e(cx, fp.wrapping_add(28672), v153, v124, v133, v136, v110, v157, v159);
						v171 = v84.wrapping_add(56u64);
						v172 = (((v171 as u64)) as *const u32).read_unaligned();
						v173 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v153, v69, v172);
						v175 = (((v84.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v176 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v153, v69, v175);
						v178 = (((v84.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v179 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v153, v69, v178);
						v180 = (fp as u64).wrapping_add(22784);
						v181 = (fp as u64).wrapping_add(32256);
						id5cf771a2a6cc491(cx, fp.wrapping_add(28672), v153, v84, v173, v176, 5u32, v159, 2u32, v179, v180.wrapping_sub(v181));
						v184 = fla((fp as u64).wrapping_add(22784), 56);
						v185 = (l64(v184)[first(&v153) & 7] as u64);
						core::ptr::copy((v185 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
						v188 = (((v180.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v190 = cne_r(v169, splat(4294967295u32 as u32));
						v191 = and_r(v153, v190);
						v192 = bic_r(v153, v190);
						v193 = any(&v191);
						if v193 {
							'b17: {
								v196 = i92f157e0bb38da5d(cx, fp.wrapping_add(28672), v191, v69, v124, v127, v130, v133, v180, v136, v139, v110, v168, v170, v157, v159);
								v197 = add_r(v168, splat(8u32 as u32));
								v200 = ldg_u32_o((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v191, v197), 1);
								v201 = i2d6979130913cea3(cx, fp.wrapping_add(28672), v191, v69, v133, v139, v196, v200, v169);
								v202 = mul_r(splat(4u32 as u32), v196);
								v205 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v202, splat(1u32 as u32))));
								v208 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v191, v205), 1);
								v211 = add64(v201, sx64(v208));
								v213 = lt64s(v211, splat64((0i64 as i64) as u64));
								v214 = and_r(v191, v213);
								v215 = any(&v214);
								if v215 {
									v220 = (((v171 as u64)) as *const u32).read_unaligned();
									v221 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v214, v69, v220);
									{ let mut b = bits(&v214); if b != 0 { let a = [(v221.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
									(((v96 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
									v226 = orr_r(v152, v214);
									v229 = v226;
									break 'b17;
								} else {
									v229 = v152;
									break 'b17;
								}
							}
							v230 = bic_r(v191, v229);
							v231 = any(&v230);
							if v231 {
								v235 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v202, splat(2u32 as u32))));
								v237 = add64(splat64(v139 as u64), cat_w(v235, R([vdupq_n_u32(0); 2])));
								stg_u32_o((0u64.wrapping_add((v139 as u64))) as *mut u8, v235, 1, v230, (lo::<2, 4>(v201)));
								v240 = eq64(v201, splat64((0i64 as i64) as u64));
								v241 = eq64(v211, splat64((0i64 as i64) as u64));
								v242 = and_r(v240, splat(1));
								v245 = ceq_r(v242, and_r(v241, splat(1)));
								v246 = and_r(v230, v245);
								v247 = any(&v246);
								if v247 {
									v250 = (((v140 as u64)) as *const u32).read_unaligned();
									v254 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v250 as u32), v110), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v254, 1, v246, splat(1879048190u32 as u32));
									break 'b16;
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
					v218 = any(&v192);
					if v218 {
						'b26: {
							v260 = (((v140 as u64)) as *const u32).read_unaligned();
							v264 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v260 as u32), v110), splat(2u32 as u32))));
							v267 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v192, v264), 1);
							v269 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v267.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
							v270 = v269;
							v271 = and_r(v192, v270);
							v272 = any(&v271);
							if v272 {
								v275 = ic7d7ed50b1f76e78(cx, fp.wrapping_add(28672), v271, v124, v133, v136, v110, v157);
								v277 = bsl_r(v271, cne_r(v275, splat(4294967295u32 as u32)), v269);
								v280 = v277;
								break 'b26;
							} else {
								v280 = v269;
								break 'b26;
							}
						}
						v281 = v280;
						v282 = and_r(v192, v281);
						v283 = any(&v282);
						if v283 {
							'b33: {
								v285 = ic7d7ed50b1f76e78(cx, fp.wrapping_add(28672), v282, v124, v133, v136, v110, v157);
								v286 = and_r(v170, splat(2147483647u32 as u32));
								v287 = i92f157e0bb38da5d(cx, fp.wrapping_add(28672), v282, v69, v124, v127, v130, v133, v180, v136, v139, v110, v168, v286, v157, v159);
								v288 = cne_r(v287, splat(4294967295u32 as u32));
								v290 = add_r(splat(v159.wrapping_mul(8u32) as u32), v286);
								v292 = (((v133.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v295 = add_r(add_r(splat(v292 as u32), mul_r(splat(128u32 as u32), v290)), splat(8u32 as u32));
								v298 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v282, v295), 1);
								v299 = cne_r(v298, splat(0u32 as u32));
								v302 = and_r(v299, splat(if ((v188 != 0u32)) { u32::MAX } else { 0 }));
								v303 = and_r(v282, v302);
								v304 = any(&v303);
								if v304 {
									'b34: {
										v307 = i92f157e0bb38da5d(cx, fp.wrapping_add(28672), v303, v69, v124, v127, v130, v133, v180, v136, v139, v110, v168, v170, v157, v159);
										v308 = add_r(v168, splat(8u32 as u32));
										v311 = ldg_u32_o((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v303, v308), 1);
										v312 = (fp as u64).wrapping_add(28672);
										core::ptr::copy((v69 as u64) as *const u8, (v312 as u64) as *mut u8, 176);
										v314 = mul_r(splat(8u32 as u32), v285);
										v317 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v314, splat(2u32 as u32))));
										v319 = add64(splat64(v133 as u64), cat_w(v317, R([vdupq_n_u32(0); 2])));
										v320 = ld_u32((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v303, v317), 1);
										v321 = i53896e0b6f2c7ad7(cx, fp.wrapping_add(36352), v303, v312, v139, v307, v311, v320);
										v325 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v307), splat(2u32 as u32))));
										v328 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v303, v325), 1);
										v330 = cat_w(sub_r(splat(4294967295u32 as u32), v328), R([vdupq_n_u32(0); 2]));
										v331 = ceq_r(v321, splat(4294967295u32 as u32));
										v332 = v331;
										v333 = bic_r(v303, v332);
										v334 = any(&v333);
										if v334 {
											v343 = ld_u32((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v333, v317), 1);
											v346 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v314, splat(1u32 as u32))));
											v349 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v333, v346), 1);
											v351 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(28672), v333, v69, v343, v321, sub_r(v349, splat(1u32 as u32)));
											v353 = bsl_r(v333, lt64s(v351, v330), v331);
											v356 = v353;
											break 'b34;
										} else {
											v356 = v331;
											break 'b34;
										}
									}
									v357 = bsl_r(v303, v356, splat(if false { u32::MAX } else { 0 }));
									v337 = v357;
									break 'b33;
								} else {
									v337 = splat(if false { u32::MAX } else { 0 });
									break 'b33;
								}
							}
							v339 = orr_r(v288, v337);
							v340 = and_r(v282, v339);
							v341 = any(&v340);
							if v341 {
								v359 = (((v140 as u64)) as *const u32).read_unaligned();
								v363 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v359 as u32), v110), splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v363, 1, v340, splat(1879048191u32 as u32));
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic0f344f10e32b2ee(cx: Cx) {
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
	i7767760837943317(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic162a478aa0be21f(cx: Cx) {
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
	i1455d045583a8dc3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f16_end_stated`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1ec91341d69ac82(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: u64;
	v0 = k;
	v6 = ia0d3411b2465e453(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v7 = i4ea9f200b04bb09c(cx, fp.wrapping_add(3072), v0, a0, a1, a2, 2u32, a3);
	return v6.wrapping_add(((v7 as u32)));
}

/// `chains_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2476523d92d25fc(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7680), 176);
	v52 = (l64(v51)[first(&v6) & 7] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v42 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v44)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v134 = a2.wrapping_add(((v78.wrapping_mul(v46) as u64)));
								v135 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
								v137 = i87b0855cf99d6315(cx, fp.wrapping_add(28672), v108, v135, v134);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v41;
								break 'b25;
							}
						}
						v142 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v140 as u32)))[first(&v57) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v57, v85, v142);
						if v58 {
							v145 = v78.wrapping_add(1u32);
							if v58 {
								if ((v145 < v44)) {
									v78 = v145;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `own_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic276bb1c1788e68b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<2>;
	let mut v20: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v35: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	'b3: {
		v3 = k;
		v20 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = a1.wrapping_add(((((623u32 & ((!63u32)))) as u64)));
		v28 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v29 = (v28 as u32);
		v30 = (fp as u64).wrapping_add(15104);
		v31 = (fp as u64).wrapping_add(28672);
		i19f34fa7df511e7d(cx, fp.wrapping_add(25600), v3, a1, v20, v30.wrapping_sub(v31));
		v35 = (((v30.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v37 = (((v22.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v42 = 1u32;
			break 'b3;
		} else {
			v42 = 0u32;
			break 'b3;
		}
	}
	v43 = (fp as u64).wrapping_add(7168);
	v44 = v43.wrapping_add(32u64);
	core::ptr::copy((a0 as u64) as *const u8, (v44 as u64) as *mut u8, 216);
	v46 = (fp as u64).wrapping_add(17408);
	v47 = a2.wrapping_add(v46);
	v48 = v47.wrapping_add(32u64);
	core::ptr::copy((a0 as u64) as *const u8, (v48 as u64) as *mut u8, 216);
	(((v47.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v47.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v26);
	(((v47.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v29);
	(((v47.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v35);
	(((v47.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v42);
	return ;
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic284b7d0f97dad70(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic28c31f3a512ee95(cx: Cx) {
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
	i32397ba3a90d0edf(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_xprobe`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2b52903accbb3fd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: bool;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v35: u64;
	let mut v36: u64;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: bool;
	let mut v118: u32;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v116: R<2>;
	v2 = k;
	v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v21, v22, v23, v24, v25, v26, v27) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v28 = any(&v21);
			if v28 {
				v56 = add_r(a2, splat(8u32 as u32));
				v59 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v21, v56), 1);
				v60 = clt_r(splat(v22 as u32), v59);
				v63 = and_r(v60, clt_r(v23, splat(2u32 as u32)));
				v64 = and_r(v21, v63);
				v65 = any(&v64);
				if v65 {
					'b9: {
						v68 = if1ec7d2038d1db45(cx, fp.wrapping_add(46592), v64, v19, a3, v22);
						v69 = ceq_r(v68, splat(4294967295u32 as u32));
						v70 = v69;
						v71 = bic_r(v64, v70);
						v72 = any(&v71);
						if v72 {
							v75 = i1f9382d3d42d5bce(cx, fp.wrapping_add(46592), v71, a0, a1, a2, v22);
							v77 = bsl_r(v71, ceq_r(v75, R([vdupq_n_u32(0); 2])), v69);
							v80 = v77;
							break 'b9;
						} else {
							v80 = v69;
							break 'b9;
						}
					}
					'b14: {
						v81 = v80;
						v82 = and_r(v64, v81);
						v83 = bic_r(v64, v82);
						v84 = any(&v83);
						if v84 {
							'b15: {
								v87 = ceq_r(v23, splat(0u32 as u32));
								v88 = and_r(v83, v87);
								v89 = bic_r(v83, v87);
								v90 = any(&v88);
								if v90 {
									v99 = bsl_r(v88, v68, v24);
									v100 = i0adf2265db58a5eb(cx, fp.wrapping_add(46592), v88, a0, a1, a2, v22);
									v101 = bsl_w(v88, v100, v25);
									(v104, v105) = (v99, v101);
									break 'b15;
								} else {
									(v104, v105) = (v24, v25);
									break 'b15;
								}
							}
							'b20: {
								v106 = any(&v89);
								if v106 {
									v108 = bsl_r(v89, v68, v26);
									v109 = i0adf2265db58a5eb(cx, fp.wrapping_add(46592), v89, a0, a1, a2, v22);
									v110 = bsl_w(v89, v109, v27);
									(v113, v114) = (v108, v110);
									break 'b20;
								} else {
									(v113, v114) = (v26, v27);
									break 'b20;
								}
							}
							v116 = bsl_r(v83, add_r(v23, splat(1u32 as u32)), v23);
							(v93, v94, v95, v96, v97) = (v116, v104, v105, v113, v114);
							break 'b14;
						} else {
							(v93, v94, v95, v96, v97) = (v23, v24, v25, v26, v27);
							break 'b14;
						}
					}
					if v65 {
						v118 = v22.wrapping_add(1u32);
						(v21, v22, v23, v24, v25, v26, v27) = (v64, v118, v93, v94, v95, v96, v97);
						continue 'l1;
					} else {
						(v30, v31, v32, v33, v34) = (v93, v94, v96, v95, v97);
						break 'b6;
					}
				} else {
					(v30, v31, v32, v33, v34) = (v23, v24, v26, v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31, v32, v33, v34) = (v23, v24, v26, v25, v27);
				break 'b6;
			}
		}
		v35 = (fp as u64).wrapping_add(11264);
		v36 = (fp as u64).wrapping_add(64512);
		i98dbc7ce6baf89b5(cx, fp.wrapping_add(46592), v2, a0, a4, v35.wrapping_sub(v36));
		v39 = fla((fp as u64).wrapping_add(11568), 368);
		stj_u32(v2, v30, |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 368)) as *mut u8);
		v41 = fla((fp as u64).wrapping_add(11544), 368);
		v42 = cat_w(v31, R([vdupq_n_u32(0); 2]));
		stj_u64(v2, orr_r(v42, shl64(cat_w(v32, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 368)) as *mut u8);
		v47 = fla((fp as u64).wrapping_add(11528), 368);
		stj_u64(v2, v33, |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 368)) as *mut u8);
		v49 = fla((fp as u64).wrapping_add(11536), 368);
		stj_u64(v2, v34, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 368)) as *mut u8);
		v51 = fla((fp as u64).wrapping_add(11264), 368);
		v52 = fla((fp as u64).wrapping_add(34816), 368);
		cpyb((fp as u64).wrapping_add(34816).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `delta_instance`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2c17aa8155b9af3(cx: &Cx, fp: *mut u8, k: R<2>, a2: u32) -> u32 {
	let a0: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a1: u64 = (*cx.argv.add(3) as u64);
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

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2cc9bc64af74c3b(cx: Cx) {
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
	i61a6e715080c2b20(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `chains_place_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2d7fdcdd0612722(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v8: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v111: R<4>;
	let mut v112: u64;
	let mut v113: u64;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: u32;
	let mut v150: u32;
	let mut v152: u32;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v198: u32;
	v8 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(53248);
	ifda0216f638d56dc(cx, fp.wrapping_add(36352), v8, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(7936), 176);
	v63 = (l64(v62)[first(&v8) & 7] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = ic2c17aa8155b9af3(cx, fp.wrapping_add(36352), v8, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = ib9bd12cf59c960a7(cx, fp.wrapping_add(36352), v8, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v99 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v104 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v106 = cge_r(v99, splat(v104 as u32));
			v107 = and_r(v8, v106);
			v108 = bic_r(v8, v107);
			v109 = any(&v108);
			if v109 {
				'b12: {
					v111 = fla((fp as u64).wrapping_add(19968), 216);
					v112 = (fp as u64).wrapping_add(19968);
					v113 = (fp as u64).wrapping_add(51200);
					ic055fe730bafc231(cx, fp.wrapping_add(36352), v108, splat64(v58 as u64), splat64(v76 as u64), v112.wrapping_sub(v113));
					v117 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(176u64)) as *const u8, iota(0), 216);
					v119 = (((v73.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v120 = if4efe24dd03617c6(cx, fp.wrapping_add(36352), v108, v58, v119);
					v122 = add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v99));
					v125 = ldg_u32_o((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v108, v122), 1);
					v126 = add_r(v122, splat(4u32 as u32));
					v129 = ldg_u32_o((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v108, v126), 1);
					v131 = (((v120.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v132 = cgt_r(v129, splat(0u32 as u32));
					v133 = v132;
					v134 = and_r(v108, v133);
					v135 = any(&v134);
					if v135 {
						v138 = ie0cad03880596e60(cx, fp.wrapping_add(36352), v134, v111, v99);
						v140 = bsl_r(v134, cne_r(v138, splat(4294967295u32 as u32)), v132);
						v143 = v140;
						break 'b12;
					} else {
						v143 = v132;
						break 'b12;
					}
				}
				'b15: {
					v144 = v143;
					v145 = and_r(v108, v144);
					v146 = any(&v145);
					if v146 {
						v149 = (((v120.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
						v150 = v149.wrapping_add(7u32);
						v152 = (v150 & ((!7u32)));
						v155 = bsl_r(v145, add_r(splat(v152 as u32), mul_r(splat(2776u32 as u32), v99)), splat(4294967295u32 as u32));
						v156 = i22882db191c11df5(cx, fp.wrapping_add(36352), v145, v111, v117, v99, splat(0u32 as u32));
						v157 = i22882db191c11df5(cx, fp.wrapping_add(36352), v145, v111, v117, v99, splat(1u32 as u32));
						v158 = i3bc1ea0e9b4e655b(cx, fp.wrapping_add(36352), v145, v111, splat64(v120 as u64), v156, v157, splat64(v120 as u64), v155);
						v161 = v155;
						break 'b15;
					} else {
						v161 = splat(4294967295u32 as u32);
						break 'b15;
					}
				}
				(v163, v164, v165) = (v108, 0u32, v107);
				'l16: loop {
					v166 = any(&v163);
					if v166 {
						v169 = clt_r(splat(v164 as u32), v129);
						v170 = and_r(v163, v169);
						v171 = any(&v170);
						if v171 {
							'b23: {
								v176 = add_r(splat(v131 as u32), mul_r(splat(4u32 as u32), add_r(v125, splat(v164 as u32))));
								v179 = ld_u32((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v170, v176), 1);
								v180 = ide6be2c94d71a1c6(cx, fp.wrapping_add(36352), v170, v111, splat64(v120 as u64), v99, splat(v164 as u32), v179, splat64(v120 as u64), splat(0u32 as u32), v161, false);
								v182 = cne_r(v180, splat(0u32 as u32));
								v183 = and_r(v170, v182);
								v184 = any(&v183);
								if v184 {
									v187 = add_r(v122, splat(12u32 as u32));
									{ let i = words2(v187); stj_u32(v183, v180, |j| ((0u64.wrapping_add((v120 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v191 = orr_r(v165, v183);
									v194 = v191;
									break 'b23;
								} else {
									v194 = v165;
									break 'b23;
								}
							}
							v195 = bic_r(v170, v194);
							v196 = any(&v195);
							if v196 {
								v198 = v164.wrapping_add(1u32);
								(v163, v164, v165) = (v195, v198, v194);
								continue 'l16;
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
	}
}

/// `rr_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2e1a432c3adcae4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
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
	v11 = i1daff8cd068f0f7a(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i1daff8cd068f0f7a(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `key_len`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic327fe9209478b5d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v25: R<2>;
	let mut v17: R<4>;
	let mut v23: R<2>;
	'b3: {
		v1 = k;
		if ((a1 == 4294967295u32)) {
			v12 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
			v14 = lda_u32_o(add64(v12, splat64(0u64 as u64)), v1);
			v25 = v14;
			break 'b3;
		} else {
			v17 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
			v23 = lda_u32_o(add64(v17, splat64(((64u32.wrapping_add(a1.wrapping_mul(16u32)).wrapping_add(4u32) as u64)) as u64)), v1);
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

