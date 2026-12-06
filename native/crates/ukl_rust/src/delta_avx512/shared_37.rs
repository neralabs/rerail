//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `clif_rel_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d51b1de771b419d(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<1, 2>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 1]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 1]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 1]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i2d129028b4e3d9df(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `wave_source_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d8472a5a129c883(cx: Cx) {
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
	ia66d4a0ffc48d536(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ow_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d9fc001d6e98372(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v15: R<2>;
	let mut v23: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v18 = clt_r(splat(v11 as u32), a3);
				v19 = and_r(v10, v18);
				v20 = any(&v19);
				if v20 {
					v23 = lda_u64(a0, v19);
					v27 = lda_u32(add64(a2, splat64((((v11 as u64)).wrapping_mul(4u64)) as u64)), v19);
					v28 = i030cb1e367a80c47(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v19, a0, a1, v27);
					v30 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v19, v23, 0u32, v12, v28);
					v31 = bsl_w(v19, v30, v12);
					if v20 {
						v34 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v19, v34, v31);
						continue 'l1;
					} else {
						v15 = v31;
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

/// `clif_f16_side`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e04307194b12901(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v5: R<1>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v66: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v79: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v89: u32;
	let mut v90: u32;
	let mut v94: u32;
	let mut v91: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v113: u32;
	let mut v155: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u32;
	let mut v137: u64;
	let mut v135: u64;
	let mut v165: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: bool;
	let mut v166: u64;
	let mut v145: u32;
	let mut v169: u64;
	let mut v176: u64;
	let mut v174: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v38 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, v37, 4u32);
		v39 = (v38 as u32);
		v41 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, v37.wrapping_add(4u32), 4u32);
		v42 = (v41 as u32);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = v47.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v37);
		if ((4u32 < v50)) {
			v55 = 4u32;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		v57 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v57 == 0u32)) {
			v66 = 0u32;
			break 'b6;
		} else {
			'b11: {
				v63 = v39.wrapping_add(2u32.wrapping_mul(v57.wrapping_sub(1u32)));
				if ((v63 < v42)) {
					v73 = v63;
					break 'b11;
				} else {
					v73 = v42;
					break 'b11;
				}
			}
			v74 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v73, 2u32);
			v75 = (v74 as u32);
			v66 = v75;
			break 'b6;
		}
	}
	'b12: {
		v68 = v39.wrapping_add(2u32.wrapping_mul(v57));
		if ((v68 < v42)) {
			v79 = v68;
			break 'b12;
		} else {
			v79 = v42;
			break 'b12;
		}
	}
	'b16: {
		v80 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v79, 2u32);
		v81 = (v80 as u32);
		v83 = v39.wrapping_add(2u32.wrapping_mul(v55));
		v86 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v66 < v81)) {
			(v89, v90) = (v66, v66);
			'l15: loop {
				'b21: {
					v91 = v83.wrapping_add(v89);
					if ((v91 < v42)) {
						v113 = v91;
						break 'b21;
					} else {
						v113 = v42;
						break 'b21;
					}
				}
				'b27: {
					v114 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v113, 8u32);
					v115 = (v114 | 9259542123273814144u64);
					v118 = v115.wrapping_sub(((v86 & ((!9259542123273814144u64)))));
					v120 = (((!v114)) & v86);
					v122 = (!((v114 ^ v86)));
					v126 = (9259542123273814144u64 & ((v120 | ((v122 & ((!v118)))))));
					v127 = v81.wrapping_sub(v89);
					if ((v127 >= 8u32)) {
						v137 = v126;
						break 'b27;
					} else {
						v135 = (v126 & 1u64.wrapping_shl(((8u32.wrapping_mul(v127) as u64)) as u32).wrapping_sub(1u64));
						v137 = v135;
						break 'b27;
					}
				}
				v140 = (((((v137 as u64)) as u64)).count_ones() as u64);
				v142 = v90.wrapping_add(((v140 as u32)));
				v143 = any(&v5);
				if v143 {
					v145 = v89.wrapping_add(8u32);
					if v143 {
						if ((v145 < v81)) {
							(v89, v90) = (v145, v142);
							continue 'l15;
						} else {
							v94 = v142;
							break 'b16;
						}
					} else {
						v94 = v142;
						break 'b16;
					}
				} else {
					v94 = v142;
					break 'b16;
				}
			}
		} else {
			v94 = v66;
			break 'b16;
		}
	}
	'b22: {
		v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v106 = v39.wrapping_add(2u32.wrapping_mul(v55.wrapping_sub(1u32)));
		if ((v106 < v42)) {
			v155 = v106;
			break 'b22;
		} else {
			v155 = v42;
			break 'b22;
		}
	}
	'b28: {
		v156 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v155, 2u32);
		v158 = v83.wrapping_add(((v156 as u32)));
		v160 = v158.wrapping_add(v94.wrapping_mul(v103));
		if ((v160 < v42)) {
			v165 = v160;
			break 'b28;
		} else {
			v165 = v42;
			break 'b28;
		}
	}
	'b35: {
		v166 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v165, 8u32);
		if ((v103 >= 8u32)) {
			v169 = (!0u64);
			v176 = v169;
			break 'b35;
		} else {
			v174 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v176 = v174;
			break 'b35;
		}
	}
	return ((v166 & v176));
}

