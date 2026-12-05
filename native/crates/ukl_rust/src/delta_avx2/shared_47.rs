//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_ixmarks`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e68ff79b1618492(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: u32;
	let mut v69: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v123: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: R<1>;
	let mut v160: R<1>;
	let mut v162: R<2>;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v179: R<1>;
	let mut v182: R<1>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v22 = fla((cx.fp as u64).wrapping_add(3584), 480);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 480), l64(a2), &v3, 480);
	v24 = fla((cx.fp as u64).wrapping_add(3804), 480);
	v25 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v26 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v25); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v27 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
	v28 = bsl_r(v3, { let w0 = words1(a4); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v29 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 480);
	v31 = cge_r(v26, v29);
	v32 = and_r(v3, v31);
	v33 = bic_r(v3, v32);
	v34 = any(&v33);
	if v34 {
		v36 = i6415297ba7adb90d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v33, a0, v22, v26);
		v37 = fla((cx.fp as u64).wrapping_add(22784), 480);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(3584), &v33, 480);
		v39 = i6415297ba7adb90d(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v33, a0, v37, v26);
		v43 = lda_u32(add64(a0, cat_w(add_r(v39, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v33);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = and_r(v33, v45);
		v47 = orr_r(v32, v46);
		v48 = bic_r(v33, v47);
		v49 = any(&v48);
		if v49 {
			v52 = lda_u64(a1, v48);
			v57 = lda_u32(add64(v52, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v48);
			v58 = lda_u64(a1, v48);
			v59 = add64(a1, splat64(20u64 as u64));
			v60 = lda_u32(v59, v48);
			v65 = lda_u64(add64(v58, cat_w(add_r(v60, mul_r(splat(8u32 as u32), v57)), R([vdupq_n_u32(0); 1]))), v48);
			v66 = add_r(v36, splat(32u32 as u32));
			v67 = (!3u32);
			v69 = cat_w(and_r(v66, splat(v67 as u32)), R([vdupq_n_u32(0); 1]));
			v72 = lda_u32(add64(a0, cat_w(v66, R([vdupq_n_u32(0); 1]))), v48);
			v76 = lo::<1, 2>(add64(v69, mul64(sx64(v72), splat64((4i64 as i64) as u64))));
			v77 = lo::<1, 2>(v65);
			v78 = fla((cx.fp as u64).wrapping_add(3812), 480);
			v79 = ld_u32(((cx.fp as u64).wrapping_add(3812)) as *const u8, iota(0), 480);
			v86 = lda_u32(add64(a0, cat_w(add_r(v76, mul_r(splat(4u32 as u32), and_r(v77, sub_r(v79, splat(1u32 as u32))))), R([vdupq_n_u32(0); 1]))), v48);
			v88 = lo::<1, 2>(shr64(v65, (32u64 as u32) % 64));
			v89 = (!1u32);
			v90 = and_r(v88, splat(v89 as u32));
			(v93, v94, v95) = (v48, v28, v9);
			'l5: loop {
				v96 = any(&v93);
				if v96 {
					v98 = cgt_r(v94, v86);
					v102 = and_r(v98, cgt_r(add_r(v94, splat(8u32 as u32)), v28));
					v103 = and_r(v93, v102);
					v104 = any(&v103);
					if v104 {
						'b14: {
							v107 = lda_u64(a1, v103);
							v108 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
							v116 = lda_u32(add64(v107, cat_w(add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v26, v108), v94), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v103);
							v117 = lda_u64(a1, v103);
							v118 = lda_u32(v59, v103);
							v123 = lda_u64(add64(v117, cat_w(add_r(v118, mul_r(splat(8u32 as u32), v116)), R([vdupq_n_u32(0); 1]))), v103);
							v128 = cne_r(and_r((lo::<1, 2>(shr64(v123, (32u64 as u32) % 64))), splat(v89 as u32)), v90);
							v129 = and_r(v103, v128);
							v130 = bic_r(v103, v95);
							v131 = bic_r(v130, v129);
							v132 = bic_r(v131, v47);
							v133 = any(&v132);
							if v133 {
								'b15: {
									v136 = add64(v22, splat64(232u64 as u64));
									v137 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
									v138 = bsl_r(v132, { let w0 = words1(v116); let w1 = words1(v137); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v139 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 480);
									v140 = bsl_r(v132, { let w0 = words1(v57); let w1 = words1(v139); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v141 = add64(v22, splat64(56u64 as u64));
									v142 = cat_w(v26, R([vdupq_n_u32(0); 1]));
									v144 = add64(v141, mul64(v142, splat64(32u64 as u64)));
									v145 = add64(v22, splat64(16u64 as u64));
									v148 = lda_u32(add64(v145, mul64(v142, splat64(4u64 as u64))), v132);
									v149 = i9a85ec64510758da(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v132, v136, v138, v140, v144, v148);
									v150 = v149;
									v151 = and_r(v132, v150);
									v152 = any(&v151);
									if v152 {
										v160 = add_r(v36, splat(48u32 as u32));
										v162 = cat_w(and_r(v160, splat(v67 as u32)), R([vdupq_n_u32(0); 1]));
										v165 = lda_u32(add64(a0, cat_w(v160, R([vdupq_n_u32(0); 1]))), v151);
										v169 = lo::<1, 2>(add64(v162, mul64(sx64(v165), splat64((4i64 as i64) as u64))));
										v173 = add64(a0, cat_w(add_r(v169, mul_r(splat(4u32 as u32), v28)), R([vdupq_n_u32(0); 1])));
										v174 = lda_u32(v173, v151);
										sta_u32(v173, v151, orr_r(v174, splat(1u32 as u32)));
										break 'b15;
									} else {
										break 'b15;
									}
								}
								v179 = orr_r(v95, v132);
								v155 = v179;
								break 'b14;
							} else {
								v155 = v95;
								break 'b14;
							}
						}
						v156 = bic_r(v103, v155);
						v157 = bic_r(v156, v47);
						v158 = any(&v157);
						if v158 {
							v182 = bsl_r(v157, sub_r(v94, splat(1u32 as u32)), v94);
							(v93, v94, v95) = (v157, v182, v155);
							continue 'l5;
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
}

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e8955a00d9091ad(cx: Cx, k: R<1>, a0: u32, a1: u32, a2: u64) -> u32 {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = (a0 as u64);
	v34 = ((v30 ^ (((a1 as u64)).wrapping_shl(40u64 as u32)))).wrapping_mul(11400714819323198485u64);
	v36 = (v34 ^ v29.wrapping_mul(14029467366897019727u64));
	return (((((v36 ^ v36.wrapping_shr(29u64 as u32))).wrapping_shr(32u64 as u32)) as u32));
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e9dcfc9885bd09f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = i6439c6ce2d3409c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `rr_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ea6820b1d748419(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v25: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i3c8ffae8525e7ed3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, splat(v15 as u32), splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = i739ca91fcaa49d09(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v30, a0, v18);
					v39 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = ib912799e491ece91(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v43, a0, a1, v18);
						v48 = bsl_r(v43, v47, v18);
						(v17, v18, v19, v20) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `wave_semi_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ebfef761d39c420(cx: Cx) {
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
	i6284d5697e82e942(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ed30fc6ce807cb4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: u64;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v174: R<2>;
	let mut v178: R<2>;
	let mut v170: u32;
	let mut v182: u32;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v186: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
				if ((0u32 < v47)) {
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v61, v114);
							if v116 {
								'b28: {
									v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
									v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
									v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
									cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v115, 176);
									v148 = fla((cx.fp as u64).wrapping_add(27904), 216);
									v149 = fla((cx.fp as u64).wrapping_add(34816), 216);
									i0b4d222b3317e6ed(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, v142, v145, true);
									v151 = fla((cx.fp as u64).wrapping_add(66560), 216);
									cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(66560), &v115, 216);
									cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(34816), &v115, 216);
									v154 = fla((cx.fp as u64).wrapping_add(41728), 64);
									v155 = v142.wrapping_add(4u64);
									v156 = (((v155 as u64)) as *const u32).read_unaligned();
									v157 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v156 as u32));
									v158 = fla((cx.fp as u64).wrapping_add(28116), 216);
									v159 = ld_u32(((cx.fp as u64).wrapping_add(28116)) as *const u8, iota(0), 216);
									v160 = fla((cx.fp as u64).wrapping_add(43776), 64);
									v161 = (l64(v157)[first(&v115) & 7] as u64);
									v163 = eq64(v157, splat64(v161 as u64));
									v164 = bic_r(v115, v163);
									v165 = any(&v164);
									if v165 {
										i37bfe693f9481147(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v157, v159);
										v174 = fla((cx.fp as u64).wrapping_add(49664), 64);
										cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(49664), &v115, 64);
										break 'b28;
									} else {
										i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v161, v159);
										v178 = fla((cx.fp as u64).wrapping_add(49664), 64);
										cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(49664), &v115, 64);
										break 'b28;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(43776), &v115, 64);
								v182 = (((v155 as u64)) as *const u32).read_unaligned();
								v183 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v182 as u32));
								v184 = ld_u32(((cx.fp as u64).wrapping_add(28116)) as *const u8, iota(0), 216);
								v168 = v184;
								break 'b27;
							} else {
								v168 = splat(v44 as u32);
								break 'b27;
							}
						}
						v170 = (words1(bsl_r(v137, splat(0u32 as u32), v168))[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v170);
						if v62 {
							v186 = v85.wrapping_add(1u32);
							if v62 {
								if ((v186 < v47)) {
									v85 = v186;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_hole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ee9526312443e6a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v47: R<1>;
	v1 = k;
	v9 = (l64(a0)[first(&v1) & 7] as u64);
	v11 = eq64(a0, splat64(v9 as u64));
	v12 = bic_r(v1, v11);
	v13 = any(&v12);
	if v13 {
		v15 = add64(a0, splat64(324u64 as u64));
		v16 = lda_u32(v15, v1);
		v17 = lda_u32(v15, v1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a1), splat(0u32 as u32))));
		(v25, v26) = (v1, splat(0u32 as u32));
		'l3: loop {
			v27 = any(&v25);
			if v27 {
				v30 = clt_r(v26, v16);
				v31 = and_r(v25, v30);
				v32 = any(&v31);
				if v32 {
					v38 = add64(a0, cat_w(add_r(v21, mul_r(splat(4u32 as u32), v26)), R([vdupq_n_u32(0); 1])));
					v40 = ceq_r(v26, splat(0u32 as u32));
					v41 = bic_r(v31, v40);
					sta_u32(v38, v31, bsl_r(v41, splat(0u32 as u32), splat(4294967295u32 as u32)));
					if v32 {
						v47 = bsl_r(v31, add_r(v26, splat(1u32 as u32)), v26);
						(v25, v26) = (v31, v47);
						continue 'l3;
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
		ifa57f1583d458002(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1);
		return ;
	}
}

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f212e26ea30964d(cx: Cx) {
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
	ie1ea1a5cfee894fb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_count_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f328d4e35ca6712(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
		v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = i65ccf7c4c739ed11(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, a2, a3, a4, v19);
		v22 = ceq_r(v20, splat(4294967295u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v23, a0, v19, v20);
			v27 = fla((cx.fp as u64).wrapping_add(14592), 80);
			ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v23, a0, v26);
			v29 = fla((cx.fp as u64).wrapping_add(26624), 80);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v23, 80);
			v31 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v23, v27, v20, a4);
			v32 = bsl_w(v23, v31, splat64((0i64 as i64) as u64));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v35;
}

/// `probe_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f8a4d65a89922e9(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v160: bool;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v115: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v132: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v193: bool;
	let mut v393: R<1>;
	let mut v147: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v223: R<1>;
	let mut v225: R<2>;
	let mut v227: R<1>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v204: R<1>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v236: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v278: R<1>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v253: R<2>;
	let mut v255: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v247: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<2>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v328: R<1>;
	let mut v334: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v350: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v364: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v371: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v379: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v30 = (l64(a0)[first(&v2) & 7] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			(v41, v42, v43) = (v2, v4, splat(v20 as u32));
			'l3: loop {
				(v45, v46, v47) = (v41, v42, v43);
				'l5: loop {
					'b10: {
						v48 = any(&v45);
						if v48 {
							v54 = lda_u32(add64(a0, splat64(320u64 as u64)), v45);
							v55 = ceq_r(v54, splat(3u32 as u32));
							v56 = v55;
							v57 = and_r(v45, v56);
							v58 = add64(a0, splat64(328u64 as u64));
							v59 = lda_u32(v58, v57);
							v62 = and_r(v55, cne_r(v59, splat(0u32 as u32)));
							v63 = and_r(v45, v62);
							v64 = any(&v63);
							if v64 {
								'b15: {
									v67 = lda_u32(v58, v63);
									v68 = sub_r(v67, splat(1u32 as u32));
									v69 = add64(a0, splat64(184u64 as u64));
									v71 = lda_u32(add64(v69, splat64(44u64 as u64)), v63);
									v72 = add_r(v71, v68);
									v73 = lda_u64(v69, v63);
									v75 = lda_u64(add64(a0, splat64(344u64 as u64)), v63);
									v81 = lda_u32(add64(v73, add64(v75, cat_w(mul_r(splat(4u32 as u32), v68), R([vdupq_n_u32(0); 1])))), v63);
									sta_u32(v58, v63, v81);
									v84 = lda_u32(add64(a0, splat64(304u64 as u64)), v63);
									v85 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v63, a0, v69, v72, v84);
									v86 = cne_r(v85, splat((0i64 as i32) as u32));
									v87 = v86;
									v88 = bic_r(v63, v87);
									v89 = any(&v88);
									if v89 {
										v92 = i0246c7d0b814d9a0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v88, a0, v69, v72);
										v93 = bsl_r(v88, v92, v86);
										v96 = v93;
										break 'b15;
									} else {
										v96 = v86;
										break 'b15;
									}
								}
								'b26: {
									v97 = v96;
									v98 = and_r(v63, v97);
									v99 = bic_r(v63, v98);
									v100 = bic_r(v99, v46);
									v101 = any(&v100);
									if v101 {
										'b32: {
											v104 = lda_u32(add64(a0, splat64(308u64 as u64)), v100);
											v106 = lda_u32(add64(a0, splat64(312u64 as u64)), v100);
											v107 = ic60de60df8b1d3ea(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v100, a0, v104, v106, v69, v72);
											v108 = v107;
											v109 = and_r(v100, v108);
											v110 = any(&v109);
											if v110 {
												'b37: {
													v118 = lda_u64(add64(v69, splat64(72u64 as u64)), v109);
													v120 = ne64(v118, splat64(0u64 as u64));
													v121 = and_r(v109, v120);
													v122 = any(&v121);
													if v122 {
														{ let a = l64(add64(v118, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v121); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b37;
													} else {
														break 'b37;
													}
												}
												v135 = bsl_r(v109, v72, v47);
												v136 = orr_r(v46, v109);
												(v125, v126) = (v136, v135);
												break 'b32;
											} else {
												(v125, v126) = (v46, v47);
												break 'b32;
											}
										}
										v127 = bic_r(v100, v98);
										v128 = bic_r(v127, v125);
										v129 = any(&v128);
										if v129 {
											v139 = lda_u64(add64(v69, splat64(72u64 as u64)), v128);
											v141 = ne64(v139, splat64(0u64 as u64));
											v142 = and_r(v128, v141);
											v143 = any(&v142);
											if v143 {
												{ let a = l64(add64(v139, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v142); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
												(v113, v114) = (v125, v126);
												break 'b26;
											} else {
												(v113, v114) = (v125, v126);
												break 'b26;
											}
										} else {
											(v113, v114) = (v125, v126);
											break 'b26;
										}
									} else {
										(v113, v114) = (v46, v47);
										break 'b26;
									}
								}
								v115 = bic_r(v63, v113);
								(v45, v46, v47) = (v115, v113, v114);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b17: {
						v50 = bic_r(v41, v46);
						v51 = any(&v50);
						if v51 {
							(v157, v158, v159) = (v50, v46, v47);
							'l16: loop {
								'b29: {
									v160 = any(&v157);
									if v160 {
										v165 = add64(a0, splat64(328u64 as u64));
										v166 = lda_u32(v165, v157);
										v167 = add64(a0, splat64(332u64 as u64));
										v168 = lda_u32(v167, v157);
										v170 = clt_r(v166, v168);
										v171 = and_r(v157, v170);
										v172 = any(&v171);
										if v172 {
											'b40: {
												v175 = add64(a0, splat64(320u64 as u64));
												v176 = lda_u32(v175, v171);
												v178 = ceq_r(v176, splat(1u32 as u32));
												v179 = and_r(v171, v178);
												v180 = bic_r(v171, v178);
												v181 = any(&v179);
												if v181 {
													v185 = lda_u64(add64(a0, splat64(184u64 as u64)), v179);
													v187 = lda_u32(add64(a0, splat64(324u64 as u64)), v179);
													v188 = lda_u32(v165, v179);
													v189 = i2389bf7867e80448(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v179, v185, 0u32, v187, v188);
													v192 = v189;
													break 'b40;
												} else {
													v192 = splat(v20 as u32);
													break 'b40;
												}
											}
											'b49: {
												v193 = any(&v180);
												if v193 {
													'b50: {
														v195 = lda_u32(v175, v180);
														v197 = ceq_r(v195, splat(4u32 as u32));
														v198 = and_r(v180, v197);
														v199 = bic_r(v180, v197);
														v200 = any(&v198);
														if v200 {
															v223 = lda_u32(v165, v198);
															v225 = lda_u64(add64(a0, splat64(184u64 as u64)), v198);
															v227 = lda_u32(add64(a0, splat64(340u64 as u64)), v198);
															v232 = lda_u32(add64(v225, cat_w(add_r(v227, mul_r(splat(4u32 as u32), v223)), R([vdupq_n_u32(0); 1]))), v198);
															v235 = v232;
															break 'b50;
														} else {
															v235 = splat(v20 as u32);
															break 'b50;
														}
													}
													'b60: {
														v236 = any(&v199);
														if v236 {
															'b62: {
																v238 = lda_u32(v175, v199);
																v240 = ceq_r(v238, splat(5u32 as u32));
																v241 = and_r(v199, v240);
																v242 = bic_r(v199, v240);
																v243 = any(&v241);
																if v243 {
																	v249 = add64(a0, splat64(184u64 as u64));
																	v251 = lda_u32(add64(v249, splat64(44u64 as u64)), v241);
																	v253 = lda_u64(add64(v249, splat64(32u64 as u64)), v241);
																	v255 = lda_u32(add64(a0, splat64(340u64 as u64)), v241);
																	v257 = add64(v253, cat_w(v255, R([vdupq_n_u32(0); 1])));
																	v258 = lda_u32(v165, v241);
																	v259 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v241, v257, v258);
																	v261 = add_r(v251, (lo::<1, 2>(v259)));
																	v264 = v261;
																	break 'b62;
																} else {
																	v264 = splat(v20 as u32);
																	break 'b62;
																}
															}
															v265 = lda_u32(v165, v242);
															v267 = bsl_r(v199, bsl_r(v242, v265, v264), v235);
															v246 = v267;
															break 'b60;
														} else {
															v246 = v235;
															break 'b60;
														}
													}
													v247 = bsl_r(v180, v246, v192);
													v203 = v247;
													break 'b49;
												} else {
													v203 = v192;
													break 'b49;
												}
											}
											'b57: {
												v204 = lda_u32(v165, v171);
												sta_u32(v165, v171, add_r(v204, splat(1u32 as u32)));
												v207 = add64(a0, splat64(184u64 as u64));
												v209 = lda_u32(add64(v207, splat64(44u64 as u64)), v171);
												v210 = clt_r(v203, v209);
												v211 = v210;
												v212 = bic_r(v171, v211);
												v214 = lda_u32(add64(v207, splat64(48u64 as u64)), v212);
												v217 = orr_r(v210, cge_r(v203, v214));
												v218 = and_r(v171, v217);
												v219 = bic_r(v171, v218);
												v220 = bic_r(v219, v158);
												v221 = any(&v220);
												if v221 {
													'b61: {
														v269 = lda_u32(v175, v220);
														v270 = ceq_r(v269, splat(0u32 as u32));
														v271 = v270;
														v272 = and_r(v220, v271);
														v273 = any(&v272);
														if v273 {
															v281 = lda_u32(add64(a0, splat64(336u64 as u64)), v272);
															v282 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v272, a0, v207, v203, v281);
															v284 = bsl_r(v272, cne_r(v282, splat((0i64 as i32) as u32)), v270);
															v287 = v284;
															break 'b61;
														} else {
															v287 = v270;
															break 'b61;
														}
													}
													'b65: {
														v288 = v287;
														v289 = and_r(v220, v288);
														v290 = any(&v289);
														if v290 {
															v292 = lda_u32(v167, v289);
															sta_u32(v165, v289, v292);
															v294 = orr_r(v218, v289);
															v297 = v294;
															break 'b65;
														} else {
															v297 = v218;
															break 'b65;
														}
													}
													v298 = bic_r(v220, v297);
													v299 = bic_r(v298, v158);
													v300 = any(&v299);
													if v300 {
														'b70: {
															v303 = lda_u32(add64(a0, splat64(304u64 as u64)), v299);
															v304 = ib85283e9eebecd21(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v299, a0, v207, v203, v303);
															v305 = cne_r(v304, splat((0i64 as i32) as u32));
															v306 = v305;
															v307 = bic_r(v299, v306);
															v308 = any(&v307);
															if v308 {
																v311 = i0246c7d0b814d9a0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v307, a0, v207, v203);
																v312 = bsl_r(v307, v311, v305);
																v315 = v312;
																break 'b70;
															} else {
																v315 = v305;
																break 'b70;
															}
														}
														'b75: {
															v316 = v315;
															v317 = and_r(v299, v316);
															v318 = any(&v317);
															if v318 {
																'b76: {
																	v321 = lda_u64(add64(v207, splat64(72u64 as u64)), v317);
																	v323 = ne64(v321, splat64(0u64 as u64));
																	v324 = and_r(v317, v323);
																	v325 = any(&v324);
																	if v325 {
																		{ let a = l64(add64(v321, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v324); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																		break 'b76;
																	} else {
																		break 'b76;
																	}
																}
																v337 = orr_r(v297, v317);
																v328 = v337;
																break 'b75;
															} else {
																v328 = v297;
																break 'b75;
															}
														}
														v329 = bic_r(v299, v328);
														v330 = bic_r(v329, v158);
														v331 = any(&v330);
														if v331 {
															'b83: {
																v340 = lda_u32(add64(a0, splat64(308u64 as u64)), v330);
																v342 = lda_u32(add64(a0, splat64(312u64 as u64)), v330);
																v343 = ic60de60df8b1d3ea(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v330, a0, v340, v342, v207, v203);
																v344 = v343;
																v345 = and_r(v330, v344);
																v346 = any(&v345);
																if v346 {
																	'b84: {
																		v350 = lda_u64(add64(v207, splat64(72u64 as u64)), v345);
																		v352 = ne64(v350, splat64(0u64 as u64));
																		v353 = and_r(v345, v352);
																		v354 = any(&v353);
																		if v354 {
																			{ let a = l64(add64(v350, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v353); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																			break 'b84;
																		} else {
																			break 'b84;
																		}
																	}
																	v367 = bsl_r(v345, v203, v159);
																	v368 = orr_r(v158, v345);
																	(v357, v358) = (v368, v367);
																	break 'b83;
																} else {
																	(v357, v358) = (v158, v159);
																	break 'b83;
																}
															}
															v359 = bic_r(v330, v328);
															v360 = bic_r(v359, v357);
															v361 = any(&v360);
															if v361 {
																v371 = lda_u64(add64(v207, splat64(72u64 as u64)), v360);
																v373 = ne64(v371, splat64(0u64 as u64));
																v374 = and_r(v360, v373);
																v375 = any(&v374);
																if v375 {
																	{ let a = l64(add64(v371, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v374); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																	(v276, v277) = (v357, v358);
																	break 'b57;
																} else {
																	(v276, v277) = (v357, v358);
																	break 'b57;
																}
															} else {
																(v276, v277) = (v357, v358);
																break 'b57;
															}
														} else {
															(v276, v277) = (v158, v159);
															break 'b57;
														}
													} else {
														(v276, v277) = (v158, v159);
														break 'b57;
													}
												} else {
													(v276, v277) = (v158, v159);
													break 'b57;
												}
											}
											v278 = bic_r(v171, v276);
											(v157, v158, v159) = (v278, v276, v277);
											continue 'l16;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v162 = bic_r(v50, v158);
								v163 = any(&v162);
								if v163 {
									v382 = add64(a0, splat64(316u64 as u64));
									v383 = lda_u32(v382, v162);
									v385 = ceq_r(v383, splat(4294967295u32 as u32));
									v386 = and_r(v162, v385);
									v387 = bsl_r(v386, splat(4294967295u32 as u32), v159);
									v388 = orr_r(v158, v386);
									v389 = bic_r(v162, v388);
									v390 = any(&v389);
									if v390 {
										v393 = lda_u32(v382, v389);
										ibc5f519fc5b35faa(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v389, a0, v393);
										(v152, v153) = (v388, v387);
										break 'b17;
									} else {
										(v152, v153) = (v388, v387);
										break 'b17;
									}
								} else {
									(v152, v153) = (v158, v159);
									break 'b17;
								}
							}
						} else {
							(v152, v153) = (v46, v47);
							break 'b17;
						}
					}
					v154 = bic_r(v41, v152);
					v155 = any(&v154);
					if v155 {
						(v41, v42, v43) = (v154, v152, v153);
						continue 'l3;
					} else {
						v39 = v153;
						break 'b4;
					}
				}
			}
		} else {
			v37 = i0433e5e7b29c5f04(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v30);
			v39 = v37;
			break 'b4;
		}
	}
	return v39;
}

