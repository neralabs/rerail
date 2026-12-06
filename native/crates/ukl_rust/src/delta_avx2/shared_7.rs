//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `layer_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1016ad30f1d8c140(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v40: R<1>;
	let mut v45: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v68: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v93: R<1>;
	'b4: {
		v3 = k;
		v16 = i02534042422cd217(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		v18 = ceq_r(v16, splat(4294967295u32 as u32));
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v23 = add64(a0, splat64(16u64 as u64));
			v24 = lda_u64(v23, v20);
			v26 = lda_u32(add64(v24, splat64(8u64 as u64)), v20);
			v27 = add64(a0, splat64(8u64 as u64));
			v28 = lda_u64(v27, v20);
			v29 = i55f78b1e73e4946f(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v20, v28, 0u32, v16, splat(5u32 as u32), 0u64);
			v32 = add_r(v26, (lo::<1, 2>(v29)));
			v33 = lda_u64(v27, v20);
			v34 = i55f78b1e73e4946f(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v20, v33, 0u32, v16, splat(3u32 as u32), 0u64);
			v37 = add_r(v32, (lo::<1, 2>(v34)));
			(v42, v43, v44) = (v20, v32, v37);
			'l3: loop {
				'b9: {
					v45 = any(&v42);
					if v45 {
						v53 = clt_r(v43, v44);
						v54 = and_r(v42, v53);
						v55 = any(&v54);
						if v55 {
							'b14: {
								v59 = R(core::array::from_fn(|r| vshlq_u32(add_r(v43, v44).0[r], vdupq_n_s32(-1))));
								v61 = lda_u64(add64(a0, splat64(72u64 as u64)), v54);
								v63 = ne64(v61, splat64(0u64 as u64));
								v64 = and_r(v54, v63);
								v65 = any(&v64);
								if v65 {
									{ let a = l64(v61); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v64); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v71 = lda_u64(v23, v54);
							v72 = i55f78b1e73e4946f(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v54, v71, 0u32, v59, splat(1u32 as u32), 0u64);
							v76 = clt_r((lo::<1, 2>(v72)), a2);
							v77 = and_r(v54, v76);
							v78 = bic_r(v54, v76);
							v80 = bsl_r(v77, add_r(v59, splat(1u32 as u32)), v43);
							v81 = bsl_r(v78, v59, v44);
							v82 = bic_r(v54, v19);
							(v42, v43, v44) = (v82, v80, v81);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v47 = clt_r(v43, v37);
					v48 = v47;
					v49 = and_r(v20, v48);
					v50 = any(&v49);
					if v50 {
						v84 = lda_u64(v23, v49);
						v85 = i55f78b1e73e4946f(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v49, v84, 0u32, v43, splat(1u32 as u32), 0u64);
						v89 = bsl_r(v49, ceq_r((lo::<1, 2>(v85)), a2), v47);
						v92 = v89;
						break 'b15;
					} else {
						v92 = v47;
						break 'b15;
					}
				}
				v93 = bsl_r(v20, v92, splat(if false { u32::MAX } else { 0 }));
				v40 = v93;
				break 'b4;
			}
		} else {
			v40 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v40;
}

/// `phase_kill`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1028387c573ca7eb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	'b3: {
		v2 = k;
		v18 = lda_u64(a1, v2);
		v20 = lda_u32(add64(a1, splat64(36u64 as u64)), v2);
		v21 = mul_r(splat(4u32 as u32), a2);
		v25 = lda_u32(add64(v18, cat_w(add_r(v20, v21), R([vdupq_n_u32(0); 1]))), v2);
		v27 = lda_u32(add64(a0, splat64(208u64 as u64)), v2);
		v28 = (words1(v27)[first(&v2) & 7] as u32);
		v29 = i0e010ff2345b6704(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a0, v28, v25);
		v30 = lda_u64(a1, v2);
		v32 = lda_u32(add64(a1, splat64(40u64 as u64)), v2);
		v36 = lda_u32(add64(v30, cat_w(add_r(v32, v21), R([vdupq_n_u32(0); 1]))), v2);
		v37 = cne_r(v36, splat(1u32 as u32));
		v40 = and_r(v37, ceq_r(v29, splat(4294967295u32 as u32)));
		v41 = and_r(v2, v40);
		v42 = any(&v41);
		if v42 {
			v44 = lda_u64(a1, v41);
			{ let a = l64(add64(v44, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v49 = ceq_r(v37, R([vdupq_n_u32(0); 1]));
		v52 = and_r(v49, cne_r(v29, splat(4294967295u32 as u32)));
		v53 = and_r(v2, v52);
		v54 = any(&v53);
		if v54 {
			v56 = lda_u64(a1, v53);
			{ let a = l64(add64(v56, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v53); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v61 = v49;
		v62 = and_r(v2, v61);
		v64 = lda_u64(add64(a0, splat64(176u64 as u64)), v62);
		v66 = and_r(v49, ne64(v64, splat64(0u64 as u64)));
		v67 = v66;
		v68 = and_r(v2, v67);
		v70 = lda_u64(add64(a0, splat64(184u64 as u64)), v68);
		v72 = lda_u32(add64(v70, splat64(8u64 as u64)), v68);
		v74 = and_r(v66, cne_r(v72, splat(0u32 as u32)));
		v75 = v74;
		v76 = and_r(v2, v75);
		v77 = any(&v76);
		if v77 {
			v79 = ia82ec48041360018(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v76, a0, a1, a2);
			v81 = bsl_r(v76, ceq_r(v79, R([vdupq_n_u32(0); 1])), v74);
			v84 = v81;
			break 'b9;
		} else {
			v84 = v74;
			break 'b9;
		}
	}
	'b12: {
		v85 = v84;
		v86 = and_r(v2, v85);
		v87 = any(&v86);
		if v87 {
			v89 = lda_u64(a1, v86);
			{ let a = l64(add64(v89, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v86); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v94 = lda_u64(a1, v2);
	v96 = lda_u32(add64(a1, splat64(44u64 as u64)), v2);
	v99 = add64(v94, cat_w(add_r(v96, v21), R([vdupq_n_u32(0); 1])));
	v100 = v37;
	v101 = bic_r(v2, v100);
	sta_u32(v99, v2, bsl_r(v101, splat(4294967295u32 as u32), v29));
	return ;
}

/// `wave_join_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10a18bb222192775(cx: Cx) {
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
	i4127bf5ae453c4d3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10a554316901df35(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v64: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v66: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v85: R<1>;
	let mut v90: R<1>;
	let mut v68: R<1>;
	let mut v93: u32;
	'b4: {
		v1 = k;
		v19 = (l64(a0)[first(&v1) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = (l64(a1)[first(&v1) & 7] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a2)[first(&v1) & 7] as u64);
		v30 = eq64(a2, splat64(v28 as u64));
		v31 = bic_r(v1, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a3)[first(&v1) & 7] as u64);
		v35 = eq64(a3, splat64(v33 as u64));
		v36 = bic_r(v1, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a4)[first(&v1) & 7] as u64);
		v40 = eq64(a4, splat64(v38 as u64));
		v41 = bic_r(v1, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a5)[first(&v1) & 7] as u64);
		v45 = eq64(a5, splat64(v43 as u64));
		v46 = bic_r(v1, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a6)[first(&v1) & 7] as u64);
		v50 = eq64(a6, splat64(v48 as u64));
		v51 = bic_r(v1, v50);
		v52 = orr_r(v47, v51);
		v53 = any(&v52);
		if v53 {
			v55 = eor_r(splat(2654435769u32 as u32), a9);
			(v61, v62, v63) = (v1, 0u32, v55);
			'l3: loop {
				'b9: {
					v64 = any(&v61);
					if v64 {
						v73 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v61);
						v75 = clt_r(splat(v62 as u32), v73);
						v76 = and_r(v61, v75);
						v77 = any(&v76);
						if v77 {
							v80 = i42c6a171550846ff(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v76, a0, a1, a2, a3, a4, a5, a6, a7, a8, v62);
							v81 = v80;
							v85 = bsl_r(v76, mul_r(eor_r(v63, (lo::<1, 2>(v81))), splat(2246822519u32 as u32)), v63);
							v90 = bsl_r(v76, mul_r(eor_r(v85, (lo::<1, 2>(shr64(v81, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v63);
							if v77 {
								v93 = v62.wrapping_add(1u32);
								(v61, v62, v63) = (v76, v93, v90);
								continue 'l3;
							} else {
								v66 = v90;
								break 'b9;
							}
						} else {
							v66 = v63;
							break 'b9;
						}
					} else {
						v66 = v63;
						break 'b9;
					}
				}
				v68 = eor_r(v66, R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v59 = v68;
				break 'b4;
			}
		} else {
			v57 = i5b0008c3afe408b3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v19, v23, v28, v33, v38, v43, v48, a7, a8, a9);
			v59 = v57;
			break 'b4;
		}
	}
	return v59;
}

/// `consolidate_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10cdbed71b2093e3(cx: Cx) {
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
	ib9afc5c9df4cc3e0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xoutputs`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10e44d980475c9f3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v136: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v5);
		v32 = lda_u32(add64(v29, cat_w(a2, R([vdupq_n_u32(0); 1]))), v5);
		v33 = fla((cx.fp as u64).wrapping_add(10752), 4);
		{ let i = words1(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v35 = ceq_r(v32, splat(2u32 as u32));
		v36 = v35;
		v37 = and_r(v5, v36);
		v38 = bic_r(v5, v36);
		v39 = any(&v37);
		if v39 {
			v41 = fla((cx.fp as u64).wrapping_add(10496), 4);
			v42 = i86018d94598e5436(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v37, a0, a2, v41, v33);
			v45 = v42;
			break 'b3;
		} else {
			v45 = splat(v15 as u32);
			break 'b3;
		}
	}
	'b6: {
		v46 = bsl_r(v38, splat(4294967295u32 as u32), v45);
		v48 = cne_r(v46, splat(4294967295u32 as u32));
		v49 = and_r(v5, v48);
		v50 = any(&v49);
		if v50 {
			v52 = i6293e2f06e7c8ebb(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, a2, v46, a3, a4);
			(v55, v56) = (v49, v52);
			break 'b6;
		} else {
			(v55, v56) = (v12, splat(v15 as u32));
			break 'b6;
		}
	}
	'b11: {
		v57 = bic_r(v5, v55);
		v58 = any(&v57);
		if v58 {
			'b12: {
				v62 = orr_r(ceq_r(v32, splat(1u32 as u32)), v35);
				v63 = and_r(v57, v62);
				v64 = any(&v63);
				if v64 {
					v69 = ice2546e6d0f4755f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v63, a0, a2, false, a3, a4);
					v70 = bsl_r(v63, v69, v56);
					v71 = orr_r(v55, v63);
					(v74, v75) = (v71, v70);
					break 'b12;
				} else {
					(v74, v75) = (v55, v56);
					break 'b12;
				}
			}
			v76 = bic_r(v57, v74);
			v77 = any(&v76);
			if v77 {
				'b17: {
					v80 = ceq_r(v32, splat(7u32 as u32));
					v81 = and_r(v76, v80);
					v82 = bic_r(v76, v80);
					v83 = any(&v81);
					if v83 {
						v86 = fla((cx.fp as u64).wrapping_add(10496), 4);
						v87 = i149d0a884fb3ddfb(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v81, a0, a1, a2);
						v88 = v87;
						v89 = bic_r(v81, v88);
						{ let i = words1(iota(0)); stj_u32(v81, bsl_r(v89, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b17;
					} else {
						break 'b17;
					}
				}
				'b22: {
					v94 = any(&v82);
					if v94 {
						'b23: {
							v96 = ceq_r(v32, splat(4u32 as u32));
							v97 = v96;
							v98 = and_r(v82, v97);
							v99 = any(&v98);
							if v99 {
								v111 = lda_u64(v28, v98);
								v115 = lda_u32(add64(v111, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v98);
								v119 = bsl_r(v98, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v115.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32)), v96);
								v122 = v119;
								break 'b23;
							} else {
								v122 = v96;
								break 'b23;
							}
						}
						'b31: {
							v123 = v122;
							v124 = and_r(v82, v123);
							v125 = bic_r(v82, v123);
							v126 = any(&v124);
							if v126 {
								'b32: {
									v128 = fla((cx.fp as u64).wrapping_add(10496), 4);
									v129 = ic433d55e0be6bf6b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v124, a0, a2, 0u32);
									v130 = ceq_r(v129, R([vdupq_n_u32(0); 1]));
									v131 = v130;
									v132 = and_r(v124, v131);
									v133 = any(&v132);
									if v133 {
										v138 = ic433d55e0be6bf6b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v132, a0, a2, 1u32);
										v140 = bsl_r(v132, ceq_r(v138, R([vdupq_n_u32(0); 1])), v130);
										v143 = v140;
										break 'b32;
									} else {
										v143 = v130;
										break 'b32;
									}
								}
								v144 = v143;
								v145 = bic_r(v124, v144);
								{ let i = words1(iota(0)); stj_u32(v124, bsl_r(v145, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b31;
							} else {
								break 'b31;
							}
						}
						v136 = any(&v125);
						if v136 {
							'b37: {
								v151 = orr_r(ceq_r(v32, splat(3u32 as u32)), v96);
								v152 = and_r(v125, v151);
								v153 = bic_r(v125, v151);
								v154 = any(&v152);
								if v154 {
									v157 = fla((cx.fp as u64).wrapping_add(10496), 4);
									v158 = ice2546e6d0f4755f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v152, a0, a2, true, splat64(0u64 as u64), splat(0u32 as u32));
									v159 = cgt_r(v158, splat(0u32 as u32));
									v160 = lda_u64(v28, v152);
									v164 = lda_u32(add64(v160, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v152);
									v168 = and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
									v171 = cne_r(and_r(v159, splat(1)), v168);
									v172 = bic_r(v152, v171);
									{ let i = words1(iota(0)); stj_u32(v152, bsl_r(v172, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b37;
								} else {
									break 'b37;
								}
							}
							v177 = any(&v153);
							if v177 {
								v179 = fla((cx.fp as u64).wrapping_add(10496), 4);
								v180 = lda_u64(v28, v153);
								v184 = lda_u32(add64(v180, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v153);
								v185 = and_r(v184, splat(255u32 as u32));
								v187 = i4d2bb6507d228133(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v153, a0, add_r(a2, splat(32u32 as u32)));
								v189 = i4d2bb6507d228133(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v153, a0, add_r(a2, splat(48u32 as u32)));
								v190 = ib3f1a1786111700a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v153, v185, v187, v189);
								v191 = v190;
								v192 = bic_r(v153, v191);
								{ let i = words1(iota(0)); stj_u32(v153, bsl_r(v192, splat(0u32 as u32), splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b22;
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
				'b28: {
					v102 = fla((cx.fp as u64).wrapping_add(10496), 4);
					v103 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(8 * r))));
					v104 = ceq_r(v103, splat(1u32 as u32));
					v107 = and_r(v104, ne64(a3, splat64(0u64 as u64)));
					v108 = and_r(v76, v107);
					v109 = any(&v108);
					if v109 {
						v198 = lda_u64(add64(a0, splat64(192u64 as u64)), v108);
						v200 = lda_u32(add64(a0, splat64(200u64 as u64)), v108);
						ia573876c3073438f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v108, v198, v200, a3, a4, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v204 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(8 * r))));
				v205 = bsl_r(v76, v204, v75);
				v67 = v205;
				break 'b11;
			} else {
				v67 = v75;
				break 'b11;
			}
		} else {
			v67 = v56;
			break 'b11;
		}
	}
	return v67;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i110d52e140c9fedb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i30fdebf0a1ebfab1(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i8e06d13d59751453(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `k0_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11369e09ba5622f4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 436u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), a3), splat(a4 as u32))));
			v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `consolidate_places_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i116384e41e70c04a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i1f67d159dd23b6f4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11797a29b364dc6f(cx: Cx) {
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
	i7cc205ecf039475d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i120beca7e8257829(cx: Cx) {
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
	i6ef73ca5aaa79228(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12ce186392c954d3(cx: Cx) {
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
	ib2f93e694ce28091(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_sampled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12eebd1f670b9aec(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13027eafe5f6fd0e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i130b638679a4fe1d(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: i32;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = i00af975da1904932(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v12);
	return v13;
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13225bfc3cf66b9b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v48: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v68: u32;
	'b3: {
		v2 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14336);
		i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, true);
		v14 = (cx.fp as u64).wrapping_add(59904);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (cx.fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v21);
		v23 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v22, v18);
		v25 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v29 = (((v23.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v20 as u64)) as *const u32).read_unaligned();
		v31 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v30);
		v32 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0u32)) {
			v48 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v41 = (((v29.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
				v43 = (((v32 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v41 > v45)) {
					v52 = v41;
					break 'b6;
				} else {
					v52 = v45;
					break 'b6;
				}
			}
			v53 = (cx.fp as u64).wrapping_add(25600);
			ifd950ddf34382993(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v11);
			v55 = (cx.fp as u64).wrapping_add(55808);
			core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 216);
			v57 = (((v53 as u64)) as *const u32).read_unaligned();
			v58 = (cx.fp as u64).wrapping_add(32512);
			ifd950ddf34382993(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v11);
			core::ptr::copy((v55 as u64) as *const u8, (v58 as u64) as *mut u8, 216);
			v62 = (((v58.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v63 = v57.wrapping_add(v62);
			core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
			v65 = (((v32 as u64)) as *const u64).read_unaligned();
			v67 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = v63.wrapping_mul(v67);
			if ((v52 > v68)) {
				v48 = v52;
				break 'b3;
			} else {
				v48 = v68;
				break 'b3;
			}
		}
	}
	return v48;
}

/// `ord_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13dbccdb8ee2a127(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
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
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v67: R<1>;
	v0 = k;
	v11 = a4.wrapping_mul(16u32);
	v13 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v11 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v11 as u32));
	v15 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v17 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
	v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(splat(a3 as u32), v13), splat(v11 as u32));
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, splat(v11 as u32)), splat(a3 as u32));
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
							v52 = clt_r(sub_r(v28, v31), splat(a4 as u32));
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, splat(a4 as u32)), v28);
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
											v78 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = i78255c12adb73262(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v71, a0, v81, v20);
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
						v91 = add_r(v31, splat(a4 as u32));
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

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13f4c3737acea2fc(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v293: u64;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v344: bool;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<2>;
	let mut v408: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v359: u64;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v364: R<1>;
	let mut v449: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v193: bool;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v376: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v489: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v497: bool;
	let mut v548: u64;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v397: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v559: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v560: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v576: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v275: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v594: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v545: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v656: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v663: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v618: R<1>;
	let mut v671: R<2>;
	let mut v673: R<2>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v681: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v696: bool;
	let mut v687: R<1>;
	let mut v688: bool;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: bool;
	let mut v805: R<1>;
	let mut v806: u32;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v639: R<1>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v711: R<2>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v720: R<1>;
	let mut v721: u32;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v810: bool;
	let mut v725: bool;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: bool;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v828: R<1>;
	let mut v743: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: bool;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: bool;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v841: R<1>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v759: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v851: R<1>;
	let mut v764: R<1>;
	let mut v766: R<1>;
	let mut v769: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v861: R<1>;
	let mut v774: R<1>;
	let mut v776: R<1>;
	let mut v779: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: bool;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v882: u32;
	let mut v800: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i4ff7864b85d0dc24(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v33, v43);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 1])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = ia821853bdae32bb1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = i01799f110b9c0336(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v59, v33, v79, v44);
						v82 = ceq_r(v78, splat(4294967295u32 as u32));
						v83 = and_r(v59, v82);
						v84 = any(&v83);
						if v84 {
							'b14: {
								v94 = cne_r(v80, splat(4294967295u32 as u32));
								v95 = and_r(v83, v94);
								v96 = bic_r(v83, v94);
								v97 = any(&v95);
								if v97 {
									v105 = ic705e34e58d4a5d1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v95, a0, a1, v80, a2, a3, a4, 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v14 as u32);
									break 'b14;
								}
							}
							v110 = bsl_r(v83, bsl_r(v96, splat(0u32 as u32), v108), splat(0u32 as u32));
							v111 = orr_r(v47, v83);
							(v100, v101) = (v111, v110);
							break 'b11;
						} else {
							(v100, v101) = (v47, splat(0u32 as u32));
							break 'b11;
						}
					}
					v102 = bic_r(v59, v100);
					v103 = any(&v102);
					if v103 {
						v113 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v102, v51), 1);
						v116 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v120 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v123 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v102, v120), 1);
						v124 = ceq_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v116, v124);
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b31: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = v124;
									v141 = bic_r(v135, v140);
									v142 = any(&v141);
									if v142 {
										v156 = fla((cx.fp as u64).wrapping_add(43264), 80);
										i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v141, a0, v123);
										v158 = fla((cx.fp as u64).wrapping_add(55296), 80);
										cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v141, 80);
										v161 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v162 = bsl_r(v141, v161, splat(0u32 as u32));
										v145 = v162;
										break 'b31;
									} else {
										v145 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v145 = splat(v14 as u32);
									break 'b31;
								}
							}
							'b43: {
								v146 = bsl_r(v136, splat(0u32 as u32), v145);
								v147 = i01799f110b9c0336(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, v33, v79, v44);
								v148 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v151 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v152 = v151;
								v153 = and_r(v130, v152);
								v154 = any(&v153);
								if v154 {
									v165 = (((v68 as u64)) as *const u32).read_unaligned();
									v172 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v175 = bsl_r(v153, splat(if ((((v172 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v151);
									v178 = v175;
									break 'b43;
								} else {
									v178 = v151;
									break 'b43;
								}
							}
							v179 = fla((cx.fp as u64).wrapping_add(12544), 368);
							v180 = fla((cx.fp as u64).wrapping_add(24320), 368);
							icc9fe00e096584f9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, a0, a1, v44, v78);
							v182 = fla((cx.fp as u64).wrapping_add(72192), 368);
							cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v130, 368);
							cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v130, 368);
							iea935e9e94cf5ffc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, splat64(a0 as u64), v179, v44, v147);
							v186 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, v179);
							(v188, v189, v190, v191, v192) = (v130, v186, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b60: {
									v193 = any(&v188);
									if v193 {
										v202 = cne_r(v189, splat(4294967295u32 as u32));
										v203 = and_r(v188, v202);
										v204 = any(&v203);
										if v204 {
											'b79: {
												v207 = and_r(v203, v134);
												v208 = any(&v207);
												if v208 {
													'b88: {
														v211 = cge_r(v189, v146);
														v212 = v211;
														v213 = bic_r(v207, v212);
														v214 = any(&v213);
														if v214 {
															v224 = i1e37859a5b497009(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v213, a0, v123, v189);
															v226 = bsl_r(v213, ceq_r(v224, R([vdupq_n_u32(0); 1])), v211);
															v229 = v226;
															break 'b88;
														} else {
															v229 = v211;
															break 'b88;
														}
													}
													v230 = bsl_r(v207, v229, v116);
													v217 = v230;
													break 'b79;
												} else {
													v217 = v116;
													break 'b79;
												}
											}
											'b97: {
												v218 = v217;
												v219 = and_r(v203, v218);
												v220 = bic_r(v203, v219);
												v221 = bic_r(v220, v190);
												v222 = any(&v221);
												if v222 {
													v232 = ic9f53b29d5289250(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v221, a0, a1, v44, v78, v189);
													v234 = ceq_r(v232, R([vdupq_n_u32(0); 1]));
													v235 = and_r(v221, v234);
													v236 = orr_r(v219, v235);
													v237 = bic_r(v221, v236);
													v238 = bic_r(v237, v190);
													v239 = any(&v238);
													if v239 {
														'b110: {
															v248 = cne_r(v147, splat(4294967295u32 as u32));
															v249 = v248;
															v250 = and_r(v238, v249);
															v251 = any(&v250);
															if v251 {
																v254 = ifc915e1ed12934a3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v250, a0, v33, v79, v44, v147, v78, v189, v178);
																v256 = bsl_r(v250, ceq_r(v254, R([vdupq_n_u32(0); 1])), v248);
																v259 = v256;
																break 'b110;
															} else {
																v259 = v248;
																break 'b110;
															}
														}
														v260 = v259;
														v261 = and_r(v238, v260);
														v262 = orr_r(v236, v261);
														v263 = bic_r(v238, v262);
														v264 = bic_r(v263, v190);
														v265 = any(&v264);
														if v265 {
															v267 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v264, a0, a1, v189, splat((1i64 as i32) as u32), a3, a4, v191);
															v268 = bsl_r(v264, v267, v191);
															if a2 {
																v271 = bsl_r(v264, v267, v192);
																v272 = orr_r(v190, v264);
																(v242, v243, v244) = (v272, v268, v271);
																break 'b97;
															} else {
																(v242, v243, v244) = (v190, v268, v192);
																break 'b97;
															}
														} else {
															(v242, v243, v244) = (v190, v191, v192);
															break 'b97;
														}
													} else {
														(v242, v243, v244) = (v190, v191, v192);
														break 'b97;
													}
												} else {
													(v242, v243, v244) = (v190, v191, v192);
													break 'b97;
												}
											}
											v245 = bic_r(v203, v242);
											v246 = any(&v245);
											if v246 {
												v275 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v245, v179);
												(v188, v189, v190, v191, v192) = (v245, v275, v242, v243, v244);
												continue 'l47;
											} else {
												(v195, v196, v197) = (v242, v243, v244);
												break 'b60;
											}
										} else {
											(v195, v196, v197) = (v190, v191, v192);
											break 'b60;
										}
									} else {
										(v195, v196, v197) = (v190, v191, v192);
										break 'b60;
									}
								}
								v198 = bic_r(v130, v195);
								v199 = any(&v198);
								if v199 {
									'b91: {
										v279 = cne_r(v147, splat(4294967295u32 as u32));
										v280 = and_r(v198, v279);
										v281 = bic_r(v198, v279);
										v282 = any(&v280);
										if v282 {
											v285 = id700fac0d11e2080(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v280, a0, a1, v147, a2, a3, a4, v196);
											v288 = v285;
											break 'b91;
										} else {
											v288 = splat(v14 as u32);
											break 'b91;
										}
									}
									v290 = bsl_r(v198, bsl_r(v281, v196, v288), v197);
									v291 = orr_r(v195, v198);
									(v87, v88, v89) = (v291, v290, v196);
									break 'b8;
								} else {
									(v87, v88, v89) = (v195, v197, v196);
									break 'b8;
								}
							}
						} else {
							(v87, v88, v89) = (v129, v128, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v87, v88, v89) = (v100, v101, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v87, v88, v89) = (v47, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v90 = bic_r(v48, v87);
			v91 = any(&v90);
			if v91 {
				'b23: {
					v293 = a0.wrapping_add(208u64);
					v294 = i2d0e441889a7799d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, v33, v293, v44);
					v296 = cne_r(v294, splat(4294967295u32 as u32));
					v297 = and_r(v90, v296);
					v298 = any(&v297);
					if v298 {
						v301 = fla((cx.fp as u64).wrapping_add(37376), 56);
						cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v293 as u64); 8], &v297, 56);
						v303 = fla((cx.fp as u64).wrapping_add(37384), 56);
						v304 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v309 = lda_u32(add64(v304, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v294)), R([vdupq_n_u32(0); 1]))), v297);
						v310 = if90499e9e7c45400(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v297, v293, v294);
						v312 = cge_r(v309, v310);
						v313 = and_r(v297, v312);
						v314 = bsl_r(v313, splat(0u32 as u32), v88);
						v315 = orr_r(v87, v313);
						v316 = bic_r(v297, v315);
						v317 = any(&v316);
						if v317 {
							v326 = fla((cx.fp as u64).wrapping_add(43008), 56);
							cpy(at((cx.fp as u64).wrapping_add(43008), iota(0), 56), [(v293 as u64); 8], &v316, 56);
							v328 = ld_u64(((cx.fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v329 = fla((cx.fp as u64).wrapping_add(43040), 56);
							v330 = ld_u32(((cx.fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v335 = lda_u32(add64(v328, mul64(cat_w(add_r(v330, v294), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v316);
							v336 = i0785482509883014(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v316, a0, v335);
							(v339, v340, v341, v342, v343) = (v316, v309, v315, v89, v314);
							'l26: loop {
								'b40: {
									v344 = any(&v339);
									if v344 {
										v354 = clt_r(v340, v310);
										v355 = and_r(v339, v354);
										v356 = any(&v355);
										if v356 {
											'b48: {
												v359 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v355, a0);
												if ((v359 != 0u64)) {
													{ let b = bits(&v355); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v359.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b63: {
												v367 = i4b71a452116168eb(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v355, splat64(a0 as u64), a1, v336, v340);
												v369 = ceq_r(v367, R([vdupq_n_u32(0); 1]));
												v370 = and_r(v355, v369);
												v371 = bic_r(v355, v370);
												v372 = bic_r(v371, v341);
												v373 = any(&v372);
												if v373 {
													v376 = lda_u64(add64(v336, splat64(600u64 as u64)), v372);
													v382 = lda_u32(add64(v336, add64(v376, cat_w(mul_r(splat(4u32 as u32), v340), R([vdupq_n_u32(0); 1])))), v372);
													v383 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v372, a0, a1, v340, v382, a3, a4, v342);
													v384 = bsl_r(v372, v383, v342);
													if a2 {
														v393 = bsl_r(v372, v383, v343);
														v394 = orr_r(v341, v372);
														(v387, v388, v389) = (v394, v384, v393);
														break 'b63;
													} else {
														(v387, v388, v389) = (v341, v384, v343);
														break 'b63;
													}
												} else {
													(v387, v388, v389) = (v341, v342, v343);
													break 'b63;
												}
											}
											v390 = bic_r(v355, v387);
											v391 = any(&v390);
											if v391 {
												v397 = add_r(v340, splat(1u32 as u32));
												(v339, v340, v341, v342, v343) = (v390, v397, v387, v388, v389);
												continue 'l26;
											} else {
												(v346, v347, v348) = (v387, v388, v389);
												break 'b40;
											}
										} else {
											(v346, v347, v348) = (v341, v342, v343);
											break 'b40;
										}
									} else {
										(v346, v347, v348) = (v341, v342, v343);
										break 'b40;
									}
								}
								v349 = bic_r(v316, v346);
								v350 = bsl_r(v349, v347, v348);
								v351 = orr_r(v346, v349);
								(v320, v321, v322) = (v351, v350, v347);
								break 'b23;
							}
						} else {
							(v320, v321, v322) = (v315, v314, v89);
							break 'b23;
						}
					} else {
						(v320, v321, v322) = (v87, v88, v89);
						break 'b23;
					}
				}
				v323 = bic_r(v90, v320);
				v324 = any(&v323);
				if v324 {
					v400 = fla((cx.fp as u64).wrapping_add(37376), 56);
					cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v293 as u64); 8], &v323, 56);
					v402 = fla((cx.fp as u64).wrapping_add(37416), 56);
					v403 = ld_u32(((cx.fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v404 = cle_r(v403, splat(1u32 as u32));
					v405 = v404;
					v406 = bic_r(v323, v405);
					v407 = fla((cx.fp as u64).wrapping_add(37420), 56);
					v408 = ld_u32(((cx.fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v412 = ceq_r(orr_r(v404, ceq_r(v408, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v413 = and_r(v323, v412);
					v414 = bsl_r(v413, splat(0u32 as u32), v321);
					v415 = orr_r(v320, v413);
					v416 = bic_r(v323, v415);
					v417 = any(&v416);
					if v417 {
						'b46: {
							v420 = mul_r(splat(8u32 as u32), v44);
							v423 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v420, splat(2u32 as u32))));
							v426 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v416, v423), 1);
							v429 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v420, splat(3u32 as u32))));
							v432 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v416, v429), 1);
							v433 = ceq_r(v426, splat(4294967295u32 as u32));
							v434 = v433;
							v435 = bic_r(v416, v434);
							v436 = any(&v435);
							if v436 {
								v439 = fla((cx.fp as u64).wrapping_add(43264), 80);
								i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v435, a0, v426);
								v441 = fla((cx.fp as u64).wrapping_add(55296), 80);
								cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v435, 80);
								v444 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v445 = bsl_r(v435, v444, splat(0u32 as u32));
								v448 = v445;
								break 'b46;
							} else {
								v448 = splat(0u32 as u32);
								break 'b46;
							}
						}
						'b57: {
							v449 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v416, v51), 1);
							v453 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v449.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v454 = bic_r(v416, v453);
							v456 = bsl_r(v454, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v457 = ia9b9dc1bc445c4e9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v416, a0);
							v458 = v456;
							v459 = ib48d919dd4081409(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v416, v293, v458, v457);
							v460 = sub_r(R([vdupq_n_u32(0); 1]), v458);
							v461 = ib48d919dd4081409(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v416, v293, v460, v457);
							v463 = ceq_r(v432, splat(4294967295u32 as u32));
							v464 = and_r(v416, v463);
							v465 = any(&v464);
							if v465 {
								v469 = orr_r(v433, ceq_r(v461, R([vdupq_n_u32(0); 1])));
								v470 = and_r(v464, v469);
								v471 = bsl_r(v470, splat(0u32 as u32), v414);
								v472 = orr_r(v415, v470);
								v473 = bic_r(v464, v472);
								v474 = any(&v473);
								if v474 {
									v483 = fla((cx.fp as u64).wrapping_add(12800), 368);
									v484 = fla((cx.fp as u64).wrapping_add(24576), 368);
									i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v473, a0, v426);
									v486 = fla((cx.fp as u64).wrapping_add(55296), 368);
									cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v473, 368);
									cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v473, 368);
									v489 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v473, v483);
									(v492, v493, v494, v495, v496) = (v473, v489, v472, v322, v471);
									'l64: loop {
										'b84: {
											v497 = any(&v492);
											if v497 {
												v507 = cne_r(v493, splat(4294967295u32 as u32));
												v508 = and_r(v492, v507);
												v509 = any(&v508);
												if v509 {
													'b98: {
														v512 = ic9f53b29d5289250(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v508, a0, a1, v44, v426, v493);
														v513 = ceq_r(v512, R([vdupq_n_u32(0); 1]));
														v514 = v513;
														v515 = bic_r(v508, v514);
														v516 = any(&v515);
														if v516 {
															v519 = id203c338ae7aebf9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v515, a0, a1, v44, v493, (-1i64 as i32));
															v521 = bsl_r(v515, ceq_r(v519, R([vdupq_n_u32(0); 1])), v513);
															v524 = v521;
															break 'b98;
														} else {
															v524 = v513;
															break 'b98;
														}
													}
													'b113: {
														v525 = v524;
														v526 = and_r(v508, v525);
														v527 = bic_r(v508, v526);
														v528 = bic_r(v527, v494);
														v529 = any(&v528);
														if v529 {
															v531 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v528, a0, a1, v493, v460, a3, a4, v495);
															v532 = bsl_r(v528, v531, v495);
															if a2 {
																v541 = bsl_r(v528, v531, v496);
																v542 = orr_r(v494, v528);
																(v535, v536, v537) = (v542, v532, v541);
																break 'b113;
															} else {
																(v535, v536, v537) = (v494, v532, v496);
																break 'b113;
															}
														} else {
															(v535, v536, v537) = (v494, v495, v496);
															break 'b113;
														}
													}
													v538 = bic_r(v508, v535);
													v539 = any(&v538);
													if v539 {
														v545 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v538, v483);
														(v492, v493, v494, v495, v496) = (v538, v545, v535, v536, v537);
														continue 'l64;
													} else {
														(v499, v500, v501) = (v535, v536, v537);
														break 'b84;
													}
												} else {
													(v499, v500, v501) = (v494, v495, v496);
													break 'b84;
												}
											} else {
												(v499, v500, v501) = (v494, v495, v496);
												break 'b84;
											}
										}
										v502 = bic_r(v473, v499);
										v503 = bsl_r(v502, v500, v501);
										v504 = orr_r(v499, v502);
										(v477, v478, v479) = (v504, v500, v503);
										break 'b57;
									}
								} else {
									(v477, v478, v479) = (v472, v322, v471);
									break 'b57;
								}
							} else {
								(v477, v478, v479) = (v415, v322, v414);
								break 'b57;
							}
						}
						v480 = bic_r(v416, v477);
						v481 = any(&v480);
						if v481 {
							'b87: {
								v548 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v480, a0);
								v549 = v459;
								v550 = and_r(v480, v549);
								v551 = bic_r(v480, v549);
								v552 = any(&v550);
								if v552 {
									v555 = bic_r(v550, v463);
									v556 = any(&v555);
									if v556 {
										v562 = fla((cx.fp as u64).wrapping_add(43264), 80);
										i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v555, a0, v432);
										v564 = fla((cx.fp as u64).wrapping_add(55296), 80);
										cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v555, 80);
										v567 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v568 = bsl_r(v555, v567, splat(0u32 as u32));
										v559 = v568;
										break 'b87;
									} else {
										v559 = splat(0u32 as u32);
										break 'b87;
									}
								} else {
									v559 = splat(v14 as u32);
									break 'b87;
								}
							}
							v560 = bsl_r(v551, v448, v559);
							(v571, v572, v573, v574, v575) = (v480, v448, v477, v478, v479);
							'l94: loop {
								'b109: {
									v576 = any(&v571);
									if v576 {
										v585 = clt_r(v572, v560);
										v586 = and_r(v571, v585);
										v587 = any(&v586);
										if v587 {
											'b122: {
												if ((v548 != 0u64)) {
													{ let b = bits(&v586); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b122;
												} else {
													break 'b122;
												}
											}
											'b130: {
												v597 = i1e37859a5b497009(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v586, a0, v432, v572);
												v598 = ceq_r(v597, R([vdupq_n_u32(0); 1]));
												v599 = v598;
												v600 = bic_r(v586, v599);
												v601 = any(&v600);
												if v601 {
													v603 = ic9f53b29d5289250(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v600, a0, a1, v44, v432, v572);
													v605 = bsl_r(v600, ceq_r(v603, R([vdupq_n_u32(0); 1])), v598);
													v608 = v605;
													break 'b130;
												} else {
													v608 = v598;
													break 'b130;
												}
											}
											'b138: {
												v609 = v608;
												v610 = bic_r(v586, v609);
												v611 = any(&v610);
												if v611 {
													v613 = id203c338ae7aebf9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v610, a0, a1, v44, v572, (1i64 as i32));
													v615 = bsl_r(v610, ceq_r(v613, R([vdupq_n_u32(0); 1])), v608);
													v618 = v615;
													break 'b138;
												} else {
													v618 = v608;
													break 'b138;
												}
											}
											'b147: {
												v619 = v618;
												v620 = and_r(v586, v619);
												v621 = bic_r(v586, v620);
												v622 = bic_r(v621, v573);
												v623 = any(&v622);
												if v623 {
													v625 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v622, a0, a1, v572, v458, a3, a4, v574);
													v626 = bsl_r(v622, v625, v574);
													if a2 {
														v635 = bsl_r(v622, v625, v575);
														v636 = orr_r(v573, v622);
														(v629, v630, v631) = (v636, v626, v635);
														break 'b147;
													} else {
														(v629, v630, v631) = (v573, v626, v575);
														break 'b147;
													}
												} else {
													(v629, v630, v631) = (v573, v574, v575);
													break 'b147;
												}
											}
											v632 = bic_r(v586, v629);
											v633 = any(&v632);
											if v633 {
												v639 = add_r(v572, splat(1u32 as u32));
												(v571, v572, v573, v574, v575) = (v632, v639, v629, v630, v631);
												continue 'l94;
											} else {
												(v578, v579, v580) = (v629, v630, v631);
												break 'b109;
											}
										} else {
											(v578, v579, v580) = (v573, v574, v575);
											break 'b109;
										}
									} else {
										(v578, v579, v580) = (v573, v574, v575);
										break 'b109;
									}
								}
								v581 = bic_r(v480, v578);
								v582 = any(&v581);
								if v582 {
									v644 = orr_r(v433, ceq_r(v461, R([vdupq_n_u32(0); 1])));
									v645 = and_r(v581, v644);
									v646 = bsl_r(v645, v579, v580);
									v647 = orr_r(v578, v645);
									v648 = bic_r(v581, v647);
									v649 = any(&v648);
									if v649 {
										(v654, v655) = (v648, v432);
										'l129: loop {
											'b137: {
												v656 = any(&v654);
												if v656 {
													v663 = cne_r(v655, splat(4294967295u32 as u32));
													v666 = and_r(v663, cne_r(v655, v426));
													v667 = and_r(v654, v666);
													v668 = any(&v667);
													if v668 {
														v671 = fla((cx.fp as u64).wrapping_add(13312), 80);
														i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v667, a0, v655);
														v673 = fla((cx.fp as u64).wrapping_add(46080), 80);
														cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v667, 80);
														v676 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v677 = bsl_r(v667, v676, v655);
														v678 = bic_r(v667, v647);
														(v654, v655) = (v678, v677);
														continue 'l129;
													} else {
														break 'b137;
													}
												} else {
													break 'b137;
												}
											}
											'b144: {
												v659 = ceq_r(v655, v426);
												v660 = and_r(v648, v659);
												v661 = any(&v660);
												if v661 {
													v681 = bsl_r(v660, v432, v655);
													(v690, v691, v692, v693, v694, v695) = (v660, v681, splat(v14 as u32), v647, v579, v646);
													'l143: loop {
														'b156: {
															v696 = any(&v690);
															if v696 {
																v703 = cne_r(v691, v426);
																v704 = and_r(v690, v703);
																v705 = any(&v704);
																if v705 {
																	v708 = fla((cx.fp as u64).wrapping_add(13312), 80);
																	v709 = fla((cx.fp as u64).wrapping_add(15872), 80);
																	i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v704, a0, v691);
																	v711 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v704, 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v704, 80);
																	v715 = ld_u32(((cx.fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v716 = bsl_r(v704, v715, v692);
																	v717 = i32c571bda306fdb9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v704, v708);
																	(v720, v721, v722, v723, v724) = (v704, 0u32, v693, v694, v695);
																	'l158: loop {
																		'b168: {
																			v725 = any(&v720);
																			if v725 {
																				v734 = clt_r(splat(v721 as u32), v717);
																				v735 = and_r(v720, v734);
																				v736 = any(&v735);
																				if v736 {
																					'b174: {
																						if ((v548 != 0u64)) {
																							{ let b = bits(&v735); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																							break 'b174;
																						} else {
																							break 'b174;
																						}
																					}
																					'b180: {
																						v746 = i34b8ecb3e1c06378(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v735, splat64(a0 as u64), v708, splat(v721 as u32));
																						v747 = ceq_r(v746, splat(4294967295u32 as u32));
																						v749 = orr_r(v747, cge_r(v746, v448));
																						v750 = v749;
																						v751 = bic_r(v735, v750);
																						v752 = any(&v751);
																						if v752 {
																							v754 = i1e37859a5b497009(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v751, a0, v716, v746);
																							v756 = bsl_r(v751, ceq_r(v754, R([vdupq_n_u32(0); 1])), v749);
																							v759 = v756;
																							break 'b180;
																						} else {
																							v759 = v749;
																							break 'b180;
																						}
																					}
																					'b186: {
																						v760 = v759;
																						v761 = bic_r(v735, v760);
																						v762 = any(&v761);
																						if v762 {
																							v764 = ic9f53b29d5289250(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v761, a0, a1, v44, v426, v746);
																							v766 = bsl_r(v761, ceq_r(v764, R([vdupq_n_u32(0); 1])), v759);
																							v769 = v766;
																							break 'b186;
																						} else {
																							v769 = v759;
																							break 'b186;
																						}
																					}
																					'b192: {
																						v770 = v769;
																						v771 = bic_r(v735, v770);
																						v772 = any(&v771);
																						if v772 {
																							v774 = id203c338ae7aebf9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v771, a0, a1, v44, v746, (-1i64 as i32));
																							v776 = bsl_r(v771, ceq_r(v774, R([vdupq_n_u32(0); 1])), v769);
																							v779 = v776;
																							break 'b192;
																						} else {
																							v779 = v769;
																							break 'b192;
																						}
																					}
																					'b202: {
																						v780 = v779;
																						v781 = and_r(v735, v780);
																						v782 = bic_r(v735, v781);
																						v783 = bic_r(v782, v722);
																						v784 = any(&v783);
																						if v784 {
																							v786 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v783, a0, a1, v746, v460, a3, a4, v723);
																							v787 = bsl_r(v783, v786, v723);
																							if a2 {
																								v796 = bsl_r(v783, v786, v724);
																								v797 = orr_r(v722, v783);
																								(v790, v791, v792) = (v797, v787, v796);
																								break 'b202;
																							} else {
																								(v790, v791, v792) = (v722, v787, v724);
																								break 'b202;
																							}
																						} else {
																							(v790, v791, v792) = (v722, v723, v724);
																							break 'b202;
																						}
																					}
																					v793 = bic_r(v735, v790);
																					v794 = any(&v793);
																					if v794 {
																						v800 = v721.wrapping_add(1u32);
																						(v720, v721, v722, v723, v724) = (v793, v800, v790, v791, v792);
																						continue 'l158;
																					} else {
																						(v727, v728, v729) = (v790, v791, v792);
																						break 'b168;
																					}
																				} else {
																					(v727, v728, v729) = (v722, v723, v724);
																					break 'b168;
																				}
																			} else {
																				(v727, v728, v729) = (v722, v723, v724);
																				break 'b168;
																			}
																		}
																		v730 = bic_r(v704, v727);
																		v731 = bsl_r(v730, v716, v691);
																		(v690, v691, v692, v693, v694, v695) = (v730, v731, v716, v727, v728, v729);
																		continue 'l143;
																	}
																} else {
																	break 'b156;
																}
															} else {
																break 'b156;
															}
														}
														v698 = bic_r(v660, v693);
														v699 = bsl_r(v698, v694, v695);
														v700 = orr_r(v693, v698);
														(v684, v685, v686) = (v700, v694, v699);
														break 'b144;
													}
												} else {
													(v684, v685, v686) = (v647, v579, v646);
													break 'b144;
												}
											}
											v687 = bic_r(v648, v684);
											v688 = any(&v687);
											if v688 {
												(v805, v806, v807, v808, v809) = (v687, 0u32, v684, v685, v686);
												'l157: loop {
													'b165: {
														v810 = any(&v805);
														if v810 {
															v819 = clt_r(splat(v806 as u32), v448);
															v820 = and_r(v805, v819);
															v821 = any(&v820);
															if v821 {
																'b173: {
																	if ((v548 != 0u64)) {
																		{ let b = bits(&v820); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																		break 'b173;
																	} else {
																		break 'b173;
																	}
																}
																'b179: {
																	v831 = idfeaa0a670a216e3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v820, a0, v426, v806);
																	v832 = ceq_r(v831, R([vdupq_n_u32(0); 1]));
																	v833 = v832;
																	v834 = bic_r(v820, v833);
																	v835 = any(&v834);
																	if v835 {
																		v837 = idfeaa0a670a216e3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v834, a0, v432, v806);
																		v838 = bsl_r(v834, v837, v832);
																		v841 = v838;
																		break 'b179;
																	} else {
																		v841 = v832;
																		break 'b179;
																	}
																}
																'b185: {
																	v842 = v841;
																	v843 = bic_r(v820, v842);
																	v844 = any(&v843);
																	if v844 {
																		v846 = idcd55438d435ad0f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v843, a0, a1, v44, v426, v806);
																		v848 = bsl_r(v843, ceq_r(v846, R([vdupq_n_u32(0); 1])), v841);
																		v851 = v848;
																		break 'b185;
																	} else {
																		v851 = v841;
																		break 'b185;
																	}
																}
																'b191: {
																	v852 = v851;
																	v853 = bic_r(v820, v852);
																	v854 = any(&v853);
																	if v854 {
																		v856 = ic97299fa989546ed(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v853, a0, a1, v44, v806, (-1i64 as i32));
																		v858 = bsl_r(v853, ceq_r(v856, R([vdupq_n_u32(0); 1])), v851);
																		v861 = v858;
																		break 'b191;
																	} else {
																		v861 = v851;
																		break 'b191;
																	}
																}
																'b199: {
																	v862 = v861;
																	v863 = and_r(v820, v862);
																	v864 = bic_r(v820, v863);
																	v865 = bic_r(v864, v807);
																	v866 = any(&v865);
																	if v866 {
																		v868 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v865, a0, a1, splat(v806 as u32), v460, a3, a4, v808);
																		v869 = bsl_r(v865, v868, v808);
																		if a2 {
																			v878 = bsl_r(v865, v868, v809);
																			v879 = orr_r(v807, v865);
																			(v872, v873, v874) = (v879, v869, v878);
																			break 'b199;
																		} else {
																			(v872, v873, v874) = (v807, v869, v809);
																			break 'b199;
																		}
																	} else {
																		(v872, v873, v874) = (v807, v808, v809);
																		break 'b199;
																	}
																}
																v875 = bic_r(v820, v872);
																v876 = any(&v875);
																if v876 {
																	v882 = v806.wrapping_add(1u32);
																	(v805, v806, v807, v808, v809) = (v875, v882, v872, v873, v874);
																	continue 'l157;
																} else {
																	(v812, v813, v814) = (v872, v873, v874);
																	break 'b165;
																}
															} else {
																(v812, v813, v814) = (v807, v808, v809);
																break 'b165;
															}
														} else {
															(v812, v813, v814) = (v807, v808, v809);
															break 'b165;
														}
													}
													v815 = bic_r(v687, v812);
													v816 = bsl_r(v815, v813, v814);
													v63 = v816;
													break 'b5;
												}
											} else {
												v63 = v686;
												break 'b5;
											}
										}
									} else {
										v63 = v646;
										break 'b5;
									}
								} else {
									v63 = v580;
									break 'b5;
								}
							}
						} else {
							v63 = v479;
							break 'b5;
						}
					} else {
						v63 = v414;
						break 'b5;
					}
				} else {
					v63 = v321;
					break 'b5;
				}
			} else {
				v63 = v88;
				break 'b5;
			}
		} else {
			v63 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v63;
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14284b02300658c8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v41: u32;
	let mut v35: u32;
	let mut v37: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v69: u32;
	let mut v51: bool;
	let mut v65: u64;
	let mut v66: u32;
	'b4: {
		v1 = k;
		v16 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = v16.wrapping_add(8u32.wrapping_mul(a3));
		v19 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v18, 0u32, 4u32);
		v20 = (v19 as u32);
		v21 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v18, 4u32, 4u32);
		v22 = (v21 as u32);
		v24 = 4u32.wrapping_mul(a4.checked_div(1024u32).unwrap_or(0));
		v25 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, v24, 4u32);
		v26 = (v25 as u32);
		v28 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, v24.wrapping_add(4u32), 4u32);
		v29 = (v28 as u32);
		if ((v26 < v29)) {
			(v32, v33) = (v26, v29);
			'l3: loop {
				'b9: {
					v35 = v32.wrapping_add(v33).wrapping_shr(1u32 as u32);
					v37 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, 8u32.wrapping_mul(v35), 4u32);
					if ((((v37 as u32)) < a4)) {
						v46 = v35.wrapping_add(1u32);
						(v49, v50) = (v46, v33);
						break 'b9;
					} else {
						(v49, v50) = (v32, v35);
						break 'b9;
					}
				}
				v51 = any(&v1);
				if v51 {
					if ((v49 < v50)) {
						(v32, v33) = (v49, v50);
						continue 'l3;
					} else {
						v41 = v49;
						break 'b4;
					}
				} else {
					v41 = v49;
					break 'b4;
				}
			}
		} else {
			v41 = v26;
			break 'b4;
		}
	}
	'b12: {
		if ((v41 < v29)) {
			v58 = 8u32.wrapping_mul(v41);
			v59 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v58, 4u32);
			if ((((v59 as u32)) == a4)) {
				v65 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v58.wrapping_add(4u32), 4u32);
				v66 = (v65 as u32);
				v69 = v66;
				break 'b12;
			} else {
				v69 = 0u32;
				break 'b12;
			}
		} else {
			v69 = 0u32;
			break 'b12;
		}
	}
	return v69;
}