/// `consolidate_ranges`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e0659b3fa98c354(cx: Cx) {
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
	i53c1abc0aad89719(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, splat64(v5 as u64), v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e5c4778aa072dfc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i04f6fea71ca64a3b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `kept_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e5f7dd4c0cbe864(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v50: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v78: R<1>;
	let mut v82: bool;
	let mut v134: R<1>;
	let mut v84: u32;
	let mut v89: R<1>;
	let mut v91: u64;
	let mut v92: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v105: u32;
	let mut v125: R<1>;
	let mut v132: R<1>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1 as u64)) as *const u32).read_unaligned();
	v24 = fla((cx.fp as u64).wrapping_add(8192), 368);
	v25 = fla((cx.fp as u64).wrapping_add(39680), 368);
	v26 = fla((cx.fp as u64).wrapping_add(51456), 368);
	ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v2, a0, splat(v22 as u32));
	v28 = fla((cx.fp as u64).wrapping_add(93184), 368);
	cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v2, 368);
	cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v2, 368);
	v31 = fla((cx.fp as u64).wrapping_add(39984), 368);
	{ let i = words1(iota(0)); stj_u32(v2, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(39960), 368);
	{ let i = words1(iota(0)); stj_u64(v2, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(39944), 368);
	{ let i = words1(iota(0)); stj_u64(v2, a4, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(63488), 368);
	cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v2, 368);
	v40 = fla((cx.fp as u64).wrapping_add(19968), 368);
	cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v2, 368);
	cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v2, 368);
	v43 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v24);
	(v45, v46, v47) = (v2, v43, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v48 = any(&v45);
			if v48 {
				v53 = cne_r(v46, splat(4294967295u32 as u32));
				v54 = and_r(v45, v53);
				v55 = any(&v54);
				if v55 {
					'b9: {
						v58 = i40e98a567404a99b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v54, a0, v23, v46);
						v59 = v58;
						v60 = and_r(v54, v59);
						v61 = any(&v60);
						if v61 {
							v64 = i40e98a567404a99b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v60, a0, v22, v46);
							v65 = bsl_r(v60, v64, v58);
							v68 = v65;
							break 'b9;
						} else {
							v68 = v58;
							break 'b9;
						}
					}
					'b14: {
						v70 = ceq_r(v68, R([vdupq_n_u32(0); 1]));
						v71 = and_r(v54, v70);
						v72 = bic_r(v54, v71);
						v73 = any(&v72);
						if v73 {
							'b17: {
								if ((a6 != 0u64)) {
									'b22: {
										if v73 {
											if ((0u32 < a3)) {
												v84 = 0u32;
												'l25: loop {
													v85 = add_r(splat(a7 as u32), v47);
													v86 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v72, a0, v22, v46, v84);
													ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v72, a6, v85, v84, v86);
													if v73 {
														v105 = v84.wrapping_add(1u32);
														if v73 {
															if ((v105 < a3)) {
																v84 = v105;
																continue 'l25;
															} else {
																break 'b22;
															}
														} else {
															break 'b22;
														}
													} else {
														break 'b22;
													}
												}
											} else {
												break 'b22;
											}
										} else {
											break 'b22;
										}
									}
									v89 = add_r(splat(a7 as u32), v47);
									v91 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v92 = mul_r(splat(4u32 as u32), v89);
									{ let i = words1(v92); stj_u32(v72, a5, |j| ((0u64.wrapping_add((v91 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ib1de856d83d93ed0(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v72, a6, v89, a5);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							'b26: {
								v82 = (a8 != 0u64);
								if v82 {
									v115 = bsl_r(v72, ceq_r(a5, splat(a10 as u32)), splat(if v82 { u32::MAX } else { 0 }));
									v118 = v115;
									break 'b26;
								} else {
									v118 = splat(if v82 { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							'b33: {
								v119 = v118;
								v120 = and_r(v72, v119);
								v121 = any(&v120);
								if v121 {
									v125 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v47)));
									{ let i = words1(v125); stj_u64(v120, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v132 = bsl_r(v72, add_r(v47, splat(1u32 as u32)), v47);
							v78 = v132;
							break 'b14;
						} else {
							v78 = v47;
							break 'b14;
						}
					}
					if v55 {
						v134 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v54, v24);
						(v45, v46, v47) = (v54, v134, v78);
						continue 'l1;
					} else {
						v50 = v78;
						break 'b6;
					}
				} else {
					v50 = v47;
					break 'b6;
				}
			} else {
				v50 = v47;
				break 'b6;
			}
		}
		return v50;
	}
}

/// `merge_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e695c4d7ed7edfa(cx: Cx) {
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
	id2c960d5291c87c9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e6d161a16b80e69(cx: Cx) {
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
	ia565af7e427c0fd5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e6f7a388c7e6d5e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v11: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v11 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v11;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<1, 2>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<1, 2>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<1, 2>(cat_w(v48, R([vdupq_n_u32(0); 1]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<1, 2>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `runs_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e87d77e4c728957(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v52: u32;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v11 = (l64(a0)[first(&v3) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v24, v25, v26, v27) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(splat(v25 as u32), v18);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v41 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, splat(v25 as u32));
							v42 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a2, splat(v25 as u32));
							v44 = ne64(v41, v42);
							v45 = and_r(v37, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
							v47 = orr_r(v27, v45);
							v48 = bic_r(v37, v47);
							v49 = any(&v48);
							if v49 {
								v52 = v25.wrapping_add(1u32);
								(v24, v25, v26, v27) = (v48, v52, v46, v47);
								continue 'l3;
							} else {
								(v30, v31) = (v47, v46);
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
				v32 = bic_r(v3, v30);
				v33 = bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v20 = i52f74d54cf634409(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `wave_head_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e96e61eb2f7affb(cx: Cx) {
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
	i86a19bff4c944739(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e9a1fe775a52a1f(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `anti_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ea61271012ab288(cx: Cx) {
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
	i1f3cb43dff601581(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ea7a69dc6a28978(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			ib1f9efbc795e6d07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f0d9ab8a864a620(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v116: R<1>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<1>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v5, v95);
		v97 = bic_r(v5, v96);
		v98 = any(&v97);
		if v98 {
			v109 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v110 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i730500f4f1d11f52(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v64, v67, true);
			v112 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v97, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v97, 216);
			v116 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v117 = v64.wrapping_add(4u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v118);
			v120 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v119, v116);
			v122 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v97, 64);
			v125 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v127 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
			v128 = (((v117 as u64)) as *const u32).read_unaligned();
			v129 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v128);
			v130 = i4428f36ccdfc8409(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v109, v116, v78);
			sta_u32(add64(v125, cat_w(add_r(v127, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 1]))), v97, v78);
			return ;
		} else {
			return ;
		}
	}
}

/// `po_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f73242cedfeed7d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<2>, a7: bool, a8: R<2>) -> R<1> {
	let mut v7: R<1>;
	let mut v21: R<1>;
	let mut v23: u64;
	let mut v35: u32;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<2>;
	let mut v58: u32;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v64: R<1>;
	let mut v70: bool;
	let mut v103: bool;
	let mut v72: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v116: R<1>;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v128: bool;
	let mut v701: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v150: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v710: u32;
	let mut v711: R<1>;
	let mut v708: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v287: R<1>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v712: u64;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v325: R<1>;
	let mut v326: R<2>;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v332: R<1>;
	let mut v307: R<1>;
	let mut v725: R<2>;
	let mut v729: R<1>;
	let mut v732: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v277: u32;
	let mut v333: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v335: R<1>;
	let mut v734: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v346: u64;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v378: R<1>;
	let mut v379: u32;
	let mut v380: R<1>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v251: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: R<2>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v263: R<2>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v274: R<2>;
	let mut v275: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v646: R<2>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v375: u32;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v662: R<2>;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v663: R<2>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v615: u32;
	let mut v668: R<2>;
	let mut v671: R<1>;
	let mut v675: R<2>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v685: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v691: R<2>;
	let mut v693: R<2>;
	let mut v695: R<2>;
	let mut v697: R<1>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v545: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: bool;
	let mut v558: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v568: R<1>;
	let mut v559: R<1>;
	let mut v599: R<1>;
	let mut v602: R<2>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v608: R<2>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v593: R<1>;
	let mut v596: R<1>;
	let mut v570: R<1>;
	let mut v597: R<1>;
	'b4: {
		v7 = k;
		v21 = R([vdupq_n_u32(0); 1]);
		v23 = 0u64;
		v35 = 0u32;
		v42 = false;
		v44 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v45 = add64(a1, splat64(52u64 as u64));
		v46 = lda_u32(v45, v7);
		v48 = ceq_r(v46, splat(64u32 as u32));
		v49 = bic_r(v7, v48);
		v50 = lda_u32(v45, v49);
		v54 = bsl_w(v49, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v50, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v58 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v58 as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u8 as u32));
				v64 = add_r(v44, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v64, splat(4u32.wrapping_mul(v58) as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u32 as u32));
				v70 = any(&v7);
				if v70 {
					v72 = v58.wrapping_add(1u32);
					if v70 {
						if ((v72 < 64u32)) {
							v58 = v72;
							continue 'l3;
						} else {
							(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v103 = any(&v80);
			if v103 {
				v109 = ne64(v81, v54);
				v110 = and_r(v80, v109);
				v111 = any(&v110);
				if v111 {
					(v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127) = (v110, 0u32, v81, v82, v83, v84, v85, v86, v87, v88, v89, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v128 = any(&v116);
							if v128 {
								v143 = lda_u32(v45, v116);
								v145 = clt_r(splat(v117 as u32), v143);
								v146 = and_r(v116, v145);
								v147 = any(&v146);
								if v147 {
									'b37: {
										v150 = (v117 as u64);
										v154 = ne64(and_r(shr64(v118, (v150 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v155 = and_r(v146, v154);
										v156 = bic_r(v146, v155);
										v157 = bic_r(v156, v119);
										v158 = any(&v157);
										if v158 {
											'b43: {
												v161 = fla((cx.fp as u64).wrapping_add(13056), 4);
												v162 = i915790b03458b202(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v157, a0, a1, splat(v117 as u32), v118, v161);
												v163 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13056)) as *const u32).add(16 * r))));
												v164 = ceq_r(v163, splat(0u32 as u32));
												v165 = v164;
												v166 = bic_r(v157, v165);
												v167 = any(&v166);
												if v167 {
													v183 = ic0aa902a9f857848(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v166, a0, a1, splat(v117 as u32), v118);
													v185 = bsl_r(v166, ceq_r(v183, R([vdupq_n_u32(0); 1])), v164);
													v188 = v185;
													break 'b43;
												} else {
													v188 = v164;
													break 'b43;
												}
											}
											v189 = v188;
											v190 = and_r(v157, v189);
											v191 = orr_r(v155, v190);
											v192 = bic_r(v157, v191);
											v193 = bic_r(v192, v119);
											v194 = any(&v193);
											if v194 {
												v196 = fla((cx.fp as u64).wrapping_add(13312), 48);
												v197 = fla((cx.fp as u64).wrapping_add(29440), 48);
												ica0cecfcb13d7117(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v193, a0, a1, splat(v117 as u32), v118, v197);
												v199 = fla((cx.fp as u64).wrapping_add(31232), 48);
												cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(29440), &v193, 48);
												v201 = fla((cx.fp as u64).wrapping_add(14848), 48);
												cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(31232), &v193, 48);
												cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(14848), &v193, 48);
												v205 = ld_u64(((cx.fp as u64).wrapping_add(14848).wrapping_add(8u64)) as *const u8, iota(0), 48);
												v207 = ld_u64(((cx.fp as u64).wrapping_add(14848).wrapping_add(24u64)) as *const u8, iota(0), 48);
												v209 = ld_u32(((cx.fp as u64).wrapping_add(14848).wrapping_add(40u64)) as *const u8, iota(0), 48);
												v211 = ld_u32(((cx.fp as u64).wrapping_add(14848).wrapping_add(44u64)) as *const u8, iota(0), 48);
												v212 = bsl_w(v193, v205, v120);
												v213 = bsl_w(v193, v207, v121);
												v214 = bsl_r(v193, v209, v122);
												v215 = bsl_r(v193, v211, v123);
												v217 = ceq_r(v215, splat(0u32 as u32));
												v218 = and_r(v193, v217);
												v219 = bsl_r(v218, splat(if false { u32::MAX } else { 0 }), v124);
												v220 = orr_r(v119, v218);
												v221 = bic_r(v193, v191);
												v222 = bic_r(v221, v220);
												v223 = any(&v222);
												if v223 {
													'b69: {
														v226 = i9bc839877853a1f6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v222, v196, v125, v126);
														v227 = bsl_w(v222, v226, v125);
														v228 = ge64(splat64(4294967295u64 as u64), v126);
														v231 = and_r(v228, ge64(splat64(4294967295u64 as u64), v212));
														v232 = and_r(v222, v231);
														v234 = shr64(mul64(v126, v212), (16u64 as u32) % 64);
														v235 = bic_r(v222, v191);
														v236 = bic_r(v235, v232);
														v237 = any(&v236);
														if v237 {
															v241 = ge64(v126, v212);
															v242 = bic_r(v236, v241);
															v243 = bsl_w(v242, v212, v126);
															v244 = bsl_w(v242, v126, v212);
															v246 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v236, shr64(v243, (16u64 as u32) % 64), v244);
															v247 = bsl_w(v236, v246, v234);
															v250 = v247;
															break 'b69;
														} else {
															v250 = v234;
															break 'b69;
														}
													}
													'b81: {
														v251 = bsl_w(v222, v250, v126);
														if a7 {
															v256 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v117 as u32)), R([vdupq_n_u32(0); 1])));
															sta_u8(v256, v222, and_r(v214, splat(0xff)));
															v259 = add_r(v44, splat(152u32 as u32));
															v263 = add64(a6, cat_w(add_r(v259, splat(4u32.wrapping_mul(v117) as u32)), R([vdupq_n_u32(0); 1])));
															v265 = lt64(splat64(4294967295u64 as u64), v213);
															v266 = bic_r(v222, v265);
															sta_u32(v263, v222, bsl_r(v266, (lo::<1, 2>(v213)), splat(4294967295u32 as u32)));
															break 'b81;
														} else {
															break 'b81;
														}
													}
													v274 = bsl_w(v222, orr_r(v118, splat64(1u64.wrapping_shl(v150 as u32) as u64)), v118);
													v275 = bsl_r(v222, splat(if true { u32::MAX } else { 0 }), v127);
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v220, v274, v212, v213, v214, v215, v219, v227, v251, v275);
													break 'b37;
												} else {
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v220, v118, v212, v213, v214, v215, v219, v125, v126, v127);
													break 'b37;
												}
											} else {
												(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v119, v118, v120, v121, v122, v123, v124, v125, v126, v127);
												break 'b37;
											}
										} else {
											(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v119, v118, v120, v121, v122, v123, v124, v125, v126, v127);
											break 'b37;
										}
									}
									v180 = bic_r(v146, v170);
									v181 = any(&v180);
									if v181 {
										v277 = v117.wrapping_add(1u32);
										(v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127) = (v180, v277, v171, v170, v172, v173, v174, v175, v176, v177, v178, v179);
										continue 'l16;
									} else {
										(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v170, v179, v172, v173, v171, v176, v177, v178, v174, v175);
										break 'b26;
									}
								} else {
									(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v119, v127, v120, v121, v118, v124, v125, v126, v122, v123);
									break 'b26;
								}
							} else {
								(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v119, v127, v120, v121, v118, v124, v125, v126, v122, v123);
								break 'b26;
							}
						}
						'b40: {
							v140 = bic_r(v110, v130);
							v141 = any(&v140);
							if v141 {
								v280 = v131;
								v281 = and_r(v140, v280);
								v282 = bic_r(v140, v281);
								v283 = bic_r(v282, v130);
								v284 = any(&v283);
								if v284 {
									v309 = fla((cx.fp as u64).wrapping_add(13056), 48);
									{ let i = words1(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v311 = fla((cx.fp as u64).wrapping_add(13064), 48);
									{ let i = words1(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v313 = bsl_w(v283, splat64(0u64 as u64), v90);
									v314 = fla((cx.fp as u64).wrapping_add(13072), 48);
									{ let i = words1(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v316 = bsl_w(v283, splat64(0u64 as u64), v132);
									v317 = fla((cx.fp as u64).wrapping_add(13080), 48);
									{ let i = words1(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v319 = bsl_w(v283, splat64(0u64 as u64), v91);
									v320 = fla((cx.fp as u64).wrapping_add(13088), 48);
									{ let i = words1(iota(0)); stj_u64(v283, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v322 = bsl_w(v283, splat64(0u64 as u64), v133);
									v323 = fla((cx.fp as u64).wrapping_add(13096), 48);
									{ let i = words1(iota(0)); stj_u32(v283, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v325 = bsl_r(v283, splat(0u32 as u32), v92);
									v326 = fla((cx.fp as u64).wrapping_add(13100), 48);
									{ let i = words1(iota(0)); stj_u32(v283, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									(v330, v331, v332) = (v283, 0u32, splat(if false { u32::MAX } else { 0 }));
									'l46: loop {
										'b58: {
											v333 = any(&v330);
											if v333 {
												v337 = lda_u32(v45, v330);
												v338 = clt_r(splat(v331 as u32), v337);
												v341 = and_r(v338, ceq_r(v332, R([vdupq_n_u32(0); 1])));
												v342 = and_r(v330, v341);
												v343 = any(&v342);
												if v343 {
													'b70: {
														v346 = (v331 as u64);
														v349 = eq64(and_r(shr64(v134, (v346 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
														v350 = v349;
														v351 = and_r(v342, v350);
														v352 = any(&v351);
														if v352 {
															v355 = ib01d43f193ad8ff7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v351, a0, a1, splat(v331 as u32));
															v356 = bsl_r(v351, v355, v349);
															v359 = v356;
															break 'b70;
														} else {
															v359 = v349;
															break 'b70;
														}
													}
													'b82: {
														v360 = v359;
														v361 = and_r(v342, v360);
														v362 = any(&v361);
														if v362 {
															v364 = ic0aa902a9f857848(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v361, a0, a1, splat(v331 as u32), v134);
															v365 = bsl_r(v361, v364, v359);
															v368 = v365;
															break 'b82;
														} else {
															v368 = v359;
															break 'b82;
														}
													}
													v369 = v368;
													v370 = and_r(v342, v369);
													v371 = bsl_r(v370, splat(if true { u32::MAX } else { 0 }), v332);
													v372 = bic_r(v342, v130);
													v373 = any(&v372);
													if v373 {
														v375 = v331.wrapping_add(1u32);
														(v330, v331, v332) = (v372, v375, v371);
														continue 'l46;
													} else {
														v335 = v371;
														break 'b58;
													}
												} else {
													v335 = v332;
													break 'b58;
												}
											} else {
												v335 = v332;
												break 'b58;
											}
										}
										'b72: {
											if v284 {
												(v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395) = (v283, 0u32, v130, v93, v94, v95, v96, v97, v98, v99, v135, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }), v313, v316, v319, v322, v325);
												'l71: loop {
													'b83: {
														v397 = ceq_r(a3, splat(2u32 as u32));
														v398 = and_r(v378, v397);
														v399 = bic_r(v378, v397);
														v401 = lda_u64(add64(a1, splat64(16u64 as u64)), v398);
														v406 = lda_u8(add64(v401, cat_w(add_r(add_r(v44, splat(24u32 as u32)), splat(v379 as u32)), R([vdupq_n_u32(0); 1]))), v398);
														v408 = bsl_r(v399, splat(v379 as u32), v406);
														v409 = lda_u32(v45, v378);
														v410 = cge_r(v408, v409);
														v415 = orr_r(v410, ne64(and_r(shrv64(v134, and_r(lo::<1, 2>(cat_w(v408, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v416 = v415;
														v417 = bic_r(v378, v416);
														v418 = any(&v417);
														if v418 {
															v441 = ib01d43f193ad8ff7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v417, a0, a1, v408);
															v443 = bsl_r(v417, ceq_r(v441, R([vdupq_n_u32(0); 1])), v415);
															v446 = v443;
															break 'b83;
														} else {
															v446 = v415;
															break 'b83;
														}
													}
													'b94: {
														v447 = v446;
														v448 = and_r(v378, v447);
														v449 = bic_r(v378, v448);
														v450 = bic_r(v449, v380);
														v451 = any(&v450);
														if v451 {
															'b96: {
																v453 = v335;
																v454 = and_r(v450, v453);
																v455 = any(&v454);
																if v455 {
																	v477 = ic0aa902a9f857848(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v454, a0, a1, v408, v134);
																	v479 = bsl_r(v454, ceq_r(v477, R([vdupq_n_u32(0); 1])), v335);
																	v482 = v479;
																	break 'b96;
																} else {
																	v482 = v335;
																	break 'b96;
																}
															}
															v483 = v482;
															v484 = and_r(v450, v483);
															v485 = orr_r(v448, v484);
															v486 = bic_r(v450, v485);
															v487 = bic_r(v486, v380);
															v488 = any(&v487);
															if v488 {
																v490 = fla((cx.fp as u64).wrapping_add(15616), 48);
																v491 = fla((cx.fp as u64).wrapping_add(29440), 48);
																ica0cecfcb13d7117(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v487, a0, a1, v408, v134, v491);
																v493 = fla((cx.fp as u64).wrapping_add(31232), 48);
																cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(29440), &v487, 48);
																v495 = fla((cx.fp as u64).wrapping_add(17152), 48);
																cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(31232), &v487, 48);
																cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(17152), &v487, 48);
																v499 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(0u64)) as *const u8, iota(0), 48);
																v501 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(8u64)) as *const u8, iota(0), 48);
																v503 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(16u64)) as *const u8, iota(0), 48);
																v505 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(24u64)) as *const u8, iota(0), 48);
																v507 = ld_u64(((cx.fp as u64).wrapping_add(17152).wrapping_add(32u64)) as *const u8, iota(0), 48);
																v509 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(40u64)) as *const u8, iota(0), 48);
																v511 = ld_u32(((cx.fp as u64).wrapping_add(17152).wrapping_add(44u64)) as *const u8, iota(0), 48);
																v512 = bsl_w(v487, v499, v381);
																v513 = bsl_w(v487, v501, v382);
																v514 = bsl_w(v487, v503, v383);
																v515 = bsl_w(v487, v505, v384);
																v516 = bsl_w(v487, v507, v385);
																v517 = bsl_r(v487, v509, v386);
																v518 = bsl_r(v487, v511, v387);
																v520 = ceq_r(v518, splat(0u32 as u32));
																v521 = and_r(v487, v520);
																v522 = bsl_r(v521, splat(if false { u32::MAX } else { 0 }), v388);
																v523 = orr_r(v380, v521);
																v524 = bic_r(v487, v485);
																v525 = bic_r(v524, v523);
																v526 = any(&v525);
																if v526 {
																	'b114: {
																		v529 = fla((cx.fp as u64).wrapping_add(18688), 4);
																		v530 = i915790b03458b202(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v525, a0, a1, v408, v134, v529);
																		v531 = cne_r(v530, splat(0u32 as u32));
																		v532 = and_r(v531, splat(1));
																		v534 = ceq_r(v389, splat(4294967295u32 as u32));
																		v535 = bic_r(v525, v534);
																		v536 = any(&v535);
																		if v536 {
																			'b117: {
																				v540 = cne_r(a3, splat(1u32 as u32));
																				v541 = bic_r(v535, v540);
																				v542 = any(&v541);
																				if v542 {
																					'b122: {
																						v552 = and_r(v531, ceq_r(v390, R([vdupq_n_u32(0); 1])));
																						v553 = v552;
																						v554 = bic_r(v541, v553);
																						v555 = any(&v554);
																						if v555 {
																							'b123: {
																								v562 = ceq_r(v532, and_r(v390, splat(1)));
																								v563 = v562;
																								v564 = and_r(v554, v563);
																								v565 = any(&v564);
																								if v565 {
																									v572 = fla((cx.fp as u64).wrapping_add(19968), 48);
																									cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(15616), &v564, 48);
																									v574 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																									v575 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v564, v574, 65536u64);
																									v576 = fla((cx.fp as u64).wrapping_add(19976), 48);
																									v577 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																									v578 = add64(v575, v577);
																									v580 = lt64(v578, v575);
																									v581 = bic_r(v564, v580);
																									v582 = bsl_w(v581, v578, splat64(18446744073709551615u64 as u64));
																									cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(13056), &v564, 48);
																									v584 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																									v585 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v564, v584, 65536u64);
																									v586 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																									v587 = add64(v585, v586);
																									v589 = lt64(v587, v585);
																									v590 = bic_r(v564, v589);
																									v593 = bsl_r(v564, lt64(v582, bsl_w(v590, v587, splat64(18446744073709551615u64 as u64))), v562);
																									v596 = v593;
																									break 'b123;
																								} else {
																									v596 = v562;
																									break 'b123;
																								}
																							}
																							v597 = bsl_r(v554, v596, v552);
																							v568 = v597;
																							break 'b122;
																						} else {
																							v568 = v552;
																							break 'b122;
																						}
																					}
																					v570 = bsl_r(v541, and_r(v568, splat(1)), splat((0i64 as i32) as u32));
																					v558 = v570;
																					break 'b117;
																				} else {
																					v558 = splat((0i64 as i32) as u32);
																					break 'b117;
																				}
																			}
																			v559 = bsl_r(v535, v558, splat((1i64 as i32) as u32));
																			v545 = v559;
																			break 'b114;
																		} else {
																			v545 = splat((1i64 as i32) as u32);
																			break 'b114;
																		}
																	}
																	v547 = cne_r(v545, R([vdupq_n_u32(0); 1]));
																	v548 = and_r(v525, v547);
																	v549 = any(&v548);
																	if v549 {
																		v599 = bsl_r(v548, v408, v389);
																		{ let i = words1(iota(0)); stj_u64(v548, v512, |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		{ let i = words1(iota(0)); stj_u64(v548, v513, |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v602 = bsl_w(v548, v513, v391);
																		{ let i = words1(iota(0)); stj_u64(v548, v514, |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v604 = bsl_w(v548, v514, v392);
																		{ let i = words1(iota(0)); stj_u64(v548, v515, |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v606 = bsl_w(v548, v515, v393);
																		{ let i = words1(iota(0)); stj_u64(v548, v516, |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v608 = bsl_w(v548, v516, v394);
																		{ let i = words1(iota(0)); stj_u32(v548, v517, |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v610 = bsl_r(v548, v517, v395);
																		{ let i = words1(iota(0)); stj_u32(v548, v518, |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																		v612 = bsl_r(v548, v531, v390);
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v523, v512, v513, v514, v515, v516, v517, v518, v522, v599, v612, v602, v604, v606, v608, v610);
																		break 'b94;
																	} else {
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v523, v512, v513, v514, v515, v516, v517, v518, v522, v389, v390, v391, v392, v393, v394, v395);
																		break 'b94;
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v523, v512, v513, v514, v515, v516, v517, v518, v522, v389, v390, v391, v392, v393, v394, v395);
																	break 'b94;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395);
																break 'b94;
															}
														} else {
															(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395);
															break 'b94;
														}
													}
													v474 = bic_r(v378, v458);
													v475 = any(&v474);
													if v475 {
														v615 = v379.wrapping_add(1u32);
														if v475 {
															if ((v615 < 64u32)) {
																(v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395) = (v474, v615, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473);
																continue 'l71;
															} else {
																(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
																break 'b72;
															}
														} else {
															(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
															break 'b72;
														}
													} else {
														(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
														break 'b72;
													}
												}
											} else {
												(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v130, splat(4294967295u32 as u32), v135, splat(if false { u32::MAX } else { 0 }), v313, v325, v319, v316, v322, v93, v94, v95, v96, v97, v98, v99);
												break 'b72;
											}
										}
										v436 = bic_r(v283, v420);
										v437 = any(&v436);
										if v437 {
											v624 = ceq_r(v421, splat(4294967295u32 as u32));
											v625 = and_r(v436, v624);
											v626 = bsl_r(v625, splat(if false { u32::MAX } else { 0 }), v422);
											v627 = orr_r(v420, v625);
											v628 = bic_r(v436, v281);
											v629 = bic_r(v628, v627);
											v630 = any(&v629);
											if v630 {
												'b95: {
													v634 = ceq_r(v423, R([vdupq_n_u32(0); 1]));
													v635 = and_r(v629, v634);
													v637 = bsl_r(v635, add_r(v100, splat(1u32 as u32)), v100);
													v638 = i9bc839877853a1f6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v629, v309, v136, v137);
													v639 = bsl_w(v629, v638, v136);
													v640 = ge64(splat64(4294967295u64 as u64), v137);
													v643 = and_r(v640, ge64(splat64(4294967295u64 as u64), v424));
													v644 = and_r(v629, v643);
													v646 = shr64(mul64(v137, v424), (16u64 as u32) % 64);
													v647 = bic_r(v629, v281);
													v648 = bic_r(v647, v644);
													v649 = any(&v648);
													if v649 {
														v653 = ge64(v137, v424);
														v654 = bic_r(v648, v653);
														v655 = bsl_w(v654, v424, v137);
														v656 = bsl_w(v654, v137, v424);
														v658 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v648, shr64(v655, (16u64 as u32) % 64), v656);
														v659 = bsl_w(v648, v658, v646);
														v662 = v659;
														break 'b95;
													} else {
														v662 = v646;
														break 'b95;
													}
												}
												'b105: {
													v663 = bsl_w(v629, v662, v137);
													if a7 {
														v668 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), v421), R([vdupq_n_u32(0); 1])));
														sta_u8(v668, v629, and_r(v425, splat(0xff)));
														v671 = add_r(v44, splat(152u32 as u32));
														v675 = add64(a6, cat_w(add_r(v671, mul_r(splat(4u32 as u32), v421)), R([vdupq_n_u32(0); 1])));
														v677 = lt64(splat64(4294967295u64 as u64), v426);
														v678 = bic_r(v629, v677);
														sta_u32(v675, v629, bsl_r(v678, (lo::<1, 2>(v426)), splat(4294967295u32 as u32)));
														v685 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v101), R([vdupq_n_u32(0); 1])));
														sta_u8(v685, v629, and_r(v421, splat(0xff)));
														break 'b105;
													} else {
														break 'b105;
													}
												}
												v691 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v421, R([vdupq_n_u32(0); 1]))), splat(63)));
												v693 = bsl_w(v629, orr_r(v102, v691), v102);
												v695 = bsl_w(v629, orr_r(v134, v691), v134);
												v697 = bsl_r(v629, add_r(v101, splat(1u32 as u32)), v101);
												(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v627, v695, v427, v428, v626, v639, v663, v424, v426, v425, v429, v430, v431, v432, v433, v434, v435, v637, v697, v693);
												break 'b40;
											} else {
												(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v627, v134, v427, v428, v626, v136, v137, v424, v426, v425, v429, v430, v431, v432, v433, v434, v435, v100, v101, v102);
												break 'b40;
											}
										} else {
											(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v420, v134, v427, v428, v422, v136, v137, v424, v426, v425, v429, v430, v431, v432, v433, v434, v435, v100, v101, v102);
											break 'b40;
										}
									}
								} else {
									(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
									break 'b40;
								}
							} else {
								(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
								break 'b40;
							}
						}
						v307 = bic_r(v110, v287);
						(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v307, v288, v287, v289, v290, v138, v139, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306);
						continue 'l4;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b23: {
			v105 = bic_r(v7, v82);
			v106 = any(&v105);
			if v106 {
				'b29: {
					if a7 {
						if v106 {
							(v710, v711) = (0u32, v101);
							'l34: loop {
								'b47: {
									v712 = (v710 as u64);
									v716 = eq64(and_r(shr64(v102, (v712 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v717 = and_r(v105, v716);
									v718 = any(&v717);
									if v718 {
										v725 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v711), R([vdupq_n_u32(0); 1])));
										sta_u8(v725, v717, splat(((v710 as u8)) as u32));
										v729 = bsl_r(v717, add_r(v711, splat(1u32 as u32)), v711);
										v732 = v729;
										break 'b47;
									} else {
										v732 = v711;
										break 'b47;
									}
								}
								if v106 {
									v734 = v710.wrapping_add(1u32);
									if v106 {
										if ((v734 < 64u32)) {
											(v710, v711) = (v734, v732);
											continue 'l34;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					} else {
						break 'b29;
					}
				}
				sta_u64(a4, v105, v88);
				sta_u32(a5, v105, v100);
				sta_u32(a8, v105, v101);
				v708 = bsl_r(v105, splat(if true { u32::MAX } else { 0 }), v87);
				v701 = v708;
				break 'b23;
			} else {
				v701 = v87;
				break 'b23;
			}
		}
		return v701;
	}
}

