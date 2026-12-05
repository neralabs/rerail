//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75226d7e2ceed0f4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `ord_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75c9c83d32ebb70a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v24: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v12 = and_r(a2, splat(((!63u32)) as u32));
	v13 = add_r(v12, splat(64u32 as u32));
	v15 = clt_r(v13, splat(a1 as u32));
	v16 = bic_r(v1, v15);
	v17 = bsl_r(v16, splat(a1 as u32), v13);
	(v19, v20, v21) = (v1, v12, v12);
	'l1: loop {
		'b6: {
			v22 = any(&v19);
			if v22 {
				v27 = clt_r(v20, v17);
				v28 = and_r(v19, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v20, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add_r(splat(v10 as u32), v20);
							v40 = i28734d61ebf83c2a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v38, add_r(splat(v10 as u32), a2));
							v41 = bsl_r(v34, v40, v32);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v32;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = bic_r(v28, v45);
					v49 = bsl_r(v28, add_r(v21, bsl_r(v46, splat(0u32 as u32), splat(1u32 as u32))), v21);
					if v29 {
						v51 = add_r(v20, splat(1u32 as u32));
						(v19, v20, v21) = (v28, v51, v49);
						continue 'l1;
					} else {
						v24 = v49;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `merge_segments`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75dd18204e2d0781(cx: Cx) {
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
	i3414dda1c9580c59(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `state_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76742ba34b4bf72b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(6400), 352);
	v7 = fla((cx.fp as u64).wrapping_add(36096), 352);
	v8 = fla((cx.fp as u64).wrapping_add(47360), 352);
	i9148c3092aca6e5b(Cx { fp: cx.fp.wrapping_add(70144), ..cx }, v0, a0, splat(a1 as u32));
	v10 = fla((cx.fp as u64).wrapping_add(87552), 352);
	cpyb((cx.fp as u64).wrapping_add(47360), (cx.fp as u64).wrapping_add(87552), &v0, 352);
	cpyb((cx.fp as u64).wrapping_add(36096), (cx.fp as u64).wrapping_add(47360), &v0, 352);
	v13 = fla((cx.fp as u64).wrapping_add(36396), 352);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(36396)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(36376), 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(36376)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(36360), 352);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(36360)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(58880), 352);
	cpyb((cx.fp as u64).wrapping_add(58880), (cx.fp as u64).wrapping_add(36096), &v0, 352);
	v22 = fla((cx.fp as u64).wrapping_add(17664), 352);
	cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(58880), &v0, 352);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v0, 352);
	v25 = i9c15f99c55d1b892(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v6);
	return v25;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7694a6538bc99593(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
	v23 = add64(shrv64(v19, and_r(lo::<1, 2>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76dce18a758db57a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: u32;
	let mut v55: i64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v68: i64;
	let mut v69: R<2>;
	let mut v70: i64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v92: u32;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: u32;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v153: u32;
	let mut v151: u32;
	let mut v99: bool;
	let mut v118: u32;
	let mut v172: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v155: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v156: R<2>;
	let mut v164: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = ib09c392eb358cae3(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, a1);
	if ((0u32 < v24)) {
		v27 = 0u32;
		'l3: loop {
			'b6: {
				v28 = add_r(splat(v27 as u32), a3);
				v30 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v31 = (v30 as u32);
				v33 = clt_r(v28, splat(v24 as u32));
				v34 = and_r(v7, v33);
				v35 = bic_r(v7, v33);
				v36 = any(&v34);
				if v36 {
					v40 = ia487095e7ae3a3ad(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v34, a1, v28, a2);
					v43 = v40;
					break 'b6;
				} else {
					v43 = splat64(v16 as u64);
					break 'b6;
				}
			}
			'b9: {
				v44 = bsl_w(v35, splat64((0i64 as i64) as u64), v43);
				v45 = (v31 == 3u32);
				if v45 {
					v50 = splat(if v45 { u32::MAX } else { 0 });
					break 'b9;
				} else {
					v48 = (v31 == 1u32);
					if v48 {
						v61 = cge_r(v28, splat(v24 as u32));
						v62 = v61;
						v63 = bic_r(v7, v62);
						v64 = any(&v63);
						if v64 {
							v67 = a0.wrapping_add(24u64);
							v68 = (((v67 as u64)) as *const i64).read_unaligned();
							v69 = sub64(v44, splat64(v68 as u64));
							v70 = (((v67 as u64)) as *const i64).read_unaligned();
							v71 = ge64s(v44, splat64(v70 as u64));
							v73 = and_r(v71, ge64s(v69, splat64((0i64 as i64) as u64)));
							v76 = and_r(v73, lt64s(v69, splat64((4096i64 as i64) as u64)));
							v77 = bic_r(v63, v76);
							v81 = bsl_r(v63, cne_r(bsl_r(v77, splat(4294967295u32 as u32), (lo::<1, 2>(v69))), splat(4294967295u32 as u32)), v61);
							v50 = v81;
							break 'b9;
						} else {
							v50 = v61;
							break 'b9;
						}
					} else {
						v50 = splat(if v48 { u32::MAX } else { 0 });
						break 'b9;
					}
				}
			}
			'b16: {
				v51 = v50;
				v52 = bic_r(v7, v51);
				v54 = icf7e59d117a7c558(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, bsl_r(v52, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
				v55 = (a5 as i64);
				v57 = ceq_r(a3, splat(0u32 as u32));
				v58 = and_r(v7, v57);
				v59 = any(&v58);
				if v59 {
					((((((v55 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v54);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b26: {
				v92 = ((((((v55 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
				if ((v92 != 0u32)) {
					'b23: {
						if v36 {
							v101 = i023156818c29dc49(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v34, a0, v44);
							v104 = v101;
							break 'b23;
						} else {
							v104 = splat64(v21 as u64);
							break 'b23;
						}
					}
					v105 = bsl_w(v35, splat64(0u64 as u64), v104);
					v108 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, (lo::<1, 2>(and_r(v105, splat64(65535u64 as u64)))), a3, a4, a5);
					v111 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, (lo::<1, 2>(shr64(v105, (16u64 as u32) % 64))), a3, a4, a5);
					v113 = eq64(v105, splat64(1u64 as u64));
					v114 = bic_r(v7, v113);
					v116 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
					if v59 {
						'b38: {
							v118 = v24.wrapping_sub(v27);
							if ((v118 < a4)) {
								v124 = v118;
								break 'b38;
							} else {
								v124 = a4;
								break 'b38;
							}
						}
						v125 = (v124 as u64);
						v126 = (((a0 as u64)) as *const u64).read_unaligned();
						(((a0 as u64)) as *mut u64).write_unaligned(v126.wrapping_add(v125));
						if ((v31 == 1u32)) {
							v131 = a0.wrapping_add(40u64);
							v132 = (v108 as u64);
							v135 = v132.wrapping_add((((v111 as u64)).wrapping_shl(16u64 as u32)));
							v136 = (((v131 as u64)) as *const u64).read_unaligned();
							(((v131 as u64)) as *mut u64).write_unaligned(v136.wrapping_add(v135));
							v139 = a0.wrapping_add(32u64);
							v140 = (v116 as u64);
							v141 = (((v139 as u64)) as *const u64).read_unaligned();
							(((v139 as u64)) as *mut u64).write_unaligned(v141.wrapping_add(v140));
							break 'b26;
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				} else {
					if v59 {
						'b29: {
							if ((v24.wrapping_sub(v27) < a4)) {
								v153 = v24;
								break 'b29;
							} else {
								v151 = v27.wrapping_add(a4);
								v153 = v151;
								break 'b29;
							}
						}
						if v59 {
							if ((v27 < v153)) {
								v155 = v27;
								'l45: loop {
									v156 = if05dbccfc426c0f7(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v58, a1, v155, a2);
									ie444c97213a58478(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v58, a0, v156, 1u64);
									if v59 {
										v164 = v155.wrapping_add(1u32);
										if v59 {
											if ((v164 < v153)) {
												v155 = v164;
												continue 'l45;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
			}
			v99 = any(&v7);
			if v99 {
				v172 = v27.wrapping_add(a4);
				if v99 {
					if ((v172 < v24)) {
						v27 = v172;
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
		return ;
	}
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i770537c347507ea9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
	let mut v47: R<1>;
	let mut v59: bool;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v130: R<1>;
	let mut v126: u32;
	let mut v128: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v131: R<1>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: u32;
	let mut v184: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v197: u32;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<1>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v283: u64;
	let mut v286: R<1>;
	let mut v288: R<2>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v294: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v300: u32;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v319: u64;
	let mut v322: R<1>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v328: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v269: u32;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v461: u32;
	let mut v465: R<1>;
	let mut v338: R<1>;
	let mut v339: u64;
	let mut v340: u32;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v358: R<1>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v377: R<1>;
	let mut v359: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v458: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v459: R<1>;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<1>;
	let mut v413: R<1>;
	let mut v414: R<2>;
	let mut v416: R<1>;
	let mut v418: R<2>;
	let mut v424: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	v16 = k;
	v47 = R([vdupq_n_u32(0); 1]);
	v59 = false;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64).wrapping_add(7936);
	v75 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v77 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	core::ptr::copy((v75 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v80 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a5, a3, a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v102 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(16u32) as u32), a28);
			v107 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v108 = cge_r(v102, splat(v107 as u32));
			v109 = v108;
			v110 = bic_r(v16, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v114 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v115 = (v114 != 0u32);
					if v115 {
						v130 = splat(if v115 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v126 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v128 = bsl_r(v110, splat(if ((v126 != 0u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
						v130 = v128;
						break 'b8;
					}
				}
				v131 = bsl_r(v110, v130, v108);
				v118 = v131;
				break 'b7;
			} else {
				v118 = v108;
				break 'b7;
			}
		}
		v119 = v118;
		v120 = and_r(v16, v119);
		v121 = bic_r(v16, v120);
		v122 = any(&v121);
		if v122 {
			v134 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v134);
			v137 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v137);
			v140 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v140);
			v143 = (((v88.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v143);
			v146 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v146);
			v149 = (((v88.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v149);
			v151 = v147.wrapping_add(324u64);
			v152 = (((v151 as u64)) as *const u32).read_unaligned();
			v156 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v152 as u32), v102), splat(3u32 as u32))));
			v159 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v121, v156), 1);
			v162 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v159.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v163 = and_r(v121, v162);
			v164 = orr_r(v120, v163);
			v165 = bic_r(v121, v164);
			v166 = any(&v165);
			if v166 {
				'b17: {
					v169 = (((v91 as u64)) as *const u32).read_unaligned();
					v171 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v172 = i1cd7acb996fe9116(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v144, v147, v102, v169);
					v173 = (((v151 as u64)) as *const u32).read_unaligned();
					v177 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v173 as u32), v102), splat(0u32 as u32))));
					v180 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v177), 1);
					v181 = i390a73179e845c56(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v180, v169);
					v183 = (((v150.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v184 = v183.wrapping_sub(1u32);
					v185 = (cx.fp as u64).wrapping_add(22784);
					v187 = (((v88.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v188 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v187);
					v190 = (((v88.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v191 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v190);
					v192 = (cx.fp as u64).wrapping_add(24320);
					i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v88, v188, v191, 5u32, v171, 2u32);
					v194 = (cx.fp as u64).wrapping_add(36352);
					core::ptr::copy((v194 as u64) as *const u8, (v192 as u64) as *mut u8, 48);
					core::ptr::copy((v192 as u64) as *const u8, (v185 as u64) as *mut u8, 48);
					v197 = (((v151 as u64)) as *const u32).read_unaligned();
					v201 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v197 as u32), v102), splat(2u32 as u32))));
					v204 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v201), 1);
					v205 = v204;
					v206 = i9035bf85dba5e272(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v144, v147, v102, v169);
					v207 = cne_r(v206, splat(4294967295u32 as u32));
					v208 = iab79d63128ad4b9e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v135, v144, v147, v102, v169, v171);
					v209 = ib04b8111bf73ce3a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v135, v138, v141, v144, v185, v147, v102, v181, v208);
					v210 = and_r(v209, splat(v184 as u32));
					if v166 {
						if ((0u32 <= v184)) {
							(v213, v214, v215, v216, v217) = (v165, v210, splat(if false { u32::MAX } else { 0 }), v47, 0u32);
							'l18: loop {
								'b25: {
									v218 = v150.wrapping_add(384u64);
									v219 = mul_r(splat(16u32 as u32), v214);
									v221 = add64(splat64(v218 as u64), cat_w(v219, R([vdupq_n_u32(0); 1])));
									v222 = { let a = at(0u64.wrapping_add((v218 as u64)), v219, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v213); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v224 = ceq_r(v222, splat(0u32 as u32));
									v225 = and_r(v213, v224);
									v226 = any(&v225);
									if v226 {
										v237 = { let a = at(0u64.wrapping_add((v218 as u64)), v219, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v102, splat(1u32 as u32))); let b = bits(&v225); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
										v238 = bsl_r(v225, v237, v222);
										v241 = v238;
										break 'b25;
									} else {
										v241 = v222;
										break 'b25;
									}
								}
								'b31: {
									v243 = ceq_r(v241, splat(0u32 as u32));
									v244 = and_r(v213, v243);
									v245 = bsl_r(v244, splat(if true { u32::MAX } else { 0 }), v215);
									v246 = orr_r(v216, v244);
									v247 = bic_r(v213, v246);
									v248 = bic_r(v247, v164);
									v249 = any(&v248);
									if v249 {
										v252 = ie0aa3e7792e9386f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v248, v74, v135, v138, v141, v144, v185, v147, v102, v181, v208, sub_r(v241, splat(1u32 as u32)), v169, v171);
										v253 = v252;
										v254 = and_r(v248, v253);
										v255 = orr_r(v246, v254);
										v256 = bic_r(v248, v255);
										v257 = bic_r(v256, v164);
										v260 = bsl_r(v257, and_r(add_r(v214, splat(1u32 as u32)), splat(v184 as u32)), v214);
										(v263, v264) = (v255, v260);
										break 'b31;
									} else {
										(v263, v264) = (v246, v214);
										break 'b31;
									}
								}
								v265 = bic_r(v213, v263);
								v266 = bic_r(v265, v164);
								v267 = any(&v266);
								if v267 {
									v269 = v217.wrapping_add(1u32);
									if v267 {
										if ((v269 <= v184)) {
											(v213, v214, v215, v216, v217) = (v266, v264, v245, v263, v269);
											continue 'l18;
										} else {
											(v228, v229) = (v264, v245);
											break 'b17;
										}
									} else {
										(v228, v229) = (v264, v245);
										break 'b17;
									}
								} else {
									(v228, v229) = (v264, v245);
									break 'b17;
								}
							}
						} else {
							(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
							break 'b17;
						}
					} else {
						(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
						break 'b17;
					}
				}
				if v166 {
					'b26: {
						v277 = v207;
						v278 = and_r(v165, v277);
						v279 = bic_r(v165, v277);
						v280 = any(&v278);
						if v280 {
							v283 = v150.wrapping_add(384u64);
							v286 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(1u32 as u32)));
							v288 = add64(splat64(v283 as u64), cat_w(v286, R([vdupq_n_u32(0); 1])));
							{ let a = at(0u64.wrapping_add((v283 as u64)), v286, 1); let xs = words1(v205); let ys = [0; 16]; let b = bits(&v278); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v293 = v229;
							break 'b26;
						} else {
							v293 = splat(if v59 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					'b34: {
						v294 = any(&v279);
						if v294 {
							'b37: {
								v296 = and_r(v208, splat(2147483647u32 as u32));
								v298 = add_r(splat(v171.wrapping_mul(8u32) as u32), v296);
								v300 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v303 = add_r(add_r(splat(v300 as u32), mul_r(splat(128u32 as u32), v298)), splat(8u32 as u32));
								v306 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v279, v303), 1);
								v307 = cne_r(v306, splat(0u32 as u32));
								v308 = v307;
								v309 = and_r(v279, v308);
								v310 = any(&v309);
								if v310 {
									v319 = v150.wrapping_add(384u64);
									v322 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(2u32 as u32)));
									v324 = add64(splat64(v319 as u64), cat_w(v322, R([vdupq_n_u32(0); 1])));
									v325 = ic2da5e77c025fd62(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v309, v74, v135, v144, v185, v147, v102);
									{ let a = at(0u64.wrapping_add((v319 as u64)), v322, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v325)))); let ys = [0; 16]; let b = bits(&v309); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									break 'b37;
								} else {
									break 'b37;
								}
							}
							v332 = ceq_r(v229, R([vdupq_n_u32(0); 1]));
							v333 = and_r(v279, v332);
							v334 = bic_r(v279, v332);
							v335 = bsl_r(v333, splat(if false { u32::MAX } else { 0 }), v293);
							v336 = any(&v334);
							if v336 {
								'b50: {
									v338 = and_r(v334, v308);
									v339 = (cx.fp as u64).wrapping_add(22816);
									v340 = (((base_on(&v338, (v339 as u64)) as u64)) as *const u32).read_unaligned();
									v343 = and_r(v307, splat(if ((v340 != 0u32)) { u32::MAX } else { 0 }));
									v344 = and_r(v334, v343);
									v345 = bic_r(v334, v343);
									v346 = any(&v344);
									if v346 {
										'b51: {
											v349 = fla((cx.fp as u64).wrapping_add(27904), 128);
											v350 = ib1d74f4a793d3c64(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v344, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v185 as u64), splat64(v147 as u64), v102, v181, v349);
											v351 = ia5f7c3e73c2bdcea(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v344, splat64(v74 as u64), splat64(v144 as u64), splat64(v185 as u64), v296, v349, v350);
											v352 = cne_r(v172, splat(4294967295u32 as u32));
											v353 = v352;
											v354 = and_r(v344, v353);
											v355 = any(&v354);
											if v355 {
												v361 = fla((cx.fp as u64).wrapping_add(33280), 176);
												cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v74 as u64); 16], &v354, 176);
												v363 = fla((cx.fp as u64).wrapping_add(39936), 48);
												cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 48), [(v185 as u64); 16], &v354, 48);
												v368 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
												v371 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v354, v368), 1);
												v372 = i4e299cf00553691e(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v354, v361, splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v363, splat64(v147 as u64), v102, v181, v371);
												v374 = bsl_r(v354, cne_r(v372, splat(4294967295u32 as u32)), v352);
												v377 = v374;
												break 'b51;
											} else {
												v377 = v352;
												break 'b51;
											}
										}
										v379 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v380 = and_r(v344, v379);
										v381 = bic_r(v344, v379);
										v382 = ceq_r(v351, splat(0u32 as u32));
										v384 = bsl_r(v380, and_r(v382, v377), v335);
										v385 = any(&v381);
										if v385 {
											v387 = v382;
											v388 = and_r(v381, v387);
											v389 = bic_r(v381, v387);
											v391 = bsl_r(v388, ceq_r(v377, R([vdupq_n_u32(0); 1])), v384);
											v392 = any(&v389);
											if v392 {
												'b63: {
													v396 = ceq_r(and_r(v351, splat(2147483648u32 as u32)), splat(0u32 as u32));
													v397 = v396;
													v398 = and_r(v389, v397);
													v399 = any(&v398);
													if v399 {
														v402 = fla((cx.fp as u64).wrapping_add(33280), 176);
														cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v74 as u64); 16], &v398, 176);
														v404 = fla((cx.fp as u64).wrapping_add(38912), 48);
														cpy(at((cx.fp as u64).wrapping_add(38912), iota(0), 48), [(v185 as u64); 16], &v398, 48);
														v406 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 48);
														v407 = fla((cx.fp as u64).wrapping_add(38936), 48);
														v408 = ld_u32(((cx.fp as u64).wrapping_add(38936)) as *const u8, iota(0), 48);
														v413 = lda_u32(add64(v406, mul64(cat_w(add_r(v408, v296), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v398);
														v414 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v398, v402, v413);
														v416 = sub_r(and_r(v351, splat(268435455u32 as u32)), splat(1u32 as u32));
														v418 = lda_u64(add64(v414, splat64(600u64 as u64)), v398);
														v424 = lda_u32(add64(v414, add64(v418, cat_w(mul_r(splat(4u32 as u32), v416), R([vdupq_n_u32(0); 1])))), v398);
														v426 = bsl_r(v398, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v424.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v396);
														v429 = v426;
														break 'b63;
													} else {
														v429 = v396;
														break 'b63;
													}
												}
												v430 = bsl_r(v389, v429, v391);
												v358 = v430;
												break 'b50;
											} else {
												v358 = v391;
												break 'b50;
											}
										} else {
											v358 = v384;
											break 'b50;
										}
									} else {
										v358 = v335;
										break 'b50;
									}
								}
								v359 = any(&v345);
								if v359 {
									'b60: {
										v432 = ceq_r(v172, splat(4294967295u32 as u32));
										v433 = v432;
										v434 = bic_r(v345, v433);
										v435 = any(&v434);
										if v435 {
											v438 = fla((cx.fp as u64).wrapping_add(33280), 176);
											cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v74 as u64); 16], &v434, 176);
											v440 = fla((cx.fp as u64).wrapping_add(39936), 48);
											cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 48), [(v185 as u64); 16], &v434, 48);
											v445 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
											v448 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v434, v445), 1);
											v449 = i4e299cf00553691e(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v434, v438, splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v440, splat64(v147 as u64), v102, v181, v448);
											v450 = cne_r(v449, splat(4294967295u32 as u32));
											v451 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v452 = and_r(v450, splat(1));
											v455 = bsl_r(v434, ceq_r(v452, and_r(v451, splat(1))), v432);
											v458 = v455;
											break 'b60;
										} else {
											v458 = v432;
											break 'b60;
										}
									}
									v459 = bsl_r(v345, v458, v358);
									v313 = v459;
									break 'b34;
								} else {
									v313 = v358;
									break 'b34;
								}
							} else {
								v313 = v335;
								break 'b34;
							}
						} else {
							v313 = v293;
							break 'b34;
						}
					}
					v315 = ceq_r(v313, R([vdupq_n_u32(0); 1]));
					v316 = and_r(v165, v315);
					v317 = any(&v316);
					if v317 {
						v461 = (((v151 as u64)) as *const u32).read_unaligned();
						v465 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v461 as u32), v102), splat(3u32 as u32))));
						{ let i = words1(v465); stj_u32(v316, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	}
}

/// `sk_label_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i777ce92c617f84b6(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			ibacecba51bd9fc2c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v17 = i1e1d40ff1f57badc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7790b14e1df241bb(cx: Cx) {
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
	i9a26b99892aa1212(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i779acf4345e9dbbd(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v7 = mul_r(splat(4u32 as u32), a1);
	v12 = ld_u32((0u64.wrapping_add((v6 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v7), 1);
	v13 = i6f86c6bd36572194(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v12);
	return v13;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77a848c173fe0bc1(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v6: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v39: u8;
	let mut v31: u64;
	let mut v32: u32;
	let mut v37: u8;
	let mut v40: u32;
	let mut v42: u64;
	let mut v45: u64;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: u32;
	let mut v67: u64;
	let mut v70: u64;
	v3 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v15 = 0u64;
	(v17, v18, v19, v20) = (0u32, 0u64, v6, v15);
	'l1: loop {
		'b4: {
			v21 = a0.wrapping_add(8u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v24)) {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v39 = 0u8;
				break 'b4;
			} else {
				v31 = (((a0 as u64)) as *const u64).read_unaligned();
				v32 = (((v21 as u64)) as *const u32).read_unaligned();
				(((v21 as u64)) as *mut u32).write_unaligned(v32.wrapping_add(1u32));
				v37 = (((v31.wrapping_add(((v32 as u64))) as u64)) as *const u8).read_unaligned();
				v39 = v37;
				break 'b4;
			}
		}
		'b7: {
			v40 = (v39 as u32);
			v42 = (((v40 & 127u32)) as u64);
			v45 = (v18 | v42.wrapping_shl(((v17 as u64)) as u32));
			if ((((v40 & 128u32)) == 0u32)) {
				v49 = orr_r(v19, v3);
				(v52, v53) = (v49, v45);
				break 'b7;
			} else {
				(v52, v53) = (v19, v20);
				break 'b7;
			}
		}
		'b12: {
			v54 = bic_r(v3, v52);
			v55 = any(&v54);
			if v55 {
				v57 = v17.wrapping_add(7u32);
				if v55 {
					if ((v57 < 64u32)) {
						(v17, v18, v19, v20) = (v57, v45, v52, v53);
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
		'b17: {
			if v55 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v67 = if any(&v54) { 0u64 } else { v53 };
				v70 = v67;
				break 'b17;
			} else {
				v70 = v53;
				break 'b17;
			}
		}
		return v70;
	}
}

/// `wave_gate_lowest`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7843d8f546366815(cx: Cx) {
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
	i4d49c240bdeb0288(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i784f408709a22419(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v37: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		ifaee0b159121348e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v15 = (cx.fp as u64).wrapping_add(20736);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(7628);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v18, v20);
		v23 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v15 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v37 = 1u32;
			break 'b3;
		}
	}
	return v37;
}

/// `square_map_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78826ce1c8829f98(cx: Cx) {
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
	ia1e691dcd75369d9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_entry`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78833929ffe65c23(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `k0_pass_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7887d1456501c74c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v137 = i872216a27d00f737(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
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

/// `own_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7930db14f437407d(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v39: u32;
	let mut v44: R<2>;
	v3 = k;
	v13 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v16 = fla((cx.fp as u64).wrapping_add(6912), 240);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(6920), 240);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6920)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(6928), 240);
	v26 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v3, splat(((v26 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(6928)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6932), 240);
	v30 = fla((cx.fp as u64).wrapping_add(14592), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, splat(v13 as u32));
	v32 = fla((cx.fp as u64).wrapping_add(27648), 64);
	cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(27648), &v3, 64);
	v35 = ld_u32(((cx.fp as u64).wrapping_add(14592).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words1(iota(0)); stj_u32(v3, v35, |j| (((cx.fp as u64).wrapping_add(6932)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6936), 240);
	v39 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u8(v3, and_r(splat(if ((v39 != 0u32)) { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6936)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(6912).wrapping_add(32u64), iota(0), 240), [(a0 as u64); 16], &v3, 208);
	v44 = fla((cx.fp as u64).wrapping_add(16896), 240);
	cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(6912), &v3, 240);
	return ;
}

/// `semi_change_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i793f7625d79e2902(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `drop_parts_drop_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7947cd30fabaf43b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v122: R<1>;
	let mut v144: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v146: R<1>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: u32;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v147: u32;
	let mut v166: R<1>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v176: u32;
	let mut v182: u32;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v194: R<1>;
	let mut v197: R<2>;
	let mut v198: u32;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v216: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: u64;
	let mut v224: i64;
	let mut v225: i32;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: u32;
	v7 = k;
	v48 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(8704);
	v57 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(208384);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a5, a3, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v7, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words1(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 15] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			v125 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v73 as u64) as *const u8, (v125 as u64) as *mut u8, 16);
			v128 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v56, v128);
			v131 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v56, v131);
			v133 = (((v125 as u64)) as *const u64).read_unaligned();
			v134 = (v133 as u32);
			v135 = fla((cx.fp as u64).wrapping_add(22016), 5200);
			v136 = i540d399ec55a139b(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, splat64(v56 as u64), v134, v135);
			v138 = (((v129.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v139 = (v138 as u32);
			(v141, v142, v143) = (v7, a30, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v144 = any(&v141);
					if v144 {
						v150 = clt_r(v142, splat(v139 as u32));
						v151 = and_r(v141, v150);
						v152 = any(&v151);
						if v152 {
							v156 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v142));
							v159 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v151, v156), 1);
							v160 = (words1(v136)[first(&v151) & 15] as u32);
							v161 = i30f27eea17137fac(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v151, v135, v160, v159, 0u64, splat(0u32 as u32), (0i64 as i32));
							v163 = bsl_r(v151, add_r(v143, v161), v143);
							if v152 {
								v166 = add_r(v142, splat(a31 as u32));
								(v141, v142, v143) = (v151, v166, v163);
								continue 'l14;
							} else {
								v146 = v163;
								break 'b19;
							}
						} else {
							v146 = v143;
							break 'b19;
						}
					} else {
						v146 = v143;
						break 'b19;
					}
				}
				'b24: {
					v147 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v146, a30, a31, a27);
					if v86 {
						v169 = a28.wrapping_add(0u64);
						v170 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v85, v132, v147);
						(((v169 as u64)) as *mut u32).write_unaligned(v170);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v176 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v176 == 4294967295u32)) {
					return ;
				} else {
					if ((0u32 < v139)) {
						(v182, v183) = (0u32, splat(0u32 as u32));
						'l29: loop {
							'b32: {
								v184 = add_r(splat(v182 as u32), a30);
								v186 = clt_r(v184, splat(v139 as u32));
								v187 = and_r(v7, v186);
								v188 = bic_r(v7, v186);
								v189 = any(&v187);
								if v189 {
									v194 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v184));
									v197 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v187, v194), 1);
									v198 = (words1(v136)[first(&v187) & 15] as u32);
									v199 = i30f27eea17137fac(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v187, v135, v198, v197, 0u64, splat(0u32 as u32), (0i64 as i32));
									v202 = v199;
									break 'b32;
								} else {
									v202 = splat(v48 as u32);
									break 'b32;
								}
							}
							'b35: {
								v203 = bsl_r(v188, splat(0u32 as u32), v202);
								v204 = fla((cx.fp as u64).wrapping_add(190464), 8);
								v205 = fla((cx.fp as u64).wrapping_add(190720), 8);
								i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v203, a30, a31, a27);
								v207 = fla((cx.fp as u64).wrapping_add(194560), 8);
								cpyb((cx.fp as u64).wrapping_add(190720), (cx.fp as u64).wrapping_add(194560), &v7, 8);
								cpyb((cx.fp as u64).wrapping_add(190464), (cx.fp as u64).wrapping_add(190720), &v7, 8);
								v211 = cne_r(v203, splat(0u32 as u32));
								v212 = and_r(v7, v211);
								v213 = any(&v212);
								if v213 {
									v216 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v184));
									v219 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v212, v216), 1);
									v220 = add_r(splat(v176 as u32), v183);
									v221 = ld_u32(((cx.fp as u64).wrapping_add(190464)) as *const u8, iota(0), 8);
									v222 = add_r(v220, v221);
									v223 = (cx.fp as u64).wrapping_add(21000);
									v224 = (((v223 as u64)) as *const i64).read_unaligned();
									v225 = (v224 as i32);
									v226 = (words1(v136)[first(&v212) & 15] as u32);
									v227 = i30f27eea17137fac(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v212, v135, v226, v219, v132, v222, v225);
									break 'b35;
								} else {
									break 'b35;
								}
							}
							v230 = fla((cx.fp as u64).wrapping_add(190468), 8);
							v231 = ld_u32(((cx.fp as u64).wrapping_add(190468)) as *const u8, iota(0), 8);
							v232 = add_r(v183, v231);
							v233 = any(&v7);
							if v233 {
								v235 = v182.wrapping_add(a31);
								if v233 {
									if ((v235 < v139)) {
										(v182, v183) = (v235, v232);
										continue 'l29;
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
	}
}

/// `wv_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79ff58965cc31e84(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: i64;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v219: u64;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: i64;
	let mut v229: bool;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: u64;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v287: R<1>;
	let mut v288: R<2>;
	let mut v293: u64;
	let mut v295: R<1>;
	let mut v300: R<1>;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v289: R<1>;
	let mut v291: R<2>;
	'b5: {
		v2 = k;
		v33 = ceq_r(a5, splat(0u32 as u32));
		v34 = and_r(v2, v33);
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v39 = ceq_r(a3, splat(6u32 as u32));
			v40 = and_r(v35, v39);
			v41 = a1.wrapping_add(16u64);
			v42 = (((base_on(&v40, (v41 as u64)) as u64)) as *const u64).read_unaligned();
			v43 = ceq_r(a5, splat(1u32 as u32));
			v44 = v43;
			v45 = bic_r(v40, v44);
			v46 = bsl_r(v45, splat(324u32 as u32), splat(320u32 as u32));
			v49 = ld_u32(base_on(&v40, 0u64.wrapping_add((v42 as u64))), ix_on(v40, v46), 1);
			v51 = bsl_w(v40, cat_w(v49, R([vdupq_n_u32(0); 1])), a2);
			v52 = orr_r(v34, v40);
			v53 = bic_r(v35, v52);
			v54 = any(&v53);
			if v54 {
				'b8: {
					v59 = cle_r(a3, splat(1u32 as u32));
					v60 = ceq_r(a5, splat(2u32 as u32));
					v62 = and_r(v59, v60);
					v63 = and_r(v53, v62);
					v64 = any(&v63);
					if v64 {
						v68 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						v69 = a1.wrapping_add(8u64);
						v70 = (((v69 as u64)) as *const u64).read_unaligned();
						v71 = a1.wrapping_add(32u64);
						v72 = (((v69 as u64)) as *const u64).read_unaligned();
						v73 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v63, v70, v71, v72, a4);
						v75 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v73));
						v78 = ld_u32((0u64.wrapping_add((v68 as u64))) as *const u8, ix_on(v63, v75), 1);
						v81 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v78, splat(65535u32 as u32))));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v81), 1);
						v86 = bsl_w(v63, cat_w(v84, R([vdupq_n_u32(0); 1])), v51);
						v87 = orr_r(v52, v63);
						(v90, v91) = (v87, v86);
						break 'b8;
					} else {
						(v90, v91) = (v52, v51);
						break 'b8;
					}
				}
				v92 = bic_r(v53, v90);
				v93 = any(&v92);
				if v93 {
					'b13: {
						v95 = ceq_r(a3, splat(0u32 as u32));
						v96 = ceq_r(a5, splat(3u32 as u32));
						v98 = and_r(v95, v96);
						v99 = and_r(v92, v98);
						v100 = any(&v99);
						if v100 {
							v103 = a1.wrapping_add(8u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							v105 = a1.wrapping_add(32u64);
							v106 = (((v103 as u64)) as *const u64).read_unaligned();
							v107 = i22de980cbe6a013b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v99, v104, v105, v106, a4);
							v109 = bsl_w(v99, cat_w(v107, R([vdupq_n_u32(0); 1])), v91);
							v110 = orr_r(v90, v99);
							(v113, v114) = (v110, v109);
							break 'b13;
						} else {
							(v113, v114) = (v90, v91);
							break 'b13;
						}
					}
					v115 = bic_r(v92, v113);
					v116 = any(&v115);
					if v116 {
						'b18: {
							v120 = and_r(v95, ceq_r(a5, splat(4u32 as u32)));
							v121 = and_r(v115, v120);
							v122 = any(&v121);
							if v122 {
								v125 = a1.wrapping_add(8u64);
								v126 = (((v125 as u64)) as *const u64).read_unaligned();
								v127 = a1.wrapping_add(32u64);
								v128 = (((v125 as u64)) as *const u64).read_unaligned();
								v129 = iac998899706940dc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v121, v126, v127, v128, a4);
								v131 = bsl_w(v121, cat_w(v129, R([vdupq_n_u32(0); 1])), v114);
								v132 = orr_r(v113, v121);
								(v135, v136) = (v132, v131);
								break 'b18;
							} else {
								(v135, v136) = (v113, v114);
								break 'b18;
							}
						}
						v137 = bic_r(v115, v135);
						v138 = any(&v137);
						if v138 {
							'b23: {
								v140 = ceq_r(a3, splat(2u32 as u32));
								v141 = ceq_r(a3, splat(3u32 as u32));
								v144 = and_r(orr_r(v140, v141), v43);
								v145 = and_r(v137, v144);
								v146 = any(&v145);
								if v146 {
									v149 = a1.wrapping_add(8u64);
									v150 = (((v149 as u64)) as *const u64).read_unaligned();
									v151 = a1.wrapping_add(32u64);
									v152 = (((v149 as u64)) as *const u64).read_unaligned();
									v153 = if7471f5b4613d230(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v145, v150, v151, v152, a4);
									v155 = ceq_r(v153, splat(4294967295u32 as u32));
									v156 = bic_r(v145, v155);
									v157 = bsl_r(v156, v153, splat(4294967295u32 as u32));
									v159 = ceq_r(v157, splat(4294967295u32 as u32));
									v160 = bic_r(v145, v159);
									v161 = ((-1i64 as i32) as i64);
									v164 = bsl_w(v145, bsl_w(v160, cat_w(v157, R([vdupq_n_u32(0); 1])), splat64(v161 as u64)), v136);
									v165 = orr_r(v135, v145);
									(v168, v169) = (v165, v164);
									break 'b23;
								} else {
									(v168, v169) = (v135, v136);
									break 'b23;
								}
							}
							v170 = bic_r(v137, v168);
							v171 = any(&v170);
							if v171 {
								'b28: {
									v174 = and_r(v140, v60);
									v175 = and_r(v170, v174);
									v176 = any(&v175);
									if v176 {
										v180 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
										v181 = a1.wrapping_add(8u64);
										v182 = (((v181 as u64)) as *const u64).read_unaligned();
										v183 = a1.wrapping_add(32u64);
										v184 = (((v181 as u64)) as *const u64).read_unaligned();
										v185 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v175, v182, v183, v184, a4);
										v187 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v185));
										v190 = ld_u32((0u64.wrapping_add((v180 as u64))) as *const u8, ix_on(v175, v187), 1);
										v196 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v190, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v199 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v175, v196), 1);
										v201 = bsl_w(v175, cat_w(v199, R([vdupq_n_u32(0); 1])), v169);
										v202 = orr_r(v168, v175);
										(v205, v206) = (v202, v201);
										break 'b28;
									} else {
										(v205, v206) = (v168, v169);
										break 'b28;
									}
								}
								v207 = bic_r(v170, v205);
								v208 = any(&v207);
								if v208 {
									'b35: {
										v211 = and_r(v141, v96);
										v212 = and_r(v207, v211);
										v213 = any(&v212);
										if v213 {
											'b36: {
												v216 = a1.wrapping_add(8u64);
												v217 = (((v216 as u64)) as *const u64).read_unaligned();
												v218 = a1.wrapping_add(32u64);
												v219 = (((v216 as u64)) as *const u64).read_unaligned();
												v220 = if7471f5b4613d230(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v212, v217, v218, v219, a4);
												v222 = ceq_r(v220, splat(4294967295u32 as u32));
												v223 = bic_r(v212, v222);
												v224 = bsl_r(v223, v220, splat(4294967295u32 as u32));
												v226 = ceq_r(v224, splat(4294967295u32 as u32));
												v227 = bic_r(v212, v226);
												v228 = ((-1i64 as i32) as i64);
												v229 = any(&v227);
												if v229 {
													v237 = i697ea9b5463adaa9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v227, a1, v224, a4);
													v238 = bsl_w(v227, v237, splat64(v228 as u64));
													v241 = v238;
													break 'b36;
												} else {
													v241 = splat64(v228 as u64);
													break 'b36;
												}
											}
											v242 = bsl_w(v212, v241, v206);
											v243 = orr_r(v205, v212);
											(v232, v233) = (v243, v242);
											break 'b35;
										} else {
											(v232, v233) = (v205, v206);
											break 'b35;
										}
									}
									v234 = bic_r(v207, v232);
									v235 = any(&v234);
									if v235 {
										'b41: {
											v247 = and_r(ceq_r(a3, splat(4u32 as u32)), v60);
											v248 = and_r(v234, v247);
											v249 = any(&v248);
											if v249 {
												v252 = (((v41 as u64)) as *const u64).read_unaligned();
												v254 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v257 = ld_u32((0u64.wrapping_add((v252 as u64))) as *const u8, ix_on(v248, v254), 1);
												v259 = bsl_w(v248, cat_w(v257, R([vdupq_n_u32(0); 1])), v233);
												v260 = orr_r(v232, v248);
												(v263, v264) = (v260, v259);
												break 'b41;
											} else {
												(v263, v264) = (v232, v233);
												break 'b41;
											}
										}
										v265 = bic_r(v234, v263);
										v266 = any(&v265);
										if v266 {
											'b48: {
												v270 = and_r(ceq_r(a3, splat(5u32 as u32)), v60);
												v271 = and_r(v265, v270);
												v272 = any(&v271);
												if v272 {
													v275 = fla((cx.fp as u64).wrapping_add(1536), 8);
													{ let i = words1(iota(0)); stj_u64(v271, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v277 = i70caca3cd39382fa(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v271, splat64(a1 as u64), a4, v275);
													v278 = v277;
													v279 = and_r(v271, v278);
													v280 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
													v281 = bsl_w(v279, v280, v264);
													v282 = orr_r(v263, v279);
													v283 = bic_r(v271, v282);
													v284 = any(&v283);
													if v284 {
														v293 = (((v41 as u64)) as *const u64).read_unaligned();
														v295 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v300 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v293 as u64))) as *const u8, ix_on(v283, v295), 1);
														v302 = bsl_w(v283, cat_w(v300, R([vdupq_n_u32(0); 1])), v281);
														v303 = orr_r(v282, v283);
														(v287, v288) = (v303, v302);
														break 'b48;
													} else {
														(v287, v288) = (v282, v281);
														break 'b48;
													}
												} else {
													(v287, v288) = (v263, v264);
													break 'b48;
												}
											}
											v289 = bic_r(v265, v287);
											v291 = bsl_w(v289, cat_w(a4, R([vdupq_n_u32(0); 1])), v288);
											v57 = v291;
											break 'b5;
										} else {
											v57 = v264;
											break 'b5;
										}
									} else {
										v57 = v233;
										break 'b5;
									}
								} else {
									v57 = v206;
									break 'b5;
								}
							} else {
								v57 = v169;
								break 'b5;
							}
						} else {
							v57 = v136;
							break 'b5;
						}
					} else {
						v57 = v114;
						break 'b5;
					}
				} else {
					v57 = v91;
					break 'b5;
				}
			} else {
				v57 = v51;
				break 'b5;
			}
		} else {
			v57 = a2;
			break 'b5;
		}
	}
	return v57;
}

