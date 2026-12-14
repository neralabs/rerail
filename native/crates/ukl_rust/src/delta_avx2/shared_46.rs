//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83fa7fd8daccd3cb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v64: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v65: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(180u64 as u64));
			v21 = lda_u32(v20, v1);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v1, v23);
			v25 = bic_r(v1, v24);
			v26 = any(&v25);
			if v26 {
				'b8: {
					v32 = fla((fp as u64).wrapping_add(8960), 384);
					v33 = lda_u32(v20, v25);
					v34 = fla((fp as u64).wrapping_add(21248), 384);
					v35 = (l64(a0)[first(&v25) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v25, v37);
					v39 = any(&v38);
					if v39 {
						v42 = (words1(v33)[first(&v25) & 7] as u32);
						v43 = (fp as u64).wrapping_add(21248);
						v44 = (fp as u64).wrapping_add(66560);
						i5169fd7bdedc3cd5(cx, fp.wrapping_add(34816), v25, a0, v42, 0u32, a1, 1u32, a2, v43.wrapping_sub(v44));
						break 'b8;
					} else {
						v48 = (words1(v33)[first(&v25) & 7] as u32);
						v49 = (fp as u64).wrapping_add(21248);
						v50 = (fp as u64).wrapping_add(66560);
						i5141742507aeb56d(cx, fp.wrapping_add(34816), v25, v35, v48, 0u32, a1, 1u32, a2, v49.wrapping_sub(v50));
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(21248), &v25, 384);
				v55 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(34816), v25, v32);
				(v57, v58, v59, v60, v61) = (v25, v55, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				'l9: loop {
					'b14: {
						v62 = any(&v57);
						if v62 {
							v68 = cne_r(v58, splat(4294967295u32 as u32));
							v69 = and_r(v57, v68);
							v70 = any(&v69);
							if v70 {
								'b17: {
									v73 = lda_u32(v20, v69);
									v74 = i2a8758219f01828e(cx, fp.wrapping_add(34816), v69, a0, v73, v58, splat(2u32 as u32));
									v75 = lda_u32(v20, v69);
									v76 = i2a8758219f01828e(cx, fp.wrapping_add(34816), v69, a0, v75, v58, splat(3u32 as u32));
									v77 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
									v78 = v77;
									v79 = and_r(v69, v78);
									v80 = any(&v79);
									if v80 {
										v83 = lt64s(a4, v74);
										v84 = eq64(a4, v74);
										v89 = bsl_r(v79, ceq_r(orr_r(v83, and_r(v84, lt64s(a5, v76))), R([vdupq_n_u32(0); 1])), v77);
										v92 = v89;
										break 'b17;
									} else {
										v92 = v77;
										break 'b17;
									}
								}
								'b22: {
									v93 = v92;
									v94 = and_r(v69, v93);
									v95 = bic_r(v69, v94);
									v96 = bic_r(v95, v24);
									v97 = any(&v96);
									if v97 {
										'b23: {
											v99 = ceq_r(v59, splat(4294967295u32 as u32));
											v100 = v99;
											v101 = bic_r(v96, v100);
											v102 = any(&v101);
											if v102 {
												v111 = lt64s(v74, v60);
												v112 = eq64(v74, v60);
												v116 = bsl_r(v101, orr_r(v111, and_r(v112, lt64s(v76, v61))), v99);
												v119 = v116;
												break 'b23;
											} else {
												v119 = v99;
												break 'b23;
											}
										}
										v120 = v119;
										v121 = and_r(v96, v120);
										v122 = bsl_r(v121, v58, v59);
										v123 = bsl_w(v121, v74, v60);
										v124 = bsl_w(v121, v76, v61);
										(v105, v106, v107) = (v122, v123, v124);
										break 'b22;
									} else {
										(v105, v106, v107) = (v59, v60, v61);
										break 'b22;
									}
								}
								v108 = bic_r(v69, v24);
								v109 = any(&v108);
								if v109 {
									v126 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(34816), v108, v32);
									(v57, v58, v59, v60, v61) = (v108, v126, v105, v106, v107);
									continue 'l9;
								} else {
									v64 = v105;
									break 'b14;
								}
							} else {
								v64 = v59;
								break 'b14;
							}
						} else {
							v64 = v59;
							break 'b14;
						}
					}
					v65 = bsl_r(v25, v64, splat(4294967295u32 as u32));
					v30 = v65;
					break 'b5;
				}
			} else {
				v30 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i5c6a6ec2b2b05d1a(cx, fp.wrapping_add(0), v1, v14, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84487eb2eafbb210(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v38: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	'b3: {
		v0 = k;
		v15 = 0u32;
		v20 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v20 > 15u32)) {
			v25 = 15u32;
			break 'b3;
		} else {
			v25 = v20;
			break 'b3;
		}
	}
	'b7: {
		v29 = i3e31df5fbb8a8c8a(cx, fp.wrapping_add(5120), v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v25)) as u32), a4), 1u32);
		v30 = lo::<1, 2>(v29);
		v32 = cne_r(v30, splat(255u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42) = (v33, v33, splat(v15 as u32));
			'l6: loop {
				v43 = any(&v40);
				if v43 {
					v45 = iota(cx.lid0 % 32);
					v46 = (words1(v45)[first(&v40) & 7] as u32);
					v48 = ceq_r(v45, splat(v46 as u32));
					v49 = and_r(v40, v48);
					v50 = (words1(a7)[first(&v49) & 7] as u32);
					v51 = i29128facd1e65433(cx, fp.wrapping_add(3072), v49, a0, a1, a2, a6, v50);
					v52 = bsl_r(v49, splat(v51 as u32), v42);
					v53 = bic_r(v40, v49);
					(v40, v41, v42) = (v53, v49, v52);
					continue 'l6;
				} else {
					v55 = bsl_r(v33, v42, v30);
					v38 = v55;
					break 'b7;
				}
			}
		} else {
			v38 = v30;
			break 'b7;
		}
	}
	return v38;
}

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84aa327e62b9aa06(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64) {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v7 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v9 = lda_u64(a0, v1);
	stj_u64(v1, v9, |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v11 = fla((fp as u64).wrapping_add(520), 24);
	v12 = add64(a0, splat64(8u64 as u64));
	v13 = lda_u64(v12, v1);
	v14 = add64(a0, splat64(40u64 as u64));
	v15 = lda_u64(v12, v1);
	v16 = if3c31d24ec2063fc(cx, fp.wrapping_add(2560), v1, v13, v14, v15, a1);
	stj_u32(v1, v16, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(524), 24);
	v19 = lda_u64(v12, v1);
	v20 = lda_u64(v12, v1);
	v21 = i03b4d0e47128b254(cx, fp.wrapping_add(2560), v1, v19, v14, v20, a1);
	stj_u32(v1, v21, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `xt_full`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84b7655b7b6e0ff2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u32, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u64) {
	let mut v0: R<1>;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	v0 = k;
	v26 = (fp as u64).wrapping_add(9728);
	core::ptr::copy((a0 as u64) as *const u8, (v26 as u64) as *mut u8, 176);
	v28 = v26.wrapping_add(200u64);
	core::ptr::copy((a4 as u64) as *const u8, (v28 as u64) as *mut u8, 56);
	v30 = fla((fp as u64).wrapping_add(19456), 296);
	v31 = add64(splat64(a11 as u64), v30);
	v32 = add64(v31, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(0u64), iota(0), 296), [(v26.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(200u64), iota(0), 296), [(v28 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a5 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(256u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a6 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(260u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a7 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a8 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(268u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a9 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a10 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(276u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	return ;
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84c0f9f47288a317(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v11 as u32), a2);
	v16 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v9 as u64))) as *const u32, v12.0[r], v0.0[r]) }]);
	v17 = i6c2029adf23c09f0(cx, fp.wrapping_add(16896), v0, a0, v16);
	v19 = ie0d6af2f688b4a7e(cx, fp.wrapping_add(8704), v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84ce7911960dc407(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64) {
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	'b3: {
		v16 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v39 = i1a9b9e697edaab4d(cx, fp.wrapping_add(11264), v16, a0, a1);
		v40 = i7078b09201ec8cd3(cx, fp.wrapping_add(11264), v16, a0);
		v42 = lda_u32(add64(v39, splat64(328u64 as u64)), v16);
		v44 = ceq_r(v42, splat(810440018u32 as u32));
		v45 = and_r(v16, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u32(add64(v39, splat64(64u64 as u64)), v45);
			v50 = ceq_r(v49, splat(809911634u32 as u32));
			v51 = v50;
			v52 = and_r(v45, v51);
			v54 = lda_u32(add64(v39, splat64(68u64 as u64)), v52);
			v57 = and_r(v50, cgt_r(v54, splat(0u32 as u32)));
			v58 = and_r(v45, v57);
			v59 = bic_r(v45, v57);
			v61 = lda_u32(add64(v39, splat64(72u64 as u64)), v58);
			v62 = bsl_r(v59, splat(4294967295u32 as u32), v61);
			v63 = i466e2f97d03b610c(cx, fp.wrapping_add(11264), v45, a0, v62);
			v65 = lda_u32(add64(v39, splat64(336u64 as u64)), v45);
			v67 = lda_u32(add64(v39, splat64(332u64 as u64)), v45);
			v69 = clt_r(v65, v67);
			v70 = bic_r(v45, v69);
			v72 = add_r(v63, bsl_r(v70, v67, v65));
			v73 = add64(v39, splat64(344u64 as u64));
			v74 = lda_u32(v73, v45);
			v76 = lda_u32(add64(v39, splat64(348u64 as u64)), v45);
			v77 = add64(v73, splat64(48u64 as u64));
			v78 = fla((fp as u64).wrapping_add(8704), 80);
			v79 = add64(splat64(a2 as u64), v78);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v77, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v63, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v72, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v74, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v45, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v40, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v108 = v45;
			break 'b3;
		} else {
			v108 = v20;
			break 'b3;
		}
	}
	v109 = bic_r(v16, v108);
	v110 = any(&v109);
	if v110 {
		v113 = lda_u64(add64(v39, splat64(336u64 as u64)), v109);
		v115 = add64(v39, v113);
		v117 = lda_u64(add64(v39, splat64(344u64 as u64)), v109);
		v119 = add64(v39, v117);
		v121 = lda_u64(add64(v39, splat64(352u64 as u64)), v109);
		v123 = add64(v39, v121);
		v125 = lda_u32(add64(v115, splat64(8u64 as u64)), v109);
		v127 = lda_u32(add64(v39, splat64(444u64 as u64)), v109);
		v128 = cne_r(v127, splat(0u32 as u32));
		v129 = v128;
		v130 = and_r(v109, v129);
		v131 = add64(v39, splat64(392u64 as u64));
		v132 = lda_u64(v131, v130);
		v135 = and_r(v128, ne64(v132, splat64(0u64 as u64)));
		v136 = and_r(v109, v135);
		v137 = bic_r(v109, v135);
		v138 = lda_u64(v131, v136);
		v141 = bsl_w(v137, splat64(0u64 as u64), add64(v39, v138));
		v142 = i7acbdd3063e0bc19(cx, fp.wrapping_add(11264), v109, v39);
		v144 = lda_u32(add64(v115, splat64(4u64 as u64)), v109);
		v147 = cne_r(and_r(v144, splat(64u32 as u32)), splat(0u32 as u32));
		v148 = and_r(v109, v147);
		v149 = bic_r(v109, v147);
		v151 = lda_u32(add64(v115, splat64(208u64 as u64)), v148);
		v152 = bsl_r(v149, splat(4294967295u32 as u32), v151);
		v153 = add64(v39, splat64(432u64 as u64));
		v154 = lda_u32(v153, v109);
		v156 = lda_u32(add64(v39, splat64(436u64 as u64)), v109);
		v157 = add64(v153, splat64(48u64 as u64));
		v158 = fla((fp as u64).wrapping_add(8704), 80);
		v159 = add64(splat64(a2 as u64), v158);
		stj_u64(v109, v115, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v119, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v157, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v141, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v127, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v142, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v156, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v109, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v40, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8517d85b8443fdc1(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v18: R<1>;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v188: R<2>;
	let mut v189: u64;
	let mut v192: u32;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: R<1>;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v250: bool;
	let mut v263: R<1>;
	let mut v265: u32;
	let mut v267: u32;
	let mut v269: u32;
	let mut v270: u32;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v276: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v343: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<2>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v352: u32;
	let mut v353: u64;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v350: bool;
	let mut v311: u32;
	let mut v315: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v392: u32;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v382: u32;
	let mut v386: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v424: u32;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v444: u64;
	let mut v446: R<1>;
	let mut v449: R<1>;
	let mut v451: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v469: R<1>;
	let mut v475: R<1>;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v483: R<2>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v489: R<1>;
	let mut v491: u32;
	let mut v495: R<1>;
	v18 = k;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (fp as u64).wrapping_add(7936);
	v74 = (fp as u64).wrapping_add(46592);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(29696), v18, v73.wrapping_sub(v74));
	v77 = fla((fp as u64).wrapping_add(7936), 176);
	v78 = (l64(v77)[first(&v18) & 7] as u64);
	core::ptr::copy((v78 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v80 = i1589d6829c219f01(cx, fp.wrapping_add(29696), v18, a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v84 = i31c96e1c255d59d3(cx, fp.wrapping_add(29696), v18, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v71) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v100 = v99.wrapping_add(360u64);
			v101 = (((v100 as u64)) as *const u32).read_unaligned();
			v102 = (v101 != 0u32);
			if v102 {
				v109 = v102;
				break 'b5;
			} else {
				v106 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v107 = (v106 != 0u32);
				v109 = v107;
				break 'b5;
			}
		}
		if v109 {
			return ;
		} else {
			v114 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(8u32) as u32), a28);
			v119 = (((v98.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v114, splat(v119 as u32));
			v122 = and_r(v18, v121);
			v123 = bic_r(v18, v122);
			v124 = any(&v123);
			if v124 {
				v127 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v128 = i3da52405010071fc(cx, fp.wrapping_add(29696), v123, v73, v127);
				v130 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v131 = i3da52405010071fc(cx, fp.wrapping_add(29696), v123, v73, v130);
				v133 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v134 = i3da52405010071fc(cx, fp.wrapping_add(29696), v123, v73, v133);
				v136 = (((v88.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v137 = i3da52405010071fc(cx, fp.wrapping_add(29696), v123, v73, v136);
				v139 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v140 = i3da52405010071fc(cx, fp.wrapping_add(29696), v123, v73, v139);
				v142 = (((v88.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v143 = i3da52405010071fc(cx, fp.wrapping_add(29696), v123, v73, v142);
				v144 = v140.wrapping_add(324u64);
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v149 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v145 as u32), v114), splat(3u32 as u32))));
				v152 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v123, v149), 1);
				v154 = cne_r(v152, splat(1610612737u32 as u32));
				v155 = and_r(v123, v154);
				v156 = orr_r(v122, v155);
				v157 = bic_r(v123, v156);
				v158 = any(&v157);
				if v158 {
					'b16: {
						v161 = (((v91 as u64)) as *const u32).read_unaligned();
						v163 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v164 = (((v144 as u64)) as *const u32).read_unaligned();
						v168 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v164 as u32), v114), splat(0u32 as u32))));
						v171 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v157, v168), 1);
						v172 = i628f59762b6af472(cx, fp.wrapping_add(29696), v157, v128, v171, v161);
						v173 = id96d42b3ec16b207(cx, fp.wrapping_add(29696), v157, v128, v137, v140, v114, v161);
						v174 = i93d4d20bceb9fc92(cx, fp.wrapping_add(29696), v157, v128, v137, v140, v114, v161, v163);
						v175 = v88.wrapping_add(56u64);
						v176 = (((v175 as u64)) as *const u32).read_unaligned();
						v177 = i3da52405010071fc(cx, fp.wrapping_add(29696), v157, v73, v176);
						v179 = (((v88.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v180 = i3da52405010071fc(cx, fp.wrapping_add(29696), v157, v73, v179);
						v182 = (((v88.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v183 = i3da52405010071fc(cx, fp.wrapping_add(29696), v157, v73, v182);
						v184 = (fp as u64).wrapping_add(22784);
						v185 = (fp as u64).wrapping_add(33280);
						i457f0031d8d30ec0(cx, fp.wrapping_add(29696), v157, v88, v177, v180, 5u32, v163, 2u32, v183, v184.wrapping_sub(v185));
						v188 = fla((fp as u64).wrapping_add(22784), 56);
						v189 = (l64(v188)[first(&v157) & 7] as u64);
						core::ptr::copy((v189 as u64) as *const u8, (v184 as u64) as *mut u8, 56);
						v192 = (((v184.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v193 = fla((fp as u64).wrapping_add(26368), 24);
						v194 = ied80af8b37b360d3(cx, fp.wrapping_add(29696), v157, splat64(v128 as u64), splat64(v137 as u64), splat64(v140 as u64), v114, v161, v163, v193);
						v195 = v194;
						v196 = and_r(v157, v195);
						v197 = any(&v196);
						if v197 {
							'b17: {
								v201 = (((v88.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
								v202 = i3da52405010071fc(cx, fp.wrapping_add(29696), v196, v73, v201);
								v204 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v205 = iadd6f36605e12621(cx, fp.wrapping_add(29696), v196, splat64(v73 as u64), splat64(v128 as u64), splat64(v131 as u64), splat64(v134 as u64), splat64(v137 as u64), splat64(v184 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v202 as u64), v114, v172, v174, v193, v204, v161, v163);
								v207 = ceq_r(v205, R([vdupq_n_u32(0); 1]));
								v208 = and_r(v196, v207);
								v209 = any(&v208);
								if v209 {
									v216 = (((v175 as u64)) as *const u32).read_unaligned();
									v217 = i3da52405010071fc(cx, fp.wrapping_add(29696), v208, v73, v216);
									{ let mut b = bits(&v208); if b != 0 { let a = [(v217.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
									(((v100 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
									break 'b17;
								} else {
									break 'b17;
								}
							}
							v224 = orr_r(v156, v196);
							v212 = v224;
							break 'b16;
						} else {
							v212 = v156;
							break 'b16;
						}
					}
					v213 = bic_r(v157, v212);
					v214 = any(&v213);
					if v214 {
						'b24: {
							v226 = i73febd2a303ef46e(cx, fp.wrapping_add(29696), v213, v128, v172);
							v227 = v226;
							v228 = and_r(v213, v227);
							v229 = bic_r(v213, v227);
							v230 = any(&v228);
							if v230 {
								'b25: {
									v233 = i9261b1f4aad586ed(cx, fp.wrapping_add(29696), v228, v73, v128, v131, v134, v137, v184, v140, v143, v114, v172, v174, v161, v163);
									v234 = add_r(v172, splat(8u32 as u32));
									v237 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v228, v234), 1);
									v238 = i73febd2a303ef46e(cx, fp.wrapping_add(30720), v228, v128, v172);
									v239 = v238;
									v240 = bic_r(v228, v239);
									v242 = sub_r(v237, bsl_r(v240, splat(0u32 as u32), splat(1u32 as u32)));
									v243 = i1e0a36bc7699a9aa(cx, fp.wrapping_add(29696), v228, v128, v137, v140, v114, v161);
									v245 = ceq_r(v243, splat(4294967295u32 as u32));
									v246 = bic_r(v228, v245);
									v247 = any(&v246);
									if v247 {
										v255 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v243), splat(2u32 as u32))));
										v258 = ldg_u32_o((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v246, v255), 1);
										v259 = bsl_r(v246, v258, splat(4294967295u32 as u32));
										v262 = v259;
										break 'b25;
									} else {
										v262 = splat(4294967295u32 as u32);
										break 'b25;
									}
								}
								'b32: {
									v263 = i392ca9ffc67f56bc(cx, fp.wrapping_add(29696), v228, v73, v143, v233, v242, v262);
									v265 = (((v143.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v267 = 384u32.wrapping_add(16u32.wrapping_mul(v265));
									v269 = (((v143.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v270 = 8u32.wrapping_mul(v269);
									v272 = add_r(splat(v267 as u32), mul_r(splat(v270 as u32), v233));
									v274 = add_r(v272, mul_r(splat(8u32 as u32), v242));
									v276 = add64(splat64(v143 as u64), cat_w(v274, R([vdupq_n_u32(0); 1])));
									v278 = ceq_r(v263, splat(4294967295u32 as u32));
									v279 = bic_r(v228, v278);
									v280 = any(&v279);
									if v280 {
										v282 = i39a77b21ccc7692f(cx, fp.wrapping_add(29696), v279, v73, v262, v263, v242);
										v283 = bsl_w(v279, v282, splat64((0i64 as i64) as u64));
										v286 = v283;
										break 'b32;
									} else {
										v286 = splat64((0i64 as i64) as u64);
										break 'b32;
									}
								}
								stg_u64_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v274, 1, v228, v286);
								v288 = mul_r(splat(4u32 as u32), v233);
								v291 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v288, splat(1u32 as u32))));
								v294 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v228, v291), 1);
								v295 = cat_w(v294, R([vdupq_n_u32(0); 1]));
								v298 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v288, splat(2u32 as u32))));
								v301 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v228, v298), 1);
								v307 = eq64(orr_r(v295, shl64(cat_w(v301, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), splat64((0i64 as i64) as u64));
								v308 = and_r(v228, v307);
								v309 = any(&v308);
								if v309 {
									v311 = (((v144 as u64)) as *const u32).read_unaligned();
									v315 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v311 as u32), v114), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v140 as u64))) as *mut u8, v315, 1, v308, splat(1879048190u32 as u32));
									break 'b24;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
						v250 = any(&v229);
						if v250 {
							'b35: {
								v322 = cne_r(v173, splat(4294967295u32 as u32));
								v323 = and_r(v229, v322);
								v324 = bic_r(v229, v322);
								v325 = any(&v323);
								if v325 {
									'b38: {
										v328 = i9261b1f4aad586ed(cx, fp.wrapping_add(29696), v323, v73, v128, v131, v134, v137, v184, v140, v143, v114, v172, v174, v161, v163);
										v329 = add_r(v172, splat(8u32 as u32));
										v332 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v323, v329), 1);
										v333 = i8fa02777e4306869(cx, fp.wrapping_add(29696), v323, v73, v137, v143, v328, v332, v173);
										v334 = mul_r(splat(4u32 as u32), v328);
										v337 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v334, splat(1u32 as u32))));
										v340 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v323, v337), 1);
										v343 = add64(v333, sx64(v340));
										v345 = lt64s(v343, splat64((0i64 as i64) as u64));
										v346 = and_r(v323, v345);
										v347 = any(&v346);
										if v347 {
											v352 = (((v175 as u64)) as *const u32).read_unaligned();
											v353 = i3da52405010071fc(cx, fp.wrapping_add(29696), v346, v73, v352);
											{ let mut b = bits(&v346); if b != 0 { let a = [(v353.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
											(((v100 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
											v358 = orr_r(v212, v346);
											v361 = v358;
											break 'b38;
										} else {
											v361 = v212;
											break 'b38;
										}
									}
									v362 = bic_r(v323, v361);
									v363 = any(&v362);
									if v363 {
										v367 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v334, splat(2u32 as u32))));
										v369 = add64(splat64(v143 as u64), cat_w(v367, R([vdupq_n_u32(0); 1])));
										stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v367, 1, v362, (lo::<1, 2>(v333)));
										v372 = eq64(v333, splat64((0i64 as i64) as u64));
										v373 = eq64(v343, splat64((0i64 as i64) as u64));
										v374 = and_r(v372, splat(1));
										v377 = ceq_r(v374, and_r(v373, splat(1)));
										v378 = and_r(v362, v377);
										v379 = any(&v378);
										if v379 {
											v382 = (((v144 as u64)) as *const u32).read_unaligned();
											v386 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v382 as u32), v114), splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v140 as u64))) as *mut u8, v386, 1, v378, splat(1879048190u32 as u32));
											break 'b35;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								} else {
									break 'b35;
								}
							}
							v350 = any(&v324);
							if v350 {
								'b47: {
									v392 = (((v144 as u64)) as *const u32).read_unaligned();
									v396 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v392 as u32), v114), splat(2u32 as u32))));
									v399 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v324, v396), 1);
									v401 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v399.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v402 = v401;
									v403 = and_r(v324, v402);
									v404 = any(&v403);
									if v404 {
										v407 = i1e0a36bc7699a9aa(cx, fp.wrapping_add(29696), v403, v128, v137, v140, v114, v161);
										v409 = bsl_r(v403, cne_r(v407, splat(4294967295u32 as u32)), v401);
										v412 = v409;
										break 'b47;
									} else {
										v412 = v401;
										break 'b47;
									}
								}
								v413 = v412;
								v414 = and_r(v324, v413);
								v415 = any(&v414);
								if v415 {
									'b54: {
										v417 = i1e0a36bc7699a9aa(cx, fp.wrapping_add(29696), v414, v128, v137, v140, v114, v161);
										v418 = and_r(v174, splat(2147483647u32 as u32));
										v419 = i9261b1f4aad586ed(cx, fp.wrapping_add(29696), v414, v73, v128, v131, v134, v137, v184, v140, v143, v114, v172, v418, v161, v163);
										v420 = cne_r(v419, splat(4294967295u32 as u32));
										v422 = add_r(splat(v163.wrapping_mul(8u32) as u32), v418);
										v424 = (((v137.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v427 = add_r(add_r(splat(v424 as u32), mul_r(splat(128u32 as u32), v422)), splat(8u32 as u32));
										v430 = ldg_u32_o((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v414, v427), 1);
										v431 = cne_r(v430, splat(0u32 as u32));
										v434 = and_r(v431, splat(if ((v192 != 0u32)) { u32::MAX } else { 0 }));
										v435 = and_r(v414, v434);
										v436 = any(&v435);
										if v436 {
											'b55: {
												v439 = i9261b1f4aad586ed(cx, fp.wrapping_add(29696), v435, v73, v128, v131, v134, v137, v184, v140, v143, v114, v172, v174, v161, v163);
												v440 = add_r(v172, splat(8u32 as u32));
												v443 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v435, v440), 1);
												v444 = (fp as u64).wrapping_add(29696);
												core::ptr::copy((v73 as u64) as *const u8, (v444 as u64) as *mut u8, 176);
												v446 = mul_r(splat(8u32 as u32), v417);
												v449 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v446, splat(2u32 as u32))));
												v451 = add64(splat64(v137 as u64), cat_w(v449, R([vdupq_n_u32(0); 1])));
												v452 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v435, v449), 1);
												v453 = i392ca9ffc67f56bc(cx, fp.wrapping_add(37376), v435, v444, v143, v439, v443, v452);
												v457 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v439), splat(2u32 as u32))));
												v460 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v435, v457), 1);
												v462 = cat_w(sub_r(splat(4294967295u32 as u32), v460), R([vdupq_n_u32(0); 1]));
												v463 = ceq_r(v453, splat(4294967295u32 as u32));
												v464 = v463;
												v465 = bic_r(v435, v464);
												v466 = any(&v465);
												if v466 {
													v475 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v465, v449), 1);
													v478 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v446, splat(1u32 as u32))));
													v481 = ldg_u32_o((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v465, v478), 1);
													v483 = i39a77b21ccc7692f(cx, fp.wrapping_add(29696), v465, v73, v475, v453, sub_r(v481, splat(1u32 as u32)));
													v485 = bsl_r(v465, lt64s(v483, v462), v463);
													v488 = v485;
													break 'b55;
												} else {
													v488 = v463;
													break 'b55;
												}
											}
											v489 = bsl_r(v435, v488, splat(if false { u32::MAX } else { 0 }));
											v469 = v489;
											break 'b54;
										} else {
											v469 = splat(if false { u32::MAX } else { 0 });
											break 'b54;
										}
									}
									v471 = orr_r(v420, v469);
									v472 = and_r(v414, v471);
									v473 = any(&v472);
									if v473 {
										v491 = (((v144 as u64)) as *const u32).read_unaligned();
										v495 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v491 as u32), v114), splat(3u32 as u32))));
										stg_u32_o((0u64.wrapping_add((v140 as u64))) as *mut u8, v495, 1, v472, splat(1879048191u32 as u32));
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `intern_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8523161935b7b3b1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i64;
	let mut v35: i32;
	let mut v39: u32;
	let mut v44: u64;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u64;
	let mut v54: u32;
	let mut v57: u64;
	let mut v62: u64;
	let mut v68: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i64);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v39 = (v32.wrapping_add((((v35 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					v44 = (((v18.wrapping_add(((v39.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					i6aaa66137a7613fe(cx, fp.wrapping_add(3072), v2, a0, v28, v44);
					v46 = any(&v2);
					if v46 {
						v68 = v27.wrapping_add(1u32);
						if v46 {
							if ((v68 < v24)) {
								v27 = v68;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v48 = a4.wrapping_add(a3);
		v51 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v51 as u64)) as *mut u64).write_unaligned(((v48 as u64)));
		v54 = a5.wrapping_add(a6);
		v57 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v57 as u64)) as *mut u64).write_unaligned(((v54 as u64)));
		v62 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v62 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `consolidate_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i852a05363c879519(cx: Cx) {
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
	i7eebb4d22117ebca(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wn_vadd`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8552b0d900e3648f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v12: R<2>;
	let mut v25: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	v2 = k;
	v12 = fla((fp as u64).wrapping_add(1792), 4);
	v25 = (fp as u64).wrapping_add(1792);
	v13 = i600f07904fde7ddd(cx, fp.wrapping_add(7168), v2, a0, splat64(a1 as u64), a2, a4, true, a5, v25);
	v14 = i24bbaf812173239a(cx, fp.wrapping_add(7168), v2, a0, 1u32, a3, v25, v13);
	v15 = add_r(v14, splat(8u32 as u32));
	v17 = lda_u32_o(add64(a0, splat64(384u64 as u64)), v2);
	sta_u32_o(add64(a0, cat_w(add_r(v15, mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2, a6);
	return ;
}

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8576f208c31d04cb(cx: Cx) {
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
	i2a2bef23c484430a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `perm_span`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i859c1d2e76f2f2dd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64) {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v52: R<1>;
	let mut v48: R<2>;
	'b3: {
		v2 = k;
		v8 = add64(a0, splat64(8u64 as u64));
		v9 = add64(a0, splat64(72u64 as u64));
		v10 = ic6ba923fb1374903(cx, fp.wrapping_add(2048), v2, v8, a1);
		v11 = fla((fp as u64).wrapping_add(1280), 8);
		zrob((fp as u64).wrapping_add(1280), &v2, 8);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 8)) as *mut u8);
		v14 = fla((fp as u64).wrapping_add(1284), 8);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
		v17 = lda_u32_o(add64(v8, splat64(8u64 as u64)), v2);
		v18 = clt_r(v10, v17);
		v19 = v18;
		v20 = and_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v23 = ib617dd8545fa088d(cx, fp.wrapping_add(2048), v20, v8, v10);
			v25 = bsl_r(v20, eq64(v23, a1), v18);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v18;
			break 'b3;
		}
	}
	'b8: {
		v29 = v28;
		v30 = and_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = ib617dd8545fa088d(cx, fp.wrapping_add(2048), v30, v9, v10);
			stj_u32(v30, (lo::<1, 2>(v33)), |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 8)) as *mut u8);
			v37 = ib617dd8545fa088d(cx, fp.wrapping_add(2048), v30, v9, add_r(v10, splat(1u32 as u32)));
			stj_u32(v30, (lo::<1, 2>(v37)), |j| (((fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
			v40 = ld_u32(((fp as u64).wrapping_add(1284)) as *const u8, iota(0), 8);
			v41 = ld_u32(((fp as u64).wrapping_add(1280)) as *const u8, iota(0), 8);
			v43 = clt_r(v40, v41);
			v44 = and_r(v30, v43);
			v45 = any(&v44);
			if v45 {
				v52 = ld_u32(((fp as u64).wrapping_add(1280)) as *const u8, iota(0), 8);
				stj_u32(v44, v52, |j| (((fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			} else {
				break 'b8;
			}
		} else {
			break 'b8;
		}
	}
	v48 = fla((fp as u64).wrapping_add(1536), 8);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `delta_set_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85a55303f8996ecd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a2: u32) {
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `wave_retract_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85aaf07afb031d41(cx: Cx) {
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
	ia629bf4da9bfe364(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8603eb3cfccbfbf5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: u32;
	let mut v36: R<1>;
	let mut v40: u32;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v73: R<1>;
	let mut v91: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: u32;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	'b5: {
		v2 = k;
		v8 = 0u32;
		v18 = i4cb2937b1827ecc5(cx, fp.wrapping_add(3584), v2, a0, a1, a2, a3);
		v20 = lo::<1, 2>(shr64(v18, (32u64 as u32) % 64));
		v21 = lo::<1, 2>(v18);
		v23 = ceq_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v2, v23);
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v32 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v32 > 15u32)) {
					v40 = 15u32;
					break 'b6;
				} else {
					v40 = v32;
					break 'b6;
				}
			}
			v43 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v40)) as u32), v21);
			v44 = i3e31df5fbb8a8c8a(cx, fp.wrapping_add(5632), v25, a0, v20, v43, 1u32);
			v45 = lo::<1, 2>(v44);
			v46 = cge_r(v45, splat(240u32 as u32));
			v49 = and_r(v46, cne_r(v45, splat(255u32 as u32)));
			v50 = bic_r(v25, v49);
			v52 = bsl_r(v50, splat(0u32 as u32), sub_r(v45, splat(239u32 as u32)));
			v54 = cgt_r(v52, v21);
			v55 = and_r(v25, v54);
			v56 = orr_r(v24, v55);
			v57 = bic_r(v25, v56);
			v58 = any(&v57);
			if v58 {
				'b12: {
					v60 = sub_r(a3, v52);
					v62 = i3e31df5fbb8a8c8a(cx, fp.wrapping_add(5632), v57, a0, v20, sub_r(v43, v52), 1u32);
					v63 = lo::<1, 2>(v62);
					v65 = ceq_r(v63, splat(255u32 as u32));
					v66 = and_r(v57, v65);
					v67 = bic_r(v57, v65);
					v68 = any(&v66);
					if v68 {
						(v88, v89, v90) = (v66, v66, splat(v8 as u32));
						'l11: loop {
							v91 = any(&v88);
							if v91 {
								v93 = iota(cx.lid0 % 32);
								v94 = (words1(v93)[first(&v88) & 7] as u32);
								v96 = ceq_r(v93, splat(v94 as u32));
								v97 = and_r(v88, v96);
								v98 = (words1(v60)[first(&v97) & 7] as u32);
								v99 = i29128facd1e65433(cx, fp.wrapping_add(3584), v97, a0, a1, a2, 4u32, v98);
								v100 = bsl_r(v97, splat(v99 as u32), v90);
								v101 = bic_r(v88, v97);
								(v88, v89, v90) = (v101, v97, v100);
								continue 'l11;
							} else {
								v103 = bsl_r(v66, v90, v63);
								v73 = v103;
								break 'b12;
							}
						}
					} else {
						v73 = v63;
						break 'b12;
					}
				}
				v75 = cge_r(v73, splat(240u32 as u32));
				v76 = and_r(v67, v75);
				v77 = orr_r(v56, v76);
				v78 = bic_r(v57, v77);
				v79 = ceq_r(v73, splat(0u32 as u32));
				v82 = orr_r(v79, cgt_r(v73, v60));
				v83 = bic_r(v78, v82);
				v86 = bsl_r(v78, bsl_r(v83, sub_r(v60, v73), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
				v36 = v86;
				break 'b5;
			} else {
				v36 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v36 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86097075667e1903(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	v8 = eor_r(a2, splat64(a3 as u64));
	v9 = lo::<1, 2>(v8);
	v11 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = R([{ let r = 0usize; vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
	v14 = orr_r(v12, R([{ let r = 0usize; vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
	v15 = R([{ let r = 0usize; vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
	v17 = orr_r(v15, R([{ let r = 0usize; vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R([{ let r = 0usize; vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
	v27 = eor_r(v23, R([{ let r = 0usize; vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))) }]));
	v29 = eor_r(v25, R([{ let r = 0usize; vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
	v31 = eor_r(v27, R([{ let r = 0usize; vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v32);
}

/// `k0_pass_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i863120809686fc47(cx: Cx) {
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
	i685146222b43c0d4(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_retract_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8654e2b84f042c62(cx: Cx) {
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
	if154f46acbe477ac(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8691602b7b8919a1(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(56832), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				ied5c6e6c618b82ff(cx, fp.wrapping_add(56832), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				i4cdf4086ec01e68d(cx, fp.wrapping_add(56832), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(70656);
				ib3774b2d662f427b(cx, fp.wrapping_add(56832), v98, splat64(v119 as u64), v101, v125, v126.wrapping_sub(v127));
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				ic77230b1a267c3bd(cx, fp.wrapping_add(56832), v98, v101, v120, splat64(v116 as u64), v130, v132.wrapping_sub(v133));
				i43ed7814cf588529(cx, fp.wrapping_add(56832), v98, v131, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86954a79f5145d41(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = i530315a4070bbda5(cx, fp.wrapping_add(4096), v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86c830e3ced033d2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v60: bool;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: bool;
	let mut v42: u64;
	let mut v43: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v58: bool;
	'b3: {
		v1 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(48128);
		ic1330ad1bec6ca81(cx, fp.wrapping_add(28160), v1, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i3da52405010071fc(cx, fp.wrapping_add(28160), v1, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(31232);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(28160), v1, v20, v17, v21.wrapping_sub(v22));
		v26 = (((v21.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = i3da52405010071fc(cx, fp.wrapping_add(28160), v1, a0, v27);
		v29 = (fp as u64).wrapping_add(28160);
		core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v60 = false;
			break 'b3;
		} else {
			core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v38 = (((v29 as u64)) as *const u64).read_unaligned();
			v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v41 = ifc0e475e21441e4d(cx, fp.wrapping_add(28160), v1, v26, 24u32, v40);
			v42 = (fp as u64).wrapping_add(26112);
			v43 = (fp as u64).wrapping_add(37888);
			i12390aa907de7a8b(cx, fp.wrapping_add(28160), v1, v12, v42.wrapping_sub(v43));
			v46 = (((v42 as u64)) as *const u32).read_unaligned();
			v47 = (fp as u64).wrapping_add(26880);
			i12390aa907de7a8b(cx, fp.wrapping_add(28160), v1, v12, v47.wrapping_sub(v43));
			v51 = (((v47.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v52 = v46.wrapping_add(v51);
			core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v54 = (((v29 as u64)) as *const u64).read_unaligned();
			v56 = (((v54.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v58 = ifc0e475e21441e4d(cx, fp.wrapping_add(28160), v1, v26, 32u32, v52.wrapping_mul(v56));
			if v41 {
				v60 = v41;
				break 'b3;
			} else {
				v60 = v58;
				break 'b3;
			}
		}
	}
	return v60;
}

/// `probe_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86f112cfa8ee7676(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v9: i64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: i64;
	let mut v32: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v78: u64;
	let mut v82: R<2>;
	let mut v83: R<2>;
	'b5: {
		v2 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0i64;
		v17 = (l64(a0)[first(&v2) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			'b8: {
				v23 = add64(a0, splat64(176u64 as u64));
				v24 = lda_u64(v23, v2);
				v26 = eq64(v24, splat64(0u64 as u64));
				v27 = and_r(v2, v26);
				v28 = any(&v27);
				if v28 {
					if ((a1 == 0u32)) {
						v43 = lda_u64(add64(a0, splat64(264u64 as u64)), v27);
						(v37, v38) = (v27, v43);
						break 'b8;
					} else {
						v46 = lda_u64(add64(a0, splat64(272u64 as u64)), v27);
						(v37, v38) = (v27, v46);
						break 'b8;
					}
				} else {
					(v37, v38) = (v5, splat64(v9 as u64));
					break 'b8;
				}
			}
			v39 = bic_r(v2, v37);
			v40 = any(&v39);
			if v40 {
				'b13: {
					v48 = add64(a0, splat64(300u64 as u64));
					v49 = lda_u32(v48, v39);
					v51 = cne_r(v49, splat(4294967295u32 as u32));
					v52 = and_r(v39, v51);
					v53 = any(&v52);
					if v53 {
						v56 = lda_u64(v23, v52);
						v57 = lda_u32(v48, v52);
						v62 = lda_u64_o(add64(v56, cat_w(add_r(v57, splat(8u32.wrapping_mul(a1) as u32)), R([vdupq_n_u32(0); 1]))), v52);
						v63 = bsl_w(v52, v62, v38);
						v64 = orr_r(v37, v52);
						(v67, v68) = (v64, v63);
						break 'b13;
					} else {
						(v67, v68) = (v37, v38);
						break 'b13;
					}
				}
				v69 = bic_r(v39, v67);
				v70 = any(&v69);
				if v70 {
					v72 = lda_u64(v23, v69);
					v74 = lda_u32(add64(a0, splat64(296u64 as u64)), v69);
					v76 = lda_u64(add64(a0, splat64(288u64 as u64)), v69);
					v78 = (4u32.wrapping_mul(a1) as u64);
					v82 = ie0d6af2f688b4a7e(cx, fp.wrapping_add(1024), v69, v72, v74, and_r((lo::<1, 2>(shr64(v76, (v78 as u32) % 64))), splat(15u32 as u32)));
					v83 = bsl_w(v69, v82, v68);
					v32 = v83;
					break 'b5;
				} else {
					v32 = v68;
					break 'b5;
				}
			} else {
				v32 = v38;
				break 'b5;
			}
		} else {
			v30 = i924faa1ecbb7d1f6(cx, fp.wrapping_add(0), v2, v17, a1);
			v32 = splat64(v30 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86fb8ed3e2c73c95(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = if864d1a367907f58(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ia810888d36fce914(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i876c9d51d26c717e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(184u64 as u64));
			v14 = lda_u64(v13, v0);
			v16 = lda_u32(add64(a0, splat64(340u64 as u64)), v0);
			v21 = lda_u32_o(add64(v14, cat_w(add_r(v16, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
			v22 = i26a427403e572dc5(cx, fp.wrapping_add(1536), v0, a0, v13, v21, a2);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i6a7bdfb953900dfb(cx, fp.wrapping_add(0), v0, v7, a1, a2);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `wave_head_settle_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i876eb3fcea6b0310(cx: Cx) {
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
	ia30ec69c83cd9657(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i877fa3e9911c46d7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v35: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: u32;
	let mut v41: bool;
	let mut v43: bool;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v58: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v66: bool;
	let mut v73: bool;
	let mut v71: bool;
	let mut v76: u32;
	'b3: {
		v2 = k;
		v17 = id4e17697a9b298c6(cx, fp.wrapping_add(3584), v2, a0, a1, a2, a3);
		v19 = (v17.wrapping_shr(32u64 as u32) as u32);
		v20 = (v17 as u32);
		if ((v20 == 4294967295u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b6: {
				v28 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v28 > 15u32)) {
					v35 = 15u32;
					break 'b6;
				} else {
					v35 = v28;
					break 'b6;
				}
			}
			'b9: {
				v38 = 4u32.wrapping_add(3u32.wrapping_mul(v35)).wrapping_add(v20);
				v39 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(5632), v2, a0, v19, v38, 1u32);
				v40 = (v39 as u32);
				v41 = (v40 >= 240u32);
				if v41 {
					v43 = (v40 != 255u32);
					v46 = v43;
					break 'b9;
				} else {
					v46 = v41;
					break 'b9;
				}
			}
			'b12: {
				if v46 {
					v48 = v40.wrapping_sub(239u32);
					v51 = v48;
					break 'b12;
				} else {
					v51 = 0u32;
					break 'b12;
				}
			}
			if ((v51 > v20)) {
				v31 = 4294967295u32;
				break 'b3;
			} else {
				'b17: {
					v55 = a3.wrapping_sub(v51);
					v57 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(5632), v2, a0, v19, v38.wrapping_sub(v51), 1u32);
					v58 = (v57 as u32);
					if ((v58 == 255u32)) {
						v61 = i29128facd1e65433(cx, fp.wrapping_add(3584), v2, a0, a1, a2, 4u32, v55);
						v65 = v61;
						break 'b17;
					} else {
						if ((v58 >= 240u32)) {
							v31 = 4294967295u32;
							break 'b3;
						} else {
							v65 = v58;
							break 'b17;
						}
					}
				}
				'b22: {
					v66 = (v65 == 0u32);
					if v66 {
						v73 = v66;
						break 'b22;
					} else {
						v71 = (v65 > v55);
						v73 = v71;
						break 'b22;
					}
				}
				if v73 {
					v31 = 4294967295u32;
					break 'b3;
				} else {
					v76 = v55.wrapping_sub(v65);
					v31 = v76;
					break 'b3;
				}
			}
		}
	}
	return v31;
}

/// `wn_gadd`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i878e1c101a4f3853(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v22: R<2>;
	let mut v97: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v34: u32;
	let mut v35: u32;
	let mut v37: R<1>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v55: u32;
	let mut v56: u32;
	let mut v58: R<1>;
	let mut v62: u32;
	let mut v63: u32;
	let mut v65: R<1>;
	let mut v69: u32;
	let mut v70: u32;
	let mut v72: R<1>;
	let mut v76: u32;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: u64;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v89: u32;
	let mut v90: u32;
	let mut v92: R<1>;
	v5 = k;
	v22 = fla((fp as u64).wrapping_add(1536), 4);
	v97 = (fp as u64).wrapping_add(1536);
	v23 = i600f07904fde7ddd(cx, fp.wrapping_add(7168), v5, splat64(a0 as u64), splat64(a1 as u64), a2, a4, false, splat64((0i64 as i64) as u64), v97);
	v24 = i24bbaf812173239a(cx, fp.wrapping_add(7168), v5, splat64(a0 as u64), 0u32, a3, v97, v23);
	v25 = add_r(v24, splat(8u32 as u32));
	v26 = a0.wrapping_add(384u64);
	v27 = (((v26 as u64)) as *const u32).read_unaligned();
	v28 = 8u32.wrapping_mul(v27);
	v30 = add_r(add_r(v25, splat(v28 as u32)), splat(0u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v30, 1, v5, splat(0u32 as u32));
	v34 = (((v26 as u64)) as *const u32).read_unaligned();
	v35 = 8u32.wrapping_mul(v34);
	v37 = add_r(add_r(v25, splat(v35 as u32)), splat(4u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v37, 1, v5, splat(0u32 as u32));
	v41 = (((v26 as u64)) as *const u32).read_unaligned();
	v42 = 8u32.wrapping_mul(v41);
	v44 = add_r(add_r(v25, splat(v42 as u32)), splat(8u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v44, 1, v5, a5);
	v48 = (((v26 as u64)) as *const u32).read_unaligned();
	v49 = 8u32.wrapping_mul(v48);
	v51 = add_r(add_r(v25, splat(v49 as u32)), splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v51, 1, v5, splat(0u32 as u32));
	v55 = (((v26 as u64)) as *const u32).read_unaligned();
	v56 = 8u32.wrapping_mul(v55);
	v58 = add_r(add_r(v25, splat(v56 as u32)), splat(24u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v58, 1, v5, splat(0u32 as u32));
	v62 = (((v26 as u64)) as *const u32).read_unaligned();
	v63 = 8u32.wrapping_mul(v62);
	v65 = add_r(add_r(v25, splat(v63 as u32)), splat(32u32 as u32));
	stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v65, 1, v5, splat64((0i64 as i64) as u64));
	v69 = (((v26 as u64)) as *const u32).read_unaligned();
	v70 = 8u32.wrapping_mul(v69);
	v72 = add_r(add_r(v25, splat(v70 as u32)), splat(40u32 as u32));
	stg_u64_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v72, 1, v5, splat64((0i64 as i64) as u64));
	v76 = (((v26 as u64)) as *const u32).read_unaligned();
	v77 = 8u32.wrapping_mul(v76);
	v79 = add_r(add_r(v25, splat(v77 as u32)), splat(12u32 as u32));
	v81 = add64(splat64(a0 as u64), cat_w(v79, R([vdupq_n_u32(0); 1])));
	v82 = mul_r(splat(2u32 as u32), a5);
	v83 = v26.wrapping_add(44u64);
	v84 = mul_r(splat(8u32 as u32), v82);
	v85 = { let mut b = bits(&v5); let mut o = [0; 8]; if b != 0 { let a = [(v83 as u64); 8]; let xs = words1(v84);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
	{ let mut b = bits(&v5); if b != 0 { let a = [(v26.wrapping_add(48u64) as u64); 8]; let xs = words1(v84);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v79, 1, v5, v85);
	v89 = (((v26 as u64)) as *const u32).read_unaligned();
	v90 = 8u32.wrapping_mul(v89);
	v92 = add_r(add_r(v25, splat(v90 as u32)), splat(16u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v92, 1, v5, v82);
	return v24;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i879d0d1f35591803(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: bool;
	let mut v29: u64;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v65: u32;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	'b3: {
		v1 = k;
		v12 = 0u32;
		v20 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v26 = (v25 as u64);
		v27 = (v26 != 0u64);
		if v27 {
			v29 = (v20 as u64);
			v33 = lt64(splat64(v26 as u64), add64(add64(splat64(v29 as u64), cat_w(a3, R([vdupq_n_u32(0); 1]))), splat64(1u64 as u64)));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(if v27 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	'b8: {
		v37 = v36;
		v38 = and_r(v1, v37);
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = i01667877b2b53005(cx, fp.wrapping_add(2560), v39, a0, v20, a3, 1u32);
			v43 = lo::<1, 2>(v42);
			v48 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v50 = clt_r(v43, splat(v48 as u32));
			v51 = and_r(v39, v50);
			v52 = bsl_r(v51, v43, splat(0u32 as u32));
			v53 = orr_r(v38, v51);
			v54 = bic_r(v39, v53);
			v55 = any(&v54);
			if v55 {
				v60 = sub_r(v43, splat(v48 as u32));
				v65 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v67 = add_r(splat(v48 as u32), mul_r(v60, splat(v65 as u32)));
				(v70, v71, v72) = (v54, v54, splat(v12 as u32));
				'l9: loop {
					v73 = any(&v70);
					if v73 {
						v75 = iota(cx.lid0 % 32);
						v76 = (words1(v75)[first(&v70) & 7] as u32);
						v78 = ceq_r(v75, splat(v76 as u32));
						v79 = and_r(v70, v78);
						v80 = (words1(a3)[first(&v79) & 7] as u32);
						v81 = i29128facd1e65433(cx, fp.wrapping_add(2560), v79, a0, a1, a2, 0u32, v80);
						v82 = bsl_r(v79, splat(v81 as u32), v72);
						v83 = bic_r(v70, v79);
						(v70, v71, v72) = (v83, v79, v82);
						continue 'l9;
					} else {
						v86 = bsl_r(v54, add_r(v67, v72), v52);
						v58 = v86;
						break 'b8;
					}
				}
			} else {
				v58 = v52;
				break 'b8;
			}
		} else {
			v58 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v58;
}

/// `ch_first2`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87b8ce7b11556d71(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v35: R<1>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 4294967295u32)) {
				v18 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 384);
					v22 = fla((fp as u64).wrapping_add(18688), 384);
					if v12 {
						v24 = (fp as u64).wrapping_add(18688);
						v25 = (fp as u64).wrapping_add(63488);
						i5169fd7bdedc3cd5(cx, fp.wrapping_add(31744), v0, a0, a1, 0u32, a2, 1u32, a3, v24.wrapping_sub(v25));
						break 'b8;
					} else {
						v29 = (fp as u64).wrapping_add(18688);
						v30 = (fp as u64).wrapping_add(63488);
						i5141742507aeb56d(cx, fp.wrapping_add(31744), v0, v8, a1, 0u32, a2, 1u32, a3, v29.wrapping_sub(v30));
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18688), &v0, 384);
				v35 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(31744), v0, v21);
				v18 = v35;
				break 'b5;
			}
		} else {
			v16 = idb043289c1a88f31(cx, fp.wrapping_add(0), v0, v8, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87b975794be8ea85(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<2>;
	let mut v53: R<1>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 1]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words1(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 7] as u64);
					v48 = (words1(v31)[first(&v46) & 7] as u32);
					v49 = (words1(v19)[first(&v46) & 7] as u32);
					v50 = (words1(a2)[first(&v46) & 7] as u32);
					v51 = i30d46f862dc6f224(cx, fp.wrapping_add(3072), v46, v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i9956ea2efa0fd20d(cx, fp.wrapping_add(0), v1, v10, a1, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `wv_gw_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i880dff7f0b7596bd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v19: u32;
	v3 = k;
	v10 = a0.wrapping_add(320u64);
	v11 = (((v10 as u64)) as *const u32).read_unaligned();
	v12 = (((v10 as u64)) as *const u32).read_unaligned();
	v14 = 384u32.wrapping_add(16u32.wrapping_mul(v12));
	v16 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v19 = v14.wrapping_add(8u32.wrapping_mul(v16).wrapping_mul(v11));
	return add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), a1), splat(a2 as u32))));
}

/// `ch_reads_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i882deb46eed78ebe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	'b3: {
		v2 = k;
		v6 = (((a0.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v8 = eq64(a1, splat64(((v6 as i64)) as u64));
		v9 = v8;
		v10 = bic_r(v2, v9);
		v11 = any(&v10);
		if v11 {
			v14 = (((a0.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v17 = bsl_r(v10, eq64(a1, splat64(((v14 as i64)) as u64)), v8);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v8;
			break 'b3;
		}
	}
	return v20;
}

/// `house_probe_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8858df4ca5b2aaa4(cx: Cx) {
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
	i8907d7c776ad765e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