/// `k0_is_shape`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fd3bdd4325e139a(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v19: i64;
	let mut v42: bool;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v40: bool;
	let mut v45: u64;
	let mut v50: u32;
	let mut v51: i64;
	let mut v52: i64;
	let mut v53: bool;
	'b3: {
		v2 = k;
		v18 = a0.wrapping_add(224u64);
		v19 = (((v18 as u64)) as *const i64).read_unaligned();
		if ((v19 == (0i64 as i64))) {
			v42 = false;
			break 'b3;
		} else {
			v24 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
			v25 = a0.wrapping_add(8u64);
			v26 = (((v25 as u64)) as *const u64).read_unaligned();
			v27 = a0.wrapping_add(40u64);
			v28 = (((v25 as u64)) as *const u64).read_unaligned();
			v29 = id89d31266a2c5596(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v26, v27, v28, a1);
			v34 = (((v24.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v29)) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v34 & 65535u32)) != 18u32)) {
				v42 = false;
				break 'b3;
			} else {
				v39 = ie63efecfe5f38b92(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1, 2u32);
				v40 = (v39 != 4294967295u32);
				if v40 {
					v45 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v50 = (((v45.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
					v51 = (v50 as i64);
					v52 = (((v18 as u64)) as *const i64).read_unaligned();
					v53 = (v51 == v52);
					v42 = v53;
					break 'b3;
				} else {
					v42 = v40;
					break 'b3;
				}
			}
		}
	}
	return v42;
}