/// `sk_rank_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a3f49b9df624ce5(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v35: u32;
	let mut v36: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b4: {
		v6 = k;
		v17 = ib1a3991c0190b643(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (((v17 as i64)) as u64);
		v22 = (v20.wrapping_shr(56u64 as u32) as u32);
		v24 = (v20.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v24 & 9223372036854775808u64)) == 0u64)) {
			(v28, v29) = (v24, 0u32);
			'l3: loop {
				v30 = v28.wrapping_shl(1u64 as u32);
				v31 = v29.wrapping_add(1u32);
				v32 = any(&v6);
				if v32 {
					if ((((v30 & 9223372036854775808u64)) == 0u64)) {
						(v28, v29) = (v30, v31);
						continue 'l3;
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v35 = v34.wrapping_add(1u32);
		v36 = v22.wrapping_mul(32u32);
		if ((v35 < 32u32)) {
			v49 = v35;
			break 'b11;
		} else {
			v49 = 32u32;
			break 'b11;
		}
	}
	v54 = v18.wrapping_add((((v36.wrapping_add(v49).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v55 = (a2 as u32);
	v56 = (((v54 as u64)) as *const u32).read_unaligned();
	(((v54 as u64)) as *mut u32).write_unaligned(v56.wrapping_add(v55));
	return ;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a82f8759dab2108(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `chains_place_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ab515ca4d914a36(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v168: u32;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(52736);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v6, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v6, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(16u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v6, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v6, v97);
		v99 = bic_r(v6, v98);
		v100 = any(&v99);
		if v100 {
			v111 = (cx.fp as u64).wrapping_add(19968);
			v112 = (cx.fp as u64).wrapping_add(26624);
			ie33d8259c906257b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v99, v52, v69);
			v114 = (cx.fp as u64).wrapping_add(50176);
			core::ptr::copy((v114 as u64) as *const u8, (v112 as u64) as *mut u8, 208);
			core::ptr::copy((v112 as u64) as *const u8, (v111 as u64) as *mut u8, 208);
			v118 = (((v66.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v99, v52, v118);
			v121 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v80));
			v124 = ld_u32((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v99, v121), 1);
			v125 = add_r(v121, splat(4u32 as u32));
			v128 = ld_u32((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v99, v125), 1);
			v130 = (((v119.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			(v133, v134, v135) = (v99, 0u32, v98);
			'l11: loop {
				v136 = any(&v133);
				if v136 {
					v139 = clt_r(splat(v134 as u32), v128);
					v140 = and_r(v133, v139);
					v141 = any(&v140);
					if v141 {
						'b18: {
							v146 = add_r(splat(v130 as u32), mul_r(splat(4u32 as u32), add_r(v124, splat(v134 as u32))));
							v149 = ld_u32((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v140, v146), 1);
							v150 = ic17d5e327bdf7388(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v140, v111, v119, v80, v134, v149);
							v152 = cne_r(v150, splat(0u32 as u32));
							v153 = and_r(v140, v152);
							v154 = any(&v153);
							if v154 {
								v157 = add_r(v121, splat(12u32 as u32));
								{ let i = words1(v157); stj_u32(v153, v150, |j| ((0u64.wrapping_add((v119 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v161 = orr_r(v135, v153);
								v164 = v161;
								break 'b18;
							} else {
								v164 = v135;
								break 'b18;
							}
						}
						v165 = bic_r(v140, v164);
						v166 = any(&v165);
						if v166 {
							v168 = v134.wrapping_add(1u32);
							(v133, v134, v135) = (v165, v168, v164);
							continue 'l11;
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

/// `merge_enc_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b5842c7c64c226c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v137 = i16e52c0423491f1c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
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

/// `k0_atom`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b7acb50f06f04fd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: i64;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v0 = k;
		v13 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v14 = ibd37c1fa2d16f82e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a5, v13, a6);
		v16 = cne_r(v14, splat(4294967295u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u64(add64(a0, splat64(168u64 as u64)), v18);
				v23 = cat_w(a2, R([vdupq_n_u32(0); 1]));
				v24 = sx64(a3);
				v25 = ((-1i64 as i32) as i64);
				v26 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
				i5017e50f8a3f65a2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a1, 1u32, v22, v23, v24, v25, a4, v26);
				v28 = ide3d0dc1ff21b0f0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, a5, 30u32);
				v30 = ceq_r(v28, splat(4294967295u32 as u32));
				v31 = bic_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v37 = i9781fc20b7fe337b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v31, a0, a1, a2, a3, v28, a6);
					v38 = bsl_r(v31, v37, splat(4294967295u32 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat(4294967295u32 as u32);
					break 'b6;
				}
			}
			v42 = bsl_r(v18, v41, v14);
			v35 = v42;
			break 'b5;
		} else {
			v35 = v14;
			break 'b5;
		}
	}
	return v35;
}