/// `semi_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f9bb4ad6deb2116(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v19: u32;
	let mut v28: i32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: bool;
	let mut v68: bool;
	let mut v71: bool;
	let mut v75: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v72: bool;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v84: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v128: i32;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v170: bool;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v174: u32;
	let mut v175: u32;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v163: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v227: u64;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v214: u32;
	let mut v216: u32;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v235: u32;
	let mut v236: R<2>;
	let mut v238: u32;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v224: R<1>;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v264: bool;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v408: bool;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v410: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v425: u32;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: u32;
	let mut v433: bool;
	let mut v434: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v412: u32;
	let mut v413: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v453: u32;
	let mut v455: u32;
	let mut v456: R<2>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v478: R<2>;
	let mut v479: R<1>;
	let mut v480: R<2>;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<2>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v519: u64;
	let mut v520: R<1>;
	let mut v356: u64;
	let mut v357: u32;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v330: u32;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v347: u64;
	let mut v348: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: u32;
	let mut v377: R<1>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<1>;
	let mut v535: u32;
	let mut v537: u32;
	let mut v538: R<2>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v557: u64;
	let mut v542: R<2>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v546: R<2>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v550: R<2>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v363: u32;
	let mut v400: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v566: R<1>;
	let mut v366: u32;
	'b5: {
		v3 = k;
		v19 = 0u32;
		v28 = 0i32;
		v34 = (cx.fp as u64).wrapping_add(7936);
		v35 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v37 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v40 = (cx.fp as u64).wrapping_add(19204);
		v42 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		v45 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v35 as u64) as *const u8, (v45 as u64) as *mut u8, 8);
		v47 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v45 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		core::ptr::copy((v47 as u64) as *const u8, (v34 as u64) as *mut u8, 8);
		v50 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v53 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v53 as u32)));
		v57 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v57 as u32)));
		core::ptr::copy((v35 as u64) as *const u8, (v45 as u64) as *mut u8, 8);
		v61 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v45 as u64) as *const u8, (v61 as u64) as *mut u8, 8);
		core::ptr::copy((v61 as u64) as *const u8, (v50 as u64) as *mut u8, 8);
		v64 = (cx.fp as u64).wrapping_add(7940);
		v65 = (((v64 as u64)) as *const u32).read_unaligned();
		v66 = (v65 != 4294967295u32);
		if v66 {
			v68 = (!a2);
			if v68 {
				v71 = v68;
				break 'b5;
			} else {
				v75 = (cx.fp as u64).wrapping_add(8452);
				v76 = (((v75 as u64)) as *const u32).read_unaligned();
				v77 = (v76 != 4294967295u32);
				v71 = v77;
				break 'b5;
			}
		} else {
			v71 = v66;
			break 'b5;
		}
	}
	'b8: {
		v72 = (a5 != 0u64);
		if v72 {
			v79 = (cx.fp as u64).wrapping_add(8452);
			v80 = (((v79 as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 4294967295u32);
			v84 = v81;
			break 'b8;
		} else {
			v84 = v72;
			break 'b8;
		}
	}
	'b11: {
		v85 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v86 = fla((cx.fp as u64).wrapping_add(10240), 24);
		i2922a5638913e37c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v34);
		v88 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v91 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v92 = fla((cx.fp as u64).wrapping_add(11776), 24);
		i2922a5638913e37c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v50);
		cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(11776), &v3, 24);
		v96 = splat(if v71 { u32::MAX } else { 0 });
		v97 = and_r(v3, v96);
		v98 = bic_r(v3, v96);
		v99 = fla((cx.fp as u64).wrapping_add(9488), 24);
		v100 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
		v101 = bsl_r(v98, splat(0u32 as u32), v100);
		if a2 {
			v103 = splat(if v84 { u32::MAX } else { 0 });
			v104 = bic_r(v3, v103);
			v105 = and_r(v104, v96);
			v106 = fla((cx.fp as u64).wrapping_add(9492), 24);
			v107 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v110 = orr_r(splat(if v84 { u32::MAX } else { 0 }), and_r(splat(if v71 { u32::MAX } else { 0 }), ceq_r(v107, R([vdupq_n_u32(0); 1]))));
			v113 = v110;
			break 'b11;
		} else {
			v113 = splat(if a2 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	v114 = v113;
	v115 = and_r(v3, v114);
	v116 = bic_r(v3, v114);
	v117 = fla((cx.fp as u64).wrapping_add(11024), 24);
	v118 = ld_u32(((cx.fp as u64).wrapping_add(11024)) as *const u8, iota(0), 24);
	v119 = bsl_r(v116, splat(0u32 as u32), v118);
	v120 = (v71 & a2);
	v121 = splat(if v120 { u32::MAX } else { 0 });
	v122 = and_r(v3, v121);
	v123 = fla((cx.fp as u64).wrapping_add(9492), 24);
	v124 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
	v126 = and_r(splat(if v120 { u32::MAX } else { 0 }), ceq_r(v124, R([vdupq_n_u32(0); 1])));
	v128 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v129 = (v128 as u32);
	(v131, v132, v133) = (v3, a6, splat(0u32 as u32));
	'l12: loop {
		'b17: {
			v134 = any(&v131);
			if v134 {
				v137 = clt_r(v132, v101);
				v138 = and_r(v131, v137);
				v139 = any(&v138);
				if v139 {
					'b22: {
						v142 = if6b67323e178f265(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v138, splat64(a0 as u64), v85, v132);
						v143 = cne_r(v142, splat(4294967295u32 as u32));
						v144 = v143;
						v145 = and_r(v138, v144);
						v146 = any(&v145);
						if v146 {
							v149 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v150 = i85997205babde42e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v145, splat64(a0 as u64), a1, a2, v142, v149);
							v152 = bsl_r(v145, cne_r(v150, splat((0i64 as i32) as u32)), v143);
							v155 = v152;
							break 'b22;
						} else {
							v155 = v143;
							break 'b22;
						}
					}
					v156 = v155;
					v157 = bic_r(v138, v156);
					v160 = bsl_r(v138, add_r(v133, bsl_r(v157, splat(0u32 as u32), splat(1u32 as u32))), v133);
					if v139 {
						v163 = bsl_r(v138, add_r(v132, splat(a7 as u32)), v132);
						(v131, v132, v133) = (v138, v163, v160);
						continue 'l12;
					} else {
						(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v160);
						break 'b17;
					}
				} else {
					(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v133);
					break 'b17;
				}
			} else {
				(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v133);
				break 'b17;
			}
		}
		'l17: loop {
			'b25: {
				v170 = any(&v166);
				if v170 {
					v182 = clt_r(v167, v119);
					v183 = and_r(v166, v182);
					v184 = any(&v183);
					if v184 {
						'b34: {
							v188 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v189 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v190 = id97d2365f3e28394(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v183, splat64(a0 as u64), v91, splat64(v50 as u64), v188, v167, v189);
							v194 = ceq_r(v190, splat((0i64 as i32) as u32));
							v195 = and_r(v183, v194);
							v196 = bic_r(v183, v195);
							v197 = any(&v196);
							if v197 {
								v200 = splat(if v84 { u32::MAX } else { 0 });
								v201 = bic_r(v196, v200);
								v204 = bsl_r(v196, add_r(v168, bsl_r(v201, splat(0u32 as u32), splat(1u32 as u32))), v168);
								v205 = v126;
								v206 = and_r(v196, v205);
								v207 = any(&v206);
								if v207 {
									v214 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v216 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v217 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v218 = i2717a7af521ca186(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v206, a0, v34, v214, v216, v217, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v129);
									v220 = bsl_r(v206, add_r(v169, v218), v169);
									(v210, v211) = (v204, v220);
									break 'b34;
								} else {
									(v210, v211) = (v204, v169);
									break 'b34;
								}
							} else {
								(v210, v211) = (v168, v169);
								break 'b34;
							}
						}
						if v184 {
							v224 = bsl_r(v183, add_r(v167, splat(a7 as u32)), v167);
							(v166, v167, v168, v169) = (v183, v224, v210, v211);
							continue 'l17;
						} else {
							(v172, v173) = (v211, v210);
							break 'b25;
						}
					} else {
						(v172, v173) = (v169, v168);
						break 'b25;
					}
				} else {
					(v172, v173) = (v169, v168);
					break 'b25;
				}
			}
			'b37: {
				v174 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v172, a6, a7, a8);
				v175 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v173, a6, a7, a8);
				v177 = ceq_r(a6, splat(0u32 as u32));
				v178 = and_r(v3, v177);
				v179 = any(&v178);
				if v179 {
					'b40: {
						v227 = a9.wrapping_add(0u64);
						v228 = and_r(v178, v96);
						v229 = bic_r(v178, v96);
						v230 = any(&v228);
						if v230 {
							v241 = ie3bb0a52dd84dcdd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v228, a3, v174);
							v244 = v241;
							break 'b40;
						} else {
							v244 = splat(v19 as u32);
							break 'b40;
						}
					}
					'b46: {
						(((v227 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v229, splat(4294967295u32 as u32), v244))[last(&v178)] as u32));
						v247 = a9.wrapping_add(4u64);
						v248 = splat(if v84 { u32::MAX } else { 0 });
						v249 = and_r(v178, v248);
						v250 = bic_r(v178, v248);
						v251 = any(&v249);
						if v251 {
							v253 = ie3bb0a52dd84dcdd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v249, a5, v175);
							v256 = v253;
							break 'b46;
						} else {
							v256 = splat(v19 as u32);
							break 'b46;
						}
					}
					(((v247 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v250, splat(4294967295u32 as u32), v256))[last(&v178)] as u32));
					break 'b37;
				} else {
					break 'b37;
				}
			}
			v235 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v236 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v238 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v3, splat(v238 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v260, v261, v262, v263) = (v3, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l41: loop {
				'b49: {
					v264 = any(&v260);
					if v264 {
						v267 = clt_r(v261, v101);
						v268 = and_r(v260, v267);
						v269 = any(&v268);
						if v269 {
							'b54: {
								v272 = add_r(v261, a6);
								v273 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let i = words1(iota(0)); stj_u32(v268, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v276 = clt_r(v272, v101);
								v277 = and_r(v268, v276);
								v278 = bic_r(v268, v276);
								v279 = any(&v277);
								if v279 {
									v282 = if6b67323e178f265(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v277, splat64(a0 as u64), v85, v272);
									v285 = v282;
									break 'b54;
								} else {
									v285 = splat(v19 as u32);
									break 'b54;
								}
							}
							'b62: {
								v286 = bsl_r(v278, splat(4294967295u32 as u32), v285);
								v288 = cne_r(v286, splat(4294967295u32 as u32));
								v289 = and_r(v268, v288);
								v290 = bic_r(v268, v288);
								v291 = any(&v289);
								if v291 {
									v293 = i85997205babde42e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v289, splat64(a0 as u64), a1, a2, v286, v273);
									v296 = v293;
									break 'b62;
								} else {
									v296 = splat(v28 as u32);
									break 'b62;
								}
							}
							'b70: {
								v297 = bsl_r(v290, splat((0i64 as i32) as u32), v296);
								v298 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v299 = cne_r(v297, splat((0i64 as i32) as u32));
								v300 = v299;
								v301 = bic_r(v268, v300);
								v302 = bsl_r(v301, splat(0u32 as u32), splat(1u32 as u32));
								v303 = fla((cx.fp as u64).wrapping_add(16896), 8);
								icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v268, v302, a6, a7, a8);
								v305 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v268, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v268, 8);
								v308 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v312 = and_r(v299, ceq_r(v297, splat(v129 as u32)));
								v313 = bic_r(v268, v312);
								v314 = bsl_r(v313, splat(0u32 as u32), splat(1u32 as u32));
								v315 = fla((cx.fp as u64).wrapping_add(17408), 8);
								icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v268, v314, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v268, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v268, 8);
								v321 = and_r(v299, splat(if ((v235 != 4294967295u32)) { u32::MAX } else { 0 }));
								v322 = and_r(v268, v321);
								v323 = any(&v322);
								if v323 {
									'b74: {
										if v323 {
											v356 = a1.wrapping_add(32u64);
											v357 = (((v356 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v357)) {
												v330 = 0u32;
												'l79: loop {
													v331 = add_r(splat(v235 as u32), v262);
													v332 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v333 = add_r(v331, v332);
													v334 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
													v335 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v322, a0, v334, v286);
													v336 = fla((cx.fp as u64).wrapping_add(25344), 80);
													ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v322, a0, v335);
													v338 = fla((cx.fp as u64).wrapping_add(37376), 80);
													cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v322, 80);
													v340 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v322, v336, v286, splat(v330 as u32));
													i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v322, a3, v333, v330, v340);
													if v323 {
														v363 = v330.wrapping_add(1u32);
														if v323 {
															v366 = (((v356 as u64)) as *const u32).read_unaligned();
															if ((v363 < v366)) {
																v330 = v363;
																continue 'l79;
															} else {
																break 'b74;
															}
														} else {
															break 'b74;
														}
													} else {
														break 'b74;
													}
												}
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									}
									v343 = add_r(splat(v235 as u32), v262);
									v344 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v345 = add_r(v343, v344);
									v347 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v348 = mul_r(splat(4u32 as u32), v345);
									{ let i = words1(v348); stj_u32(v322, v297, |j| ((0u64.wrapping_add((v347 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i8aa46838fdf58a4f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v322, a3, v345, v297);
									break 'b70;
								} else {
									break 'b70;
								}
							}
							'b80: {
								v327 = and_r(v268, v312);
								v328 = any(&v327);
								if v328 {
									v372 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v373 = add_r(v263, v372);
									v374 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v376 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v377 = i1875e4bf43c75ef1(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v327, a0, v374, v286);
									v378 = fla((cx.fp as u64).wrapping_add(25344), 80);
									ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v327, a0, v377);
									v380 = fla((cx.fp as u64).wrapping_add(37376), 80);
									cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v327, 80);
									v382 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v327, v378, v286, splat(v376 as u32));
									v384 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v373));
									{ let i = words1(v384); stj_u64(v327, v382, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							v390 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v391 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v393 = bsl_r(v268, add_r(v262, v391), v262);
							v394 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v395 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v397 = bsl_r(v268, add_r(v263, v395), v263);
							if v269 {
								v400 = bsl_r(v268, add_r(v261, splat(a7 as u32)), v261);
								(v260, v261, v262, v263) = (v268, v400, v393, v397);
								continue 'l41;
							} else {
								(v403, v404, v405, v406, v407) = (v3, splat(0u32 as u32), splat(0u32 as u32), v393, v397);
								break 'b49;
							}
						} else {
							(v403, v404, v405, v406, v407) = (v3, splat(0u32 as u32), splat(0u32 as u32), v262, v263);
							break 'b49;
						}
					} else {
						(v403, v404, v405, v406, v407) = (v3, splat(0u32 as u32), splat(0u32 as u32), v262, v263);
						break 'b49;
					}
				}
				'l49: loop {
					'b57: {
						v408 = any(&v403);
						if v408 {
							v416 = clt_r(v404, v119);
							v417 = and_r(v403, v416);
							v418 = any(&v417);
							if v418 {
								'b63: {
									v421 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words1(iota(0)); stj_u64(v417, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v423 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v425 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v427 = id97d2365f3e28394(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, splat64(a0 as u64), v91, splat64(v50 as u64), v425, add_r(v404, a6), v421);
									{ let i = words1(iota(0)); stj_u32(v417, v427, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v429 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v430 = ceq_r(v429, splat((1i64 as i32) as u32));
									v432 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v433 = (v432 != 0u32);
									v434 = and_r(v430, splat(1));
									v437 = cne_r(v434, splat(((v433 as i32)) as u32));
									v438 = bic_r(v417, v437);
									v440 = bsl_r(v438, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v441 = v126;
									v442 = and_r(v417, v441);
									v443 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v446 = and_r(v126, cne_r(v443, splat((0i64 as i32) as u32)));
									v447 = and_r(v417, v446);
									v448 = bic_r(v417, v446);
									v449 = any(&v447);
									if v449 {
										v453 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v455 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v456 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v458 = if5850d7bbf6e184d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v447, a0, v34, v453, v455, v456, v440, 0u64, 0u32, 0u64, 0u32, v129);
										v461 = v458;
										break 'b63;
									} else {
										v461 = splat(v19 as u32);
										break 'b63;
									}
								}
								'b71: {
									v463 = bsl_r(v448, splat(0u32 as u32), v461);
									v464 = fla((cx.fp as u64).wrapping_add(16640), 8);
									v465 = splat(if v84 { u32::MAX } else { 0 });
									v466 = and_r(v417, v465);
									v467 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v470 = and_r(splat(if v84 { u32::MAX } else { 0 }), cne_r(v467, splat((0i64 as i32) as u32)));
									v471 = bic_r(v417, v470);
									v472 = bsl_r(v471, splat(0u32 as u32), splat(1u32 as u32));
									v473 = fla((cx.fp as u64).wrapping_add(16896), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, v472, a6, a7, a8);
									v475 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v417, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v417, 8);
									v478 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v479 = v463;
									v480 = fla((cx.fp as u64).wrapping_add(17408), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, v479, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v417, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v417, 8);
									v484 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v485 = v440;
									v488 = ceq_r(v485, splat(v129 as u32));
									v489 = bic_r(v417, v488);
									v490 = bsl_r(v489, splat(0u32 as u32), v479);
									v491 = fla((cx.fp as u64).wrapping_add(17920), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, v490, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v417, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v417, 8);
									v495 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v497 = and_r(splat(if v84 { u32::MAX } else { 0 }), cne_r(v495, splat((0i64 as i32) as u32)));
									v498 = v497;
									v499 = and_r(v417, v498);
									v500 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
									v503 = and_r(v497, cne_r(v500, splat(4294967295u32 as u32)));
									v504 = and_r(v417, v503);
									v505 = any(&v504);
									if v505 {
										v507 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
										v508 = add_r(v507, v405);
										v509 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v510 = add_r(v508, v509);
										v511 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v504, a5, v510, 0u32, v511);
										v513 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
										v514 = add_r(v513, v405);
										v515 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v516 = add_r(v514, v515);
										v517 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v519 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v520 = mul_r(splat(4u32 as u32), v516);
										{ let i = words1(v520); stj_u32(v504, v517, |j| ((0u64.wrapping_add((v519 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i8aa46838fdf58a4f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v504, a5, v516, v517);
										break 'b71;
									} else {
										break 'b71;
									}
								}
								'b83: {
									v530 = cne_r(v479, splat(0u32 as u32));
									v531 = and_r(v417, v530);
									v532 = any(&v531);
									if v532 {
										'b88: {
											v535 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v537 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v538 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v235 != 4294967295u32)) {
												v557 = a3;
												break 'b88;
											} else {
												v557 = 0u64;
												break 'b88;
											}
										}
										v558 = add_r(splat(v235 as u32), v406);
										v559 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v560 = add_r(v558, v559);
										v561 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v563 = i924876af4d26b74a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v531, a0, v34, v535, v537, v538, v485, v557, v560, a4, add_r(v407, v561), v129);
										break 'b83;
									} else {
										break 'b83;
									}
								}
								v542 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v543 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v545 = bsl_r(v417, add_r(v405, v543), v405);
								v546 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v547 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v549 = bsl_r(v417, add_r(v406, v547), v406);
								v550 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v551 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v553 = bsl_r(v417, add_r(v407, v551), v407);
								if v418 {
									v566 = bsl_r(v417, add_r(v404, splat(a7 as u32)), v404);
									(v403, v404, v405, v406, v407) = (v417, v566, v545, v549, v553);
									continue 'l49;
								} else {
									v410 = v553;
									break 'b57;
								}
							} else {
								v410 = v407;
								break 'b57;
							}
						} else {
							v410 = v407;
							break 'b57;
						}
					}
					v412 = (words1(v410)[first(&v3) & 7] as u32);
					v413 = i3656129e937f5053(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v412, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `wave_join_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fc309037c34a9ca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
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
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia00aee8a8156deae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v17: R<1>;
	let mut v48: R<1>;
	let mut v60: bool;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v131: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v132: R<1>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v201: u32;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v233: u64;
	let mut v234: R<1>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v332: u64;
	let mut v335: R<1>;
	let mut v337: R<2>;
	let mut v339: R<1>;
	let mut v342: R<1>;
	let mut v255: R<1>;
	let mut v256: u32;
	let mut v258: u32;
	let mut v260: u32;
	let mut v261: u32;
	let mut v263: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v343: bool;
	let mut v274: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v349: u32;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v362: R<1>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v368: u64;
	let mut v371: R<1>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v377: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v293: u32;
	let mut v294: R<2>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v513: u32;
	let mut v517: R<1>;
	let mut v301: R<1>;
	let mut v323: R<1>;
	let mut v387: R<1>;
	let mut v388: u64;
	let mut v389: u32;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v398: R<2>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v411: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v425: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v428: R<2>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v426: bool;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<2>;
	let mut v497: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v511: R<1>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v466: R<1>;
	let mut v468: R<2>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v60 = false;
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64).wrapping_add(7936);
	v76 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64).wrapping_add(50688);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a5, a3, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v103 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v108 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v103, splat(v108 as u32));
			v110 = v109;
			v111 = bic_r(v17, v110);
			v112 = any(&v111);
			if v112 {
				'b8: {
					v115 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v116 = (v115 != 0u32);
					if v116 {
						v131 = splat(if v116 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v127 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v129 = bsl_r(v111, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
						v131 = v129;
						break 'b8;
					}
				}
				v132 = bsl_r(v111, v131, v109);
				v119 = v132;
				break 'b7;
			} else {
				v119 = v109;
				break 'b7;
			}
		}
		v120 = v119;
		v121 = and_r(v17, v120);
		v122 = bic_r(v17, v121);
		v123 = any(&v122);
		if v123 {
			v135 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v122, v75, v135);
			v138 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v122, v75, v138);
			v141 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v122, v75, v141);
			v144 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v122, v75, v144);
			v147 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v122, v75, v147);
			v150 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v122, v75, v150);
			v152 = v148.wrapping_add(324u64);
			v153 = (((v152 as u64)) as *const u32).read_unaligned();
			v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), v103), splat(3u32 as u32))));
			v160 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v122, v157), 1);
			v163 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v164 = and_r(v122, v163);
			v165 = orr_r(v121, v164);
			v166 = bic_r(v122, v165);
			v167 = any(&v166);
			if v167 {
				v170 = (((v92 as u64)) as *const u32).read_unaligned();
				v172 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v173 = i4b73c8475ffcb7fc(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v136, v145, v148, v103, v170);
				v174 = (((v152 as u64)) as *const u32).read_unaligned();
				v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v174 as u32), v103), splat(0u32 as u32))));
				v181 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v178), 1);
				v182 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v136, v181, v170);
				v183 = v151.wrapping_add(320u64);
				v184 = (((v183 as u64)) as *const u32).read_unaligned();
				v185 = v184.wrapping_sub(1u32);
				v186 = (cx.fp as u64).wrapping_add(22784);
				v188 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v75, v188);
				v191 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				v192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v75, v191);
				v194 = (((v89.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v195 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v75, v194);
				v196 = (cx.fp as u64).wrapping_add(24576);
				iadbe811e8bd759e5(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v89, v189, v192, 5u32, v172, 2u32, v195);
				v198 = (cx.fp as u64).wrapping_add(37376);
				core::ptr::copy((v198 as u64) as *const u8, (v196 as u64) as *mut u8, 56);
				core::ptr::copy((v196 as u64) as *const u8, (v186 as u64) as *mut u8, 56);
				v201 = (((v152 as u64)) as *const u32).read_unaligned();
				v205 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v201 as u32), v103), splat(2u32 as u32))));
				v208 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v205), 1);
				v209 = v208;
				v210 = iedf780082279d425(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v136, v145, v148, v103, v170);
				v211 = cne_r(v210, splat(4294967295u32 as u32));
				v212 = idf69d48dfc05bccb(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v136, v145, v148, v103, v170, v172);
				v213 = iddd6c00586096581(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v166, v75, v136, v139, v142, v145, v186, v148, v103, v182, v212);
				v214 = and_r(v213, splat(v185 as u32));
				(v217, v218, v219, v220, v221) = (v166, splat(0u32 as u32), v214, splat(if false { u32::MAX } else { 0 }), v48);
				'l13: loop {
					'b18: {
						v222 = any(&v217);
						if v222 {
							v228 = cle_r(v218, splat(v185 as u32));
							v229 = and_r(v217, v228);
							v230 = any(&v229);
							if v230 {
								'b23: {
									v233 = v151.wrapping_add(384u64);
									v234 = mul_r(splat(16u32 as u32), v219);
									v236 = add64(splat64(v233 as u64), cat_w(v234, R([vdupq_n_u32(0); 1])));
									v237 = { let a = at(0u64.wrapping_add((v233 as u64)), v234, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v229); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v239 = ceq_r(v237, splat(0u32 as u32));
									v240 = and_r(v229, v239);
									v241 = any(&v240);
									if v241 {
										v245 = { let a = at(0u64.wrapping_add((v233 as u64)), v234, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v103, splat(1u32 as u32))); let b = bits(&v240); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
										v246 = bsl_r(v240, v245, v237);
										v249 = v246;
										break 'b23;
									} else {
										v249 = v237;
										break 'b23;
									}
								}
								'b30: {
									v251 = ceq_r(v249, splat(0u32 as u32));
									v252 = and_r(v229, v251);
									v253 = any(&v252);
									if v253 {
										v255 = bsl_r(v252, splat(if true { u32::MAX } else { 0 }), v220);
										v256 = (((v183 as u64)) as *const u32).read_unaligned();
										v258 = 384u32.wrapping_add(16u32.wrapping_mul(v256));
										v260 = (((v151.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v261 = 8u32.wrapping_mul(v260);
										v263 = add_r(splat(v258 as u32), mul_r(splat(v261 as u32), v219));
										(v272, v273) = (v252, splat(0u32 as u32));
										'l29: loop {
											'b42: {
												v274 = any(&v272);
												if v274 {
													v279 = add_r(v182, splat(8u32 as u32));
													v282 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v272, v279), 1);
													v284 = clt_r(v273, v282);
													v285 = and_r(v272, v284);
													v286 = any(&v285);
													if v286 {
														v290 = add_r(v263, mul_r(splat(8u32 as u32), v273));
														v292 = add64(splat64(v151 as u64), cat_w(v290, R([vdupq_n_u32(0); 1])));
														v293 = (words1(v273)[first(&v285) & 7] as u32);
														v294 = i60fab9acfd7a0e09(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v285, v75, v136, v139, v142, v145, v186, v148, v103, v182, v293);
														{ let i = words1(v290); stj_u64(v285, v294, |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v296 = bic_r(v285, v165);
														v297 = any(&v296);
														if v297 {
															v301 = bsl_r(v296, add_r(v273, splat(1u32 as u32)), v273);
															(v272, v273) = (v296, v301);
															continue 'l29;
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
											v276 = bic_r(v252, v165);
											v277 = orr_r(v221, v276);
											(v266, v267) = (v277, v255);
											break 'b30;
										}
									} else {
										(v266, v267) = (v221, v220);
										break 'b30;
									}
								}
								'b43: {
									v268 = bic_r(v229, v266);
									v269 = bic_r(v268, v165);
									v270 = any(&v269);
									if v270 {
										v305 = i0cfaaf5fe077f111(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v269, v75, v136, v139, v142, v145, v186, v148, v103, v182, v212, sub_r(v249, splat(1u32 as u32)), v170, v172);
										v306 = v305;
										v307 = and_r(v269, v306);
										v308 = orr_r(v266, v307);
										v309 = bic_r(v269, v308);
										v310 = bic_r(v309, v165);
										v313 = bsl_r(v310, and_r(add_r(v219, splat(1u32 as u32)), splat(v185 as u32)), v219);
										(v316, v317) = (v308, v313);
										break 'b43;
									} else {
										(v316, v317) = (v266, v219);
										break 'b43;
									}
								}
								v318 = bic_r(v229, v316);
								v319 = bic_r(v318, v165);
								v320 = any(&v319);
								if v320 {
									v323 = bsl_r(v319, add_r(v218, splat(1u32 as u32)), v218);
									(v217, v218, v219, v220, v221) = (v319, v323, v317, v267, v316);
									continue 'l13;
								} else {
									(v224, v225) = (v317, v267);
									break 'b18;
								}
							} else {
								(v224, v225) = (v219, v220);
								break 'b18;
							}
						} else {
							(v224, v225) = (v219, v220);
							break 'b18;
						}
					}
					if v167 {
						'b28: {
							v326 = v211;
							v327 = and_r(v166, v326);
							v328 = bic_r(v166, v326);
							v329 = any(&v327);
							if v329 {
								v332 = v151.wrapping_add(384u64);
								v335 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v224), splat(1u32 as u32)));
								v337 = add64(splat64(v332 as u64), cat_w(v335, R([vdupq_n_u32(0); 1])));
								{ let a = at(0u64.wrapping_add((v332 as u64)), v335, 1); let xs = words1(v209); let ys = [0; 8]; let b = bits(&v327); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v342 = v225;
								break 'b28;
							} else {
								v342 = splat(if v60 { u32::MAX } else { 0 });
								break 'b28;
							}
						}
						'b39: {
							v343 = any(&v328);
							if v343 {
								'b44: {
									v345 = and_r(v212, splat(2147483647u32 as u32));
									v347 = add_r(splat(v172.wrapping_mul(8u32) as u32), v345);
									v349 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v352 = add_r(add_r(splat(v349 as u32), mul_r(splat(128u32 as u32), v347)), splat(8u32 as u32));
									v355 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v328, v352), 1);
									v356 = cne_r(v355, splat(0u32 as u32));
									v357 = v356;
									v358 = and_r(v328, v357);
									v359 = any(&v358);
									if v359 {
										v368 = v151.wrapping_add(384u64);
										v371 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v224), splat(2u32 as u32)));
										v373 = add64(splat64(v368 as u64), cat_w(v371, R([vdupq_n_u32(0); 1])));
										v374 = iec4606c206b55a54(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v358, v75, v136, v145, v186, v148, v103);
										{ let a = at(0u64.wrapping_add((v368 as u64)), v371, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v374)))); let ys = [0; 8]; let b = bits(&v358); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b44;
									} else {
										break 'b44;
									}
								}
								v381 = ceq_r(v225, R([vdupq_n_u32(0); 1]));
								v382 = and_r(v328, v381);
								v383 = bic_r(v328, v381);
								v384 = bsl_r(v382, splat(if false { u32::MAX } else { 0 }), v342);
								v385 = any(&v383);
								if v385 {
									'b57: {
										v387 = and_r(v383, v357);
										v388 = (cx.fp as u64).wrapping_add(22824);
										v389 = (((base_on(&v387, (v388 as u64)) as u64)) as *const u32).read_unaligned();
										v392 = and_r(v356, splat(if ((v389 != 0u32)) { u32::MAX } else { 0 }));
										v393 = and_r(v383, v392);
										v394 = bic_r(v383, v392);
										v395 = any(&v393);
										if v395 {
											v398 = fla((cx.fp as u64).wrapping_add(28416), 128);
											v399 = i26a78f58fef95fed(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v393, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v186 as u64), splat64(v148 as u64), v103, v182, v398);
											v400 = ib5c7a6c8d54a50c4(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v393, splat64(v75 as u64), splat64(v145 as u64), splat64(v186 as u64), v345, v398, v399);
											v402 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v209.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v403 = and_r(v393, v402);
											v404 = bic_r(v393, v402);
											v405 = ceq_r(v400, splat(0u32 as u32));
											v406 = bsl_r(v403, v405, v384);
											v407 = any(&v404);
											if v407 {
												'b64: {
													v413 = v405;
													v414 = and_r(v404, v413);
													v415 = bic_r(v404, v413);
													v416 = any(&v414);
													if v416 {
														'b67: {
															v419 = ceq_r(v173, splat(4294967295u32 as u32));
															v420 = v419;
															v421 = bic_r(v414, v420);
															v422 = any(&v421);
															if v422 {
																v428 = fla((cx.fp as u64).wrapping_add(33792), 176);
																cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v75 as u64); 8], &v421, 176);
																v433 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v173), splat(2u32 as u32))));
																v436 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v421, v433), 1);
																v437 = i9b0a959611412897(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v421, v428, splat64(v151 as u64), v224, v399, v436);
																v439 = bsl_r(v421, ceq_r(v437, splat(4294967295u32 as u32)), v419);
																v442 = v439;
																break 'b67;
															} else {
																v442 = v419;
																break 'b67;
															}
														}
														v443 = bsl_r(v414, v442, v406);
														v425 = v443;
														break 'b64;
													} else {
														v425 = v406;
														break 'b64;
													}
												}
												v426 = any(&v415);
												if v426 {
													'b73: {
														v446 = ceq_r(and_r(v400, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v447 = v446;
														v448 = and_r(v415, v447);
														v449 = any(&v448);
														if v449 {
															v452 = fla((cx.fp as u64).wrapping_add(33792), 176);
															cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v75 as u64); 8], &v448, 176);
															v454 = fla((cx.fp as u64).wrapping_add(39424), 56);
															cpy(at((cx.fp as u64).wrapping_add(39424), iota(0), 56), [(v186 as u64); 8], &v448, 56);
															v456 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 56);
															v457 = fla((cx.fp as u64).wrapping_add(39456), 56);
															v458 = ld_u32(((cx.fp as u64).wrapping_add(39456)) as *const u8, iota(0), 56);
															v463 = lda_u32(add64(v456, mul64(cat_w(add_r(v458, v345), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v448);
															v464 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v448, v452, v463);
															v466 = sub_r(and_r(v400, splat(268435455u32 as u32)), splat(1u32 as u32));
															v468 = lda_u64(add64(v464, splat64(600u64 as u64)), v448);
															v474 = lda_u32(add64(v464, add64(v468, cat_w(mul_r(splat(4u32 as u32), v466), R([vdupq_n_u32(0); 1])))), v448);
															v476 = bsl_r(v448, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v474.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v446);
															v479 = v476;
															break 'b73;
														} else {
															v479 = v446;
															break 'b73;
														}
													}
													v480 = bsl_r(v415, v479, v425);
													v410 = v480;
													break 'b57;
												} else {
													v410 = v425;
													break 'b57;
												}
											} else {
												v410 = v406;
												break 'b57;
											}
										} else {
											v410 = v384;
											break 'b57;
										}
									}
									v411 = any(&v394);
									if v411 {
										'b70: {
											v482 = ceq_r(v173, splat(4294967295u32 as u32));
											v483 = v482;
											v484 = bic_r(v394, v483);
											v485 = any(&v484);
											if v485 {
												v488 = add_r(v182, splat(8u32 as u32));
												v491 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v484, v488), 1);
												v492 = fla((cx.fp as u64).wrapping_add(33792), 176);
												cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v75 as u64); 8], &v484, 176);
												v497 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v173), splat(2u32 as u32))));
												v500 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v484, v497), 1);
												v501 = i9b0a959611412897(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v484, v492, splat64(v151 as u64), v224, v491, v500);
												v502 = cne_r(v501, splat(4294967295u32 as u32));
												v503 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v209.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v504 = and_r(v502, splat(1));
												v507 = bsl_r(v484, ceq_r(v504, and_r(v503, splat(1))), v482);
												v510 = v507;
												break 'b70;
											} else {
												v510 = v482;
												break 'b70;
											}
										}
										v511 = bsl_r(v394, v510, v410);
										v362 = v511;
										break 'b39;
									} else {
										v362 = v410;
										break 'b39;
									}
								} else {
									v362 = v384;
									break 'b39;
								}
							} else {
								v362 = v342;
								break 'b39;
							}
						}
						v364 = ceq_r(v362, R([vdupq_n_u32(0); 1]));
						v365 = and_r(v166, v364);
						v366 = any(&v365);
						if v366 {
							v513 = (((v152 as u64)) as *const u32).read_unaligned();
							v517 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v513 as u32), v103), splat(3u32 as u32))));
							{ let i = words1(v517); stj_u32(v365, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
		} else {
			return ;
		}
	}
}

/// `xt_full`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia00fca5c1224ce0a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64, a6: u32, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: R<1>) {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), [(a0 as u64); 8], &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a4 as u32), |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), [(a5 as u64); 8], &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a6 as u32), |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