/// `order_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fdd8cd3a5f5fac2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v38: bool;
	let mut v28: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: bool;
	'b3: {
		v1 = k;
		v11 = (cx.fp as u64).wrapping_add(12032);
		if39097b8ab2f928b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, a1, a2);
		v13 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 144);
		v16 = (((v11.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v11.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v20);
		v23 = v21.wrapping_add(((v18 as u64)));
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((v24 >= v16)) {
			v38 = false;
			break 'b3;
		} else {
			v28 = 16u32.wrapping_mul(v24);
			(((v23 as u64)) as *mut u32).write_unaligned(v28);
			v32 = v21.wrapping_add(((v18.wrapping_add(4u32) as u64)));
			v33 = (((v32 as u64)) as *const u32).read_unaligned();
			(((v32 as u64)) as *mut u32).write_unaligned(((v33 ^ 1u32)));
			v36 = (v28 < v16);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80860005638c8526(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i61eb9f4ecf81e333(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i176878efc117b710(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i708cbc3577f408ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i809c62700d66a6be(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v1: R<1>;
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
	v23 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v55 as u32)));
	v58 = (cx.fp as u64).wrapping_add(19712);
	(((v58 as u64)) as *mut u64).write_unaligned(v23.wrapping_add(((v29 as u64))));
	v62 = (cx.fp as u64).wrapping_add(19720);
	(((v62 as u64)) as *mut u64).write_unaligned(v37.wrapping_add(((v43 as u64))));
	v66 = (cx.fp as u64).wrapping_add(19728);
	(((v66 as u64)) as *mut u64).write_unaligned(v57);
	v68 = (cx.fp as u64).wrapping_add(19736);
	(((v68 as u64)) as *mut u64).write_unaligned(a2);
	v70 = (cx.fp as u64).wrapping_add(19744);
	(((v70 as u64)) as *mut u64).write_unaligned(0u64);
	v72 = (((v62 as u64)) as *const u64).read_unaligned();
	i20aa398df72222ea(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, v49, v58.wrapping_add(40u64));
	v75 = (cx.fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v77 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((v75 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v79 = (cx.fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	return ;
}

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d42f776106ffcb(cx: Cx) {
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
	i49acb809e06eb78f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81051843f2f51ec4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v15 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28928);
		i25a407740b46c3ae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44).wrapping_mul(v46);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

