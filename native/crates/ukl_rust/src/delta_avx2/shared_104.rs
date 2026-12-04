//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `delta_batch_out_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie09c2592bc0c9afd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v7: R<1>;
	let mut v13: u32;
	let mut v21: bool;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: bool;
	let mut v64: R<1>;
	let mut v60: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v92: u32;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v97: R<1>;
	let mut v104: u32;
	let mut v111: u32;
	let mut v140: u32;
	let mut v123: u64;
	let mut v128: u32;
	let mut v132: u32;
	v7 = k;
	v13 = 0u32;
	v21 = false;
	v22 = (((a0 as u64)) as *const u32).read_unaligned();
	v24 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v30 = cne_r(a3, splat(0u32 as u32));
	v31 = and_r(v7, v30);
	v32 = bic_r(v7, v31);
	v33 = any(&v32);
	if v33 {
		if v33 {
			if ((0u32 < v22)) {
				(v37, v38, v39, v40) = (0u32, splat(if v21 { u32::MAX } else { 0 }), splat(v13 as u32), splat(v13 as u32));
				'l7: loop {
					'b10: {
						v47 = a1.wrapping_add((((v37.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						v48 = v47.wrapping_add(360u64);
						v49 = (((v48 as u64)) as *const u32).read_unaligned();
						v50 = (v49 != 0u32);
						if v50 {
							v64 = splat(if v50 { u32::MAX } else { 0 });
							break 'b10;
						} else {
							v60 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v62 = bsl_r(v32, splat(if ((v60 != 0u32)) { u32::MAX } else { 0 }), splat(if v50 { u32::MAX } else { 0 }));
							v64 = v62;
							break 'b10;
						}
					}
					'b15: {
						v65 = bsl_r(v32, v64, v38);
						v66 = v65;
						v67 = and_r(v32, v66);
						v68 = a2.wrapping_add(0u64);
						v69 = (((base_on(&v67, (v68 as u64)) as u64)) as *const u32).read_unaligned();
						v72 = and_r(v65, splat(if ((v69 == 0u32)) { u32::MAX } else { 0 }));
						v73 = and_r(v32, v72);
						v74 = any(&v73);
						if v74 {
							'b16: {
								v76 = a2.wrapping_add(4u64);
								v77 = v24.wrapping_shl(2u32 as u32);
								v78 = (((v48 as u64)) as *const u32).read_unaligned();
								if ((v78 != 0u32)) {
									v85 = bsl_r(v73, splat(1u32 as u32), v39);
									v89 = v85;
									break 'b16;
								} else {
									v87 = bsl_r(v73, splat(0u32 as u32), v39);
									v89 = v87;
									break 'b16;
								}
							}
							'b24: {
								v90 = orr_r(splat(v77 as u32), v89);
								v92 = (((v47.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								if ((v92 != 0u32)) {
									v95 = bsl_r(v73, splat(2u32 as u32), v40);
									v99 = v95;
									break 'b24;
								} else {
									v97 = bsl_r(v73, splat(0u32 as u32), v40);
									v99 = v97;
									break 'b24;
								}
							}
							(((v76 as u64)) as *mut u32).write_unaligned((words1(orr_r(v90, v99))[last(&v73)] as u32));
							(((v68 as u64)) as *mut u32).write_unaligned(1u32);
							(v82, v83) = (v89, v99);
							break 'b15;
						} else {
							(v82, v83) = (v39, v40);
							break 'b15;
						}
					}
					'b23: {
						if v33 {
							if ((0u32 < v26)) {
								v104 = 0u32;
								'l25: loop {
									'b32: {
										v111 = (((a2.wrapping_add((((v28.wrapping_add(v37.wrapping_mul(v26)).wrapping_add(v104) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v111 != 4294967295u32)) {
											v123 = a2.wrapping_add((((72u32.wrapping_add(v111) as u64)).wrapping_mul(4u64)));
											v128 = (((v47.wrapping_add((((60u32.wrapping_add(v104) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v123 as u64)) as *mut u32).write_unaligned(v128);
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v33 {
										v132 = v104.wrapping_add(1u32);
										if v33 {
											if ((v132 < v26)) {
												v104 = v132;
												continue 'l25;
											} else {
												break 'b23;
											}
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
					if v33 {
						v140 = v37.wrapping_add(1u32);
						if v33 {
							if ((v140 < v22)) {
								(v37, v38, v39, v40) = (v140, v65, v82, v83);
								continue 'l7;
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
	} else {
		return ;
	}
}

/// `consolidate_pscan_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0c3643c5f042232(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 216);
		v10 = fla(cx.fp as u64 + 14336, 216);
		i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, true);
		v12 = fla(cx.fp as u64 + 46080, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v15 = fla(cx.fp as u64 + 21248, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7636, 216);
		v20 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v21 = fla(cx.fp as u64 + 23296, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
	v36 = (((v16 as u64)) as *const u32).read_unaligned();
	v37 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v36);
	v38 = fla(cx.fp as u64 + 26112, 64);
	cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v40 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
	v42 = lda_u32(add64(v40, splat64(8u64 as u64)), v2);
	v44 = cne_r(v42, splat(0u32 as u32));
	v45 = bic_r(v2, v44);
	return bsl_r(v45, splat(1u32 as u32), splat(0u32 as u32));
}

/// `wv_claimant`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0d6be6c5cf46df1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: u32, a10: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v112: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	'b5: {
		v1 = k;
		v21 = (l64(a0)[first(&v1)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = (l64(a1)[first(&v1)] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a2)[first(&v1)] as u64);
		v32 = eq64(a2, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v1)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a4)[first(&v1)] as u64);
		v42 = eq64(a4, splat64(v40 as u64));
		v43 = bic_r(v1, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a5)[first(&v1)] as u64);
		v47 = eq64(a5, splat64(v45 as u64));
		v48 = bic_r(v1, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a6)[first(&v1)] as u64);
		v52 = eq64(a6, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = (l64(a7)[first(&v1)] as u64);
		v57 = eq64(a7, splat64(v55 as u64));
		v58 = bic_r(v1, v57);
		v59 = orr_r(v54, v58);
		v60 = any(&v59);
		if v60 {
			'b6: {
				v62 = add64(a6, splat64(324u64 as u64));
				v63 = lda_u32(v62, v1);
				v70 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v63, a8), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v72 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v70.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v73 = v72;
				v74 = bic_r(v1, v73);
				v75 = any(&v74);
				if v75 {
					v81 = i494b1c462fa24181(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v74, a1, a4, a6, a8, a9);
					v83 = bsl_r(v74, ceq_r(v81, splat(4294967295u32 as u32)), v72);
					v86 = v83;
					break 'b6;
				} else {
					v86 = v72;
					break 'b6;
				}
			}
			v87 = v86;
			v88 = and_r(v1, v87);
			v89 = bic_r(v1, v88);
			v90 = any(&v89);
			if v90 {
				v92 = lda_u32(v62, v89);
				v99 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v92, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v89);
				v100 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v89, a1, v99, splat(a9 as u32));
				v101 = ib3decb24c864ca80(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v89, a1, a4, a6, a8, a9, a10);
				v102 = id6e11fa23a0671d4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v89, a0, a1, a2, a3, a4, a5, a6, a7, a8, v100, v101, a9, a10);
				v103 = cne_r(v102, splat(4294967295u32 as u32));
				v104 = v103;
				v105 = and_r(v89, v104);
				v112 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v102), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v105);
				v116 = and_r(v103, ceq_r(v112, add_r(a8, splat(1u32 as u32))));
				v117 = bic_r(v89, v116);
				v119 = bsl_r(v89, bsl_r(v117, splat(4294967295u32 as u32), v102), splat(4294967295u32 as u32));
				v79 = v119;
				break 'b5;
			} else {
				v79 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v77 = i0d0b55e500ef35c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v21, v25, v30, v35, v40, v45, v50, v55, a8, a9, a10);
			v79 = v77;
			break 'b5;
		}
	}
	return v79;
}

/// `ukl_stc_u32`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0fe530915cb73a6(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v25: bool;
	'b3: {
		v2 = k;
		v14 = ceq_r(and_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v14);
		v17 = any(&v15);
		if v17 {
			v20 = add64(splat64(a0 as u64), a1);
			sta_u32(v20, v15, (lo::<1, 2>(a2)));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v25 = any(&v16);
	if v25 {
		i6adc3ba4ddb672a6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v16, a0, a1, a2, 32u32);
		return ;
	} else {
		return ;
	}
}

/// `enc_pick`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie197fc9673616e67(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	v4 = k;
	v13 = fla(cx.fp as u64 + 0, 248);
	cpy(at((cx.fp as u64 + 0), iota(0), 248), l64(a0), &v4, 248);
	v15 = fla(cx.fp as u64 + 88, 248);
	v16 = cne_r(ld_u8(((cx.fp as u64 + 88)) as *const u8, iota(0), 248), R([vdupq_n_u32(0); 1]));
	v17 = v16;
	v18 = and_r(v4, v17);
	v19 = add64(v13, splat64(96u64 as u64));
	v20 = fla(cx.fp as u64 + 12800, 64);
	cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 0).wrapping_add(96u64), iota(0), 248), &v18, 64);
	v22 = bic_r(v4, v18);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla(cx.fp as u64 + 7936, 64);
			v26 = fla(cx.fp as u64 + 84, 248);
			v27 = ld_u32(((cx.fp as u64 + 84)) as *const u8, iota(0), 248);
			v28 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 248);
			v29 = fla(cx.fp as u64 + 15360, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v31 = fla(cx.fp as u64 + 15364, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15364)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v33 = fla(cx.fp as u64 + 15368, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15368)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v35 = fla(cx.fp as u64 + 15372, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15372)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v37 = fla(cx.fp as u64 + 15376, 64);
			{ let i = words1(iota(0)); stj_u32(v22, v27, |j| (((cx.fp as u64 + 15376)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 15384, 64);
			{ let i = words1(iota(0)); stj_u64(v22, v28, |j| (((cx.fp as u64 + 15384)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v41 = fla(cx.fp as u64 + 15392, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15392)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 15400, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15400)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 15408, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64(1u64 as u64), |j| (((cx.fp as u64 + 15408)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v47 = fla(cx.fp as u64 + 15416, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15416)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v49 = fla(cx.fp as u64 + 17408, 64);
			cpy(at((cx.fp as u64 + 17408), iota(0), 64), at((cx.fp as u64 + 15360), iota(0), 64), &v22, 64);
			v51 = fla(cx.fp as u64 + 9984, 64);
			cpy(at((cx.fp as u64 + 9984), iota(0), 64), at((cx.fp as u64 + 17408), iota(0), 64), &v22, 64);
			cpy(at((cx.fp as u64 + 7936), iota(0), 64), at((cx.fp as u64 + 9984), iota(0), 64), &v22, 64);
			v54 = fla(cx.fp as u64 + 200, 248);
			v55 = ld_u64(((cx.fp as u64 + 200)) as *const u8, iota(0), 248);
			v56 = fla(cx.fp as u64 + 208, 248);
			v57 = ld_u64(((cx.fp as u64 + 208)) as *const u8, iota(0), 248);
			v58 = add64(v55, v57);
			v59 = fla(cx.fp as u64 + 216, 248);
			v60 = ld_u64(((cx.fp as u64 + 216)) as *const u8, iota(0), 248);
			v61 = fla(cx.fp as u64 + 224, 248);
			v62 = ld_u64(((cx.fp as u64 + 224)) as *const u8, iota(0), 248);
			v63 = add64(v60, v62);
			v64 = fla(cx.fp as u64 + 192, 248);
			v65 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
			v67 = lt64(v58, v65);
			v68 = bic_r(v22, v67);
			v69 = bsl_w(v68, v65, v58);
			v70 = fla(cx.fp as u64 + 232, 248);
			v71 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
			v73 = lt64(v71, v69);
			v74 = and_r(v22, v73);
			v75 = bic_r(v22, v73);
			v76 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
			v77 = bsl_w(v75, v69, v76);
			v78 = fla(cx.fp as u64 + 240, 248);
			v79 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
			v80 = eq64(v79, v63);
			v81 = v80;
			v82 = and_r(v22, v81);
			v83 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
			v86 = and_r(v80, lt64(v83, v77));
			v87 = and_r(v22, v86);
			v88 = any(&v87);
			if v88 {
				{ let i = words1(iota(0)); stj_u32(v87, splat(4u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v92 = fla(cx.fp as u64 + 7940, 64);
				v93 = fla(cx.fp as u64 + 168, 248);
				v94 = ld_u32(((cx.fp as u64 + 168)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, v94, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v96 = fla(cx.fp as u64 + 7944, 64);
				v97 = fla(cx.fp as u64 + 172, 248);
				v98 = ld_u32(((cx.fp as u64 + 172)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, v98, |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v100 = fla(cx.fp as u64 + 7948, 64);
				v101 = ld_u32(((cx.fp as u64 + 84)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v101, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v106 = fla(cx.fp as u64 + 7984, 64);
				v107 = ld_u64(((cx.fp as u64 + 216)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v87, v107, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v109 = fla(cx.fp as u64 + 7992, 64);
				v110 = ld_u64(((cx.fp as u64 + 224)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v87, v110, |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v87, 64);
				v113 = orr_r(v18, v87);
				v116 = v113;
				break 'b5;
			} else {
				v116 = v18;
				break 'b5;
			}
		}
		v117 = bic_r(v22, v116);
		v118 = any(&v117);
		if v118 {
			'b10: {
				v120 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
				v122 = eq64(v120, v58);
				v123 = and_r(v117, v122);
				v124 = any(&v123);
				if v124 {
					{ let i = words1(iota(0)); stj_u32(v123, splat(2u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v128 = fla(cx.fp as u64 + 7940, 64);
					v129 = fla(cx.fp as u64 + 160, 248);
					v130 = ld_u32(((cx.fp as u64 + 160)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v130, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v132 = fla(cx.fp as u64 + 7944, 64);
					v133 = fla(cx.fp as u64 + 164, 248);
					v134 = ld_u32(((cx.fp as u64 + 164)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v134, |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v136 = fla(cx.fp as u64 + 7948, 64);
					v137 = fla(cx.fp as u64 + 80, 248);
					v138 = ld_u32(((cx.fp as u64 + 80)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v138, |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v140 = fla(cx.fp as u64 + 7984, 64);
					v141 = ld_u64(((cx.fp as u64 + 200)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v123, v141, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v143 = fla(cx.fp as u64 + 7992, 64);
					v144 = ld_u64(((cx.fp as u64 + 208)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v123, v144, |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v123, 64);
					v147 = orr_r(v116, v123);
					v150 = v147;
					break 'b10;
				} else {
					v150 = v116;
					break 'b10;
				}
			}
			v151 = bic_r(v117, v150);
			v152 = any(&v151);
			if v152 {
				'b15: {
					v154 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
					v155 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
					v156 = eq64(v154, v155);
					v157 = v156;
					v158 = and_r(v151, v157);
					v159 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
					v160 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
					v163 = and_r(v156, lt64(v159, v160));
					v164 = and_r(v151, v163);
					v165 = any(&v164);
					if v165 {
						{ let i = words1(iota(0)); stj_u32(v164, splat(3u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v169 = fla(cx.fp as u64 + 7940, 64);
						v170 = fla(cx.fp as u64 + 176, 248);
						v171 = ld_u32(((cx.fp as u64 + 176)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u32(v164, v171, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v173 = fla(cx.fp as u64 + 7960, 64);
						v174 = fla(cx.fp as u64 + 24, 248);
						v175 = ld_u64(((cx.fp as u64 + 24)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v175, |j| (((cx.fp as u64 + 7960)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v177 = fla(cx.fp as u64 + 7968, 64);
						v178 = fla(cx.fp as u64 + 32, 248);
						v179 = ld_u64(((cx.fp as u64 + 32)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v179, |j| (((cx.fp as u64 + 7968)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v181 = fla(cx.fp as u64 + 7976, 64);
						v182 = fla(cx.fp as u64 + 184, 248);
						v183 = ld_u64(((cx.fp as u64 + 184)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v183, |j| (((cx.fp as u64 + 7976)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v185 = fla(cx.fp as u64 + 7984, 64);
						v186 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v186, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v164, 64);
						v189 = orr_r(v150, v164);
						v192 = v189;
						break 'b15;
					} else {
						v192 = v150;
						break 'b15;
					}
				}
				v193 = bic_r(v151, v192);
				v194 = any(&v193);
				if v194 {
					{ let i = words1(iota(0)); stj_u32(v193, splat(1u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v197 = fla(cx.fp as u64 + 7940, 64);
					v198 = fla(cx.fp as u64 + 160, 248);
					v199 = ld_u32(((cx.fp as u64 + 160)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v193, v199, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v201 = fla(cx.fp as u64 + 7984, 64);
					v202 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v193, v202, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v193, 64);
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

/// `wv_below`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie198b9a021542b9a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: i64;
	'b3: {
		v1 = k;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v20 = cne_r(a3, splat(4294967295u32 as u32));
		v21 = v20;
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v25 = a0.wrapping_add(208u64);
			v26 = fla(cx.fp as u64 + 10240, 48);
			cpy(at((cx.fp as u64 + 10240), iota(0), 48), [(v25 as u64); 8], &v22, 48);
			v28 = fla(cx.fp as u64 + 10284, 48);
			v29 = ld_u32(((cx.fp as u64 + 10284)) as *const u8, iota(0), 48);
			v30 = ceq_r(v29, splat(4u32 as u32));
			v31 = v30;
			v32 = and_r(v22, v31);
			v33 = fla(cx.fp as u64 + 10276, 48);
			v34 = ld_u32(((cx.fp as u64 + 10276)) as *const u8, iota(0), 48);
			v37 = bsl_r(v22, and_r(v30, ceq_r(v34, splat(1u32 as u32))), v20);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v20;
			break 'b3;
		}
	}
	v41 = v40;
	v42 = and_r(v1, v41);
	v43 = any(&v42);
	if v43 {
		v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(1u32 as u32))));
		v51 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v42, v48), 1);
		v52 = sub_r(v51, splat(1u32 as u32));
		v54 = ((v19 as i64)).wrapping_add((1i64 as i64));
		(((a1.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned((words1(v52)[last(&v42)] as u32));
		(((a1.wrapping_add(360u64) as u64)) as *mut i64).write_unaligned(v54);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1d1a58785259d7f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v71: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v106: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v191: R<1>;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: u64;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: u64;
	let mut v244: u32;
	let mut v246: R<2>;
	let mut v249: u64;
	let mut v250: u32;
	let mut v252: u64;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: u32;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v274: u32;
	let mut v275: u32;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v285: R<1>;
	let mut v289: R<1>;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v302: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v318: R<1>;
	let mut v319: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v339: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v487: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: u32;
	let mut v498: u32;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<2>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v383: u32;
	let mut v384: R<1>;
	let mut v389: R<1>;
	let mut v390: R<2>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v512: R<2>;
	let mut v513: R<1>;
	let mut v352: u32;
	let mut v353: R<2>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v399: R<1>;
	let mut v516: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v360: R<1>;
	let mut v363: R<2>;
	let mut v407: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v522: R<1>;
	let mut v523: R<2>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v554: R<2>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v560: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v373: R<2>;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v564: R<1>;
	let mut v570: R<1>;
	let mut v576: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v582: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v431: u32;
	let mut v432: R<2>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v409: R<1>;
	let mut v411: u32;
	let mut v413: R<2>;
	let mut v418: R<2>;
	let mut v419: i32;
	let mut v423: R<1>;
	let mut v448: bool;
	let mut v444: R<1>;
	let mut v589: R<2>;
	let mut v621: R<1>;
	let mut v622: R<2>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v439: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v605: R<1>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v609: R<1>;
	let mut v627: bool;
	let mut v468: u32;
	let mut v469: R<2>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v450: R<1>;
	let mut v453: R<2>;
	let mut v615: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v476: R<1>;
	let mut v638: u32;
	let mut v639: R<2>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v646: R<1>;
	let mut v655: R<1>;
	let mut v661: R<1>;
	let mut v663: R<2>;
	let mut v668: R<2>;
	let mut v669: R<1>;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v675: R<1>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v692: R<1>;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v695: R<2>;
	let mut v697: R<1>;
	v13 = k;
	v43 = 0u32;
	v71 = (l64(a3)[first(&v13)] as u64);
	v73 = eq64(a3, splat64(v71 as u64));
	v74 = bic_r(v13, v73);
	v75 = any(&v74);
	if v75 {
		v77 = (cx.fp as u64 + 7936);
		v78 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v80 = (cx.fp as u64 + 49664);
		{ let f = [(v80 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v78 as u64) as *mut u8, 176); }
		{ let f = [(v78 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v77 as u64) as *mut u8, 176); }
		v83 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
		v85 = ceq_r(v83, splat(4294967295u32 as u32));
		v86 = and_r(v13, v85);
		v87 = bic_r(v13, v86);
		v88 = any(&v87);
		if v88 {
			'b7: {
				v92 = (words1(v83)[first(&v87)] as u32);
				v93 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v87, a5, a3, v92);
				v95 = lda_u32(add64(a3, splat64(12u64 as u64)), v87);
				v100 = bsl_w(v87, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v83, v95), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v102 = lda_u32(add64(a3, splat64(16u64 as u64)), v87);
				v106 = bsl_w(v87, add64(splat64(a2 as u64), cat_w(mul_r(v83, v102), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v112 = mul64(cat_w(mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v114 = bsl_w(v87, add64(splat64(a4 as u64), v112), splat64(a4 as u64));
				v116 = bsl_w(v87, add64(splat64(a5 as u64), v112), splat64(a5 as u64));
				v119 = add_r(mul_r(sub_r(splat(a27 as u32), v93), splat(8u32 as u32)), a28);
				v120 = lda_u32(a3, v87);
				v125 = lda_u32(add64(v114, mul64(cat_w(add_r(splat(0u32 as u32), v120), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v87);
				v126 = cge_r(v119, v125);
				v127 = v126;
				v128 = bic_r(v87, v127);
				v129 = any(&v128);
				if v129 {
					v133 = lda_u32(add64(v116, splat64(360u64 as u64)), v128);
					v134 = cne_r(v133, splat(0u32 as u32));
					v135 = v134;
					v136 = bic_r(v128, v135);
					v138 = lda_u32(add64(v116, splat64(364u64 as u64)), v136);
					v141 = bsl_r(v128, orr_r(v134, cne_r(v138, splat(0u32 as u32))), v126);
					v144 = v141;
					break 'b7;
				} else {
					v144 = v126;
					break 'b7;
				}
			}
			v145 = v144;
			v146 = and_r(v87, v145);
			v147 = orr_r(v86, v146);
			v148 = bic_r(v87, v147);
			v149 = any(&v148);
			if v149 {
				v152 = lda_u32(add64(v100, splat64(0u64 as u64)), v148);
				v153 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v152);
				v155 = lda_u32(add64(v100, splat64(8u64 as u64)), v148);
				v156 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v155);
				v158 = lda_u32(add64(v100, splat64(12u64 as u64)), v148);
				v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v158);
				v161 = lda_u32(add64(v100, splat64(52u64 as u64)), v148);
				v162 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v161);
				v164 = lda_u32(add64(v100, splat64(4u64 as u64)), v148);
				v165 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v164);
				v167 = lda_u32(add64(v100, splat64(16u64 as u64)), v148);
				v168 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v77, v167);
				v169 = add64(v165, splat64(324u64 as u64));
				v170 = lda_u32(v169, v148);
				v177 = lda_u32(add64(v165, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v170, v119), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v148);
				v180 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v181 = and_r(v148, v180);
				v182 = orr_r(v147, v181);
				v183 = bic_r(v148, v182);
				v184 = any(&v183);
				if v184 {
					v187 = lda_u32(v106, v183);
					v189 = lda_u32(add64(v106, splat64(12u64 as u64)), v183);
					v190 = (words1(v187)[first(&v183)] as u32);
					v191 = i879e570bba20ec17(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v183, v153, v162, v165, v119, v190);
					v192 = (words1(v189)[first(&v183)] as u32);
					v193 = if3550eb71f0a25c5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v183, v153, v162, v165, v119, v190, v192);
					v194 = cne_r(v193, splat(4294967295u32 as u32));
					v196 = and_r(v194, cne_r(v193, splat(4294967294u32 as u32)));
					v198 = and_r(v196, cne_r(v193, splat(4294967293u32 as u32)));
					v202 = ceq_r(and_r(v198, cne_r(v193, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v203 = and_r(v183, v202);
					v204 = orr_r(v182, v203);
					v205 = bic_r(v183, v204);
					v206 = any(&v205);
					if v206 {
						'b16: {
							v209 = lda_u32(v169, v205);
							v216 = lda_u32(add64(v165, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v209, v119), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v205);
							v217 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v153, v216, v187);
							v218 = and_r(v177, splat(268435455u32 as u32));
							v222 = lda_u32(add64(v153, cat_w(add_r(v217, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v205);
							v223 = fla(cx.fp as u64 + 23552, 48);
							v224 = add64(v100, splat64(56u64 as u64));
							v225 = lda_u32(v224, v205);
							v226 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v77, v225);
							v227 = add64(v100, splat64(60u64 as u64));
							v228 = lda_u32(v227, v205);
							v229 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v77, v228);
							v230 = fla(cx.fp as u64 + 25088, 48);
							v231 = (l64(v226)[first(&v205)] as u64);
							v233 = eq64(v226, splat64(v231 as u64));
							v234 = bic_r(v205, v233);
							v235 = (l64(v229)[first(&v205)] as u64);
							v237 = eq64(v229, splat64(v235 as u64));
							v238 = bic_r(v205, v237);
							v239 = orr_r(v234, v238);
							v240 = any(&v239);
							if v240 {
								v243 = (l64(v100)[first(&v205)] as u64);
								v244 = (words1(v189)[first(&v205)] as u32);
								i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v243, v226, v229, 5u32, v244, 2u32);
								v246 = fla(cx.fp as u64 + 35840, 48);
								cpy(at((cx.fp as u64 + 25088), iota(0), 48), at((cx.fp as u64 + 35840), iota(0), 48), &v205, 48);
								break 'b16;
							} else {
								v249 = (l64(v100)[first(&v205)] as u64);
								v250 = (words1(v189)[first(&v205)] as u32);
								ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v249, v231, v235, 5u32, v250, 2u32);
								v252 = (cx.fp as u64 + 35840);
								cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v252 as u64); 8], &v205, 48);
								break 'b16;
							}
						}
						'b21: {
							cpy(at((cx.fp as u64 + 23552), iota(0), 48), at((cx.fp as u64 + 25088), iota(0), 48), &v205, 48);
							v257 = add_r(mul_r(v189, splat(8u32 as u32)), v193);
							v259 = lda_u32(add64(v162, splat64(324u64 as u64)), v205);
							v265 = lda_u32(add64(v162, cat_w(add_r(add_r(v259, mul_r(splat(128u32 as u32), v257)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v205);
							v266 = cne_r(v265, splat(0u32 as u32));
							v267 = (words1(v187)[first(&v205)] as u32);
							v268 = i494b1c462fa24181(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v205, v153, v162, v165, v119, v267);
							v270 = cne_r(v268, splat(4294967295u32 as u32));
							v271 = and_r(v205, v270);
							v272 = any(&v271);
							if v272 {
								v274 = (words1(v187)[first(&v271)] as u32);
								v275 = (words1(v189)[first(&v271)] as u32);
								v276 = ie0d6be6c5cf46df1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v271, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v168, v119, v274, v275);
								v278 = ceq_r(v276, splat(4294967295u32 as u32));
								v279 = and_r(v271, v278);
								v280 = orr_r(v204, v279);
								v281 = bic_r(v271, v280);
								v282 = any(&v281);
								if v282 {
									'b27: {
										v289 = mul_r(splat(4u32 as u32), v276);
										v295 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v289, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v281);
										v296 = cat_w(v295, R([vdupq_n_u32(0); 1]));
										v302 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v289, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v281);
										v305 = add64(v296, sx64(v302));
										v306 = cne_r(v218, splat(268435455u32 as u32));
										v309 = and_r(v306, cne_r(v218, splat(268435454u32 as u32)));
										v310 = and_r(v281, v309);
										v311 = any(&v310);
										if v311 {
											v318 = lda_u32(add64(v100, mul64(cat_w(add_r(splat(5u32 as u32), v193), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v310);
											v319 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v310, v77, v318);
											(v337, v338) = (v310, splat(0u32 as u32));
											'l26: loop {
												'b38: {
													v339 = any(&v337);
													if v339 {
														v347 = clt_r(v338, v222);
														v348 = and_r(v337, v347);
														v349 = any(&v348);
														if v349 {
															v352 = (words1(v338)[first(&v348)] as u32);
															v353 = i4e08d1b324e67c5d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v348, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v352);
															ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v348, v319, v218, v338, v353);
															v355 = bic_r(v348, v280);
															v356 = any(&v355);
															if v356 {
																v360 = bsl_r(v355, add_r(v338, splat(1u32 as u32)), v338);
																(v337, v338) = (v355, v360);
																continue 'l26;
															} else {
																break 'b38;
															}
														} else {
															break 'b38;
														}
													} else {
														break 'b38;
													}
												}
												'b50: {
													v341 = bic_r(v310, v280);
													v342 = v266;
													v343 = and_r(v341, v342);
													v344 = any(&v343);
													if v344 {
														v363 = i9e82966d69455cab(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v343, splat64(v77 as u64), v153, v162, v223, v165, v119);
														ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v343, v319, v218, v222, v363);
														break 'b50;
													} else {
														break 'b50;
													}
												}
												v368 = eq64(v296, splat64((0i64 as i64) as u64));
												v369 = bic_r(v341, v368);
												v371 = bsl_r(v369, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v373 = lda_u64(add64(v319, splat64(600u64 as u64)), v341);
												v378 = add64(v319, add64(v373, cat_w(mul_r(splat(4u32 as u32), v218), R([vdupq_n_u32(0); 1]))));
												v379 = v371;
												sta_u32(v378, v341, v379);
												i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v341, v319, v218, v379);
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
									v327 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v289, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v281);
									v328 = eq64(v296, v305);
									v331 = orr_r(v328, ceq_r(v327, splat(268435455u32 as u32)));
									v332 = and_r(v281, v331);
									v333 = orr_r(v280, v332);
									v334 = bic_r(v281, v333);
									v335 = any(&v334);
									if v335 {
										'b47: {
											v383 = (words1(v187)[first(&v334)] as u32);
											v384 = ie41c9cd9809bdabb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v334, v153, v162, v165, v119, v383);
											v389 = lda_u32(add64(v100, mul64(cat_w(add_r(splat(5u32 as u32), v384), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v334);
											v390 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v334, v77, v389);
											v392 = lt64s(splat64((0i64 as i64) as u64), v296);
											v393 = and_r(v334, v392);
											v394 = any(&v393);
											if v394 {
												(v405, v406) = (v393, splat(0u32 as u32));
												'l46: loop {
													'b60: {
														v407 = any(&v405);
														if v407 {
															v426 = clt_r(v406, v222);
															v427 = and_r(v405, v426);
															v428 = any(&v427);
															if v428 {
																v431 = (words1(v406)[first(&v427)] as u32);
																v432 = i4e08d1b324e67c5d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v427, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v431);
																ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v427, v390, v327, v406, v432);
																v434 = bic_r(v427, v333);
																v435 = any(&v434);
																if v435 {
																	v439 = bsl_r(v434, add_r(v406, splat(1u32 as u32)), v406);
																	(v405, v406) = (v434, v439);
																	continue 'l46;
																} else {
																	break 'b60;
																}
															} else {
																break 'b60;
															}
														} else {
															break 'b60;
														}
													}
													v409 = bic_r(v393, v333);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v409, v390, v327, v222, v296);
													v411 = ((-1i64 as i32) as u32);
													v413 = lda_u64(add64(v390, splat64(600u64 as u64)), v409);
													v418 = add64(v390, add64(v413, cat_w(mul_r(splat(4u32 as u32), v327), R([vdupq_n_u32(0); 1]))));
													v419 = (v411 as i32);
													sta_u32(v418, v409, splat(v419 as u32));
													i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v409, v390, v327, splat(v419 as u32));
													v423 = bsl_r(v409, add_r(v327, splat(1u32 as u32)), v327);
													v399 = v423;
													break 'b47;
												}
											} else {
												v399 = v327;
												break 'b47;
											}
										}
										'b62: {
											v401 = lt64s(splat64((0i64 as i64) as u64), v305);
											v402 = and_r(v334, v401);
											v403 = any(&v402);
											if v403 {
												(v446, v447) = (v402, splat(0u32 as u32));
												'l61: loop {
													'b75: {
														v448 = any(&v446);
														if v448 {
															v463 = clt_r(v447, v222);
															v464 = and_r(v446, v463);
															v465 = any(&v464);
															if v465 {
																v468 = (words1(v447)[first(&v464)] as u32);
																v469 = i4e08d1b324e67c5d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v464, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v468);
																ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v464, v390, v399, v447, v469);
																v471 = bic_r(v464, v333);
																v472 = any(&v471);
																if v472 {
																	v476 = bsl_r(v471, add_r(v447, splat(1u32 as u32)), v447);
																	(v446, v447) = (v471, v476);
																	continue 'l61;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v450 = bic_r(v402, v333);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v450, v390, v399, v222, v305);
													v453 = lda_u64(add64(v390, splat64(600u64 as u64)), v450);
													sta_u32(add64(v390, add64(v453, cat_w(mul_r(splat(4u32 as u32), v399), R([vdupq_n_u32(0); 1])))), v450, splat((1i64 as i32) as u32));
													i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v450, v390, v399, splat((1i64 as i32) as u32));
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										v444 = orr_r(v333, v334);
										v285 = v444;
										break 'b21;
									} else {
										v285 = v333;
										break 'b21;
									}
								} else {
									v285 = v280;
									break 'b21;
								}
							} else {
								v285 = v204;
								break 'b21;
							}
						}
						v286 = bic_r(v205, v285);
						v287 = any(&v286);
						if v287 {
							v480 = ceq_r(v218, splat(268435455u32 as u32));
							v481 = and_r(v286, v480);
							v482 = orr_r(v285, v481);
							v483 = bic_r(v286, v482);
							v484 = any(&v483);
							if v484 {
								'b41: {
									v487 = lda_u32(v169, v483);
									v494 = lda_u32(add64(v165, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v487, v119), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v483);
									v496 = v494;
									v497 = (words1(v187)[first(&v483)] as u32);
									v498 = (words1(v189)[first(&v483)] as u32);
									v499 = ib3decb24c864ca80(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v483, v153, v162, v165, v119, v497, v498);
									v500 = id6e11fa23a0671d4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v483, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v168, v119, v217, v499, v497, v498);
									v501 = v266;
									v502 = and_r(v483, v501);
									v503 = fla(cx.fp as u64 + 23584, 48);
									v504 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
									v506 = and_r(v266, cne_r(v504, splat(0u32 as u32)));
									v507 = v506;
									v508 = and_r(v483, v507);
									v509 = any(&v508);
									if v509 {
										v512 = fla(cx.fp as u64 + 27648, 128);
										v513 = i0a179e0824528e0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v508, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v512);
										break 'b41;
									} else {
										break 'b41;
									}
								}
								'b57: {
									v516 = v496;
									v518 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v516.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v519 = and_r(v483, v518);
									v520 = any(&v519);
									if v520 {
										'b63: {
											v522 = lda_u32(v224, v519);
											v523 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v519, v77, v522);
											v524 = i3424a3119db1fad4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v519, splat64(v77 as u64), v162, v168, v500, v222, v191);
											v525 = mul_r(splat(8u32 as u32), v218);
											sta_u32(add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v519, v191);
											sta_u32(add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v519, v524);
											sta_u32(add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v519, splat(0u32 as u32));
											sta_u32(add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v519, splat(268435455u32 as u32));
											v554 = add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
											v555 = and_r(v519, v507);
											v556 = bic_r(v519, v507);
											v557 = any(&v555);
											if v557 {
												v564 = mul_r(splat(8u32 as u32), v191);
												v570 = lda_u32(add64(v162, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v564, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v555);
												v576 = lda_u32(add64(v162, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v564, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v555);
												v578 = i3804ebe29818d823(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v555, v77, v570, v524, sub_r(v576, splat(1u32 as u32)));
												v579 = lo::<1, 2>(v578);
												v582 = v579;
												break 'b63;
											} else {
												v582 = splat(v43 as u32);
												break 'b63;
											}
										}
										'b76: {
											sta_u32(v554, v519, bsl_r(v556, splat(0u32 as u32), v582));
											v589 = add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
											sta_u32(v589, v519, bsl_r(v556, splat(0u32 as u32), splat(1u32 as u32)));
											sta_u32(add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v519, splat(0u32 as u32));
											sta_u32(add64(v523, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v525, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v519, splat(0u32 as u32));
											if v557 {
												v605 = lda_u32(v227, v555);
												v606 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v555, v77, v605);
												v607 = fla(cx.fp as u64 + 27648, 128);
												v609 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												id1876172c524c607(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v555, splat64(v77 as u64), v162, v223, v606, v193, v607, v222, splat(if false { u32::MAX } else { 0 }), orr_r(v609, add_r(v218, splat(1u32 as u32))));
												break 'b76;
											} else {
												break 'b76;
											}
										}
										v615 = orr_r(v482, v519);
										v560 = v615;
										break 'b57;
									} else {
										v560 = v482;
										break 'b57;
									}
								}
								v561 = bic_r(v483, v560);
								v562 = any(&v561);
								if v562 {
									v621 = lda_u32(add64(v100, mul64(cat_w(add_r(splat(5u32 as u32), v193), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v561);
									v622 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v561, v77, v621);
									(v625, v626) = (v561, splat(0u32 as u32));
									'l72: loop {
										'b83: {
											v627 = any(&v625);
											if v627 {
												v633 = clt_r(v626, v222);
												v634 = and_r(v625, v633);
												v635 = any(&v634);
												if v635 {
													v638 = (words1(v626)[first(&v634)] as u32);
													v639 = i4e08d1b324e67c5d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v634, splat64(v77 as u64), v153, v156, v159, v162, v223, v165, v119, v217, v638);
													ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v634, v622, v218, v626, v639);
													v641 = bic_r(v634, v560);
													v642 = any(&v641);
													if v642 {
														v646 = bsl_r(v641, add_r(v626, splat(1u32 as u32)), v626);
														(v625, v626) = (v641, v646);
														continue 'l72;
													} else {
														break 'b83;
													}
												} else {
													break 'b83;
												}
											} else {
												break 'b83;
											}
										}
										'b88: {
											v629 = and_r(v561, v501);
											v630 = any(&v629);
											if v630 {
												v655 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v500), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v629);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v629, v622, v218, v222, cat_w(sub_r(splat(4294967295u32 as u32), v655), R([vdupq_n_u32(0); 1])));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										'b91: {
											v661 = v516;
											v663 = lda_u64(add64(v622, splat64(600u64 as u64)), v561);
											v668 = add64(v622, add64(v663, cat_w(mul_r(splat(4u32 as u32), v218), R([vdupq_n_u32(0); 1]))));
											v669 = v661;
											sta_u32(v668, v561, v669);
											i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v561, v622, v218, v669);
											v672 = and_r(v561, v507);
											v673 = any(&v672);
											if v673 {
												v675 = lda_u32(v227, v672);
												v676 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v672, v77, v675);
												v677 = fla(cx.fp as u64 + 27648, 128);
												v678 = i3424a3119db1fad4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v672, splat64(v77 as u64), v162, v168, v500, v222, v191);
												v679 = cne_r(v678, splat(4294967295u32 as u32));
												v680 = R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												id1876172c524c607(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v672, splat64(v77 as u64), v162, v223, v676, v193, v677, v222, v679, orr_r(v680, add_r(v218, splat(1u32 as u32))));
												break 'b91;
											} else {
												break 'b91;
											}
										}
										v688 = and_r(v506, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v516.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v689 = and_r(v561, v688);
										v690 = any(&v689);
										if v690 {
											v692 = lda_u32(v227, v689);
											v693 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v689, v77, v692);
											v694 = lda_u32(v224, v689);
											v695 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v689, v77, v694);
											v697 = lda_u32(add64(v695, splat64(360u64 as u64)), v689);
											if2089b7461c2d26c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v689, v693, v697, v193, v622, v218);
											return ;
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
		i36144b0267f02035(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v71, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1d56940850b9238(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v8 = ia53a539db4d0c20a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = a0.wrapping_add(8u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = a0.wrapping_add(32u64);
			v19 = (((v16 as u64)) as *const u64).read_unaligned();
			v20 = if8f23ae2602f89d7(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `key_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1dc3c2f69d2760f(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v14: R<2>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	v1 = k;
	(v9, v10, v11) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v12 = any(&v9);
			if v12 {
				v17 = clt_r(v10, a1);
				v18 = and_r(v9, v17);
				v19 = any(&v18);
				if v19 {
					v22 = add_r(splat(48u32 as u32), v10);
					v25 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v22), 1);
					v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
					v31 = bsl_w(v18, orr_r(v11, shlv64(v26, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v10), R([vdupq_n_u32(0); 1]))), splat(63)))), v11);
					if v19 {
						v35 = bsl_r(v18, add_r(v10, splat(1u32 as u32)), v10);
						(v9, v10, v11) = (v18, v35, v31);
						continue 'l1;
					} else {
						v14 = v31;
						break 'b6;
					}
				} else {
					v14 = v11;
					break 'b6;
				}
			} else {
				v14 = v11;
				break 'b6;
			}
		}
		return v14;
	}
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie22dfc38f7810c86(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v171: u32;
	let mut v151: u32;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v168: u64;
	let mut v154: u64;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v177: u32;
	v6 = k;
	v48 = (l64(a3)[first(&v6)] as u64);
	v50 = eq64(a3, splat64(v48 as u64));
	v51 = bic_r(v6, v50);
	v52 = any(&v51);
	if v52 {
		v54 = (cx.fp as u64 + 7936);
		v55 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v57 = (cx.fp as u64 + 37376);
		{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v55 as u64) as *mut u8, 176); }
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v54 as u64) as *mut u8, 176); }
		v60 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v6, v62);
		v64 = bic_r(v6, v63);
		v65 = any(&v64);
		if v65 {
			'b7: {
				v69 = (words1(v60)[first(&v64)] as u32);
				v70 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v64, a5, a3, v69);
				v72 = lda_u32(add64(a3, splat64(12u64 as u64)), v64);
				v77 = bsl_w(v64, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v60, v72), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v79 = lda_u32(add64(a3, splat64(16u64 as u64)), v64);
				v83 = bsl_w(v64, add64(splat64(a2 as u64), cat_w(mul_r(v60, v79), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v89 = mul64(cat_w(mul_r(v60, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v91 = bsl_w(v64, add64(splat64(a4 as u64), v89), splat64(a4 as u64));
				v93 = bsl_w(v64, add64(splat64(a5 as u64), v89), splat64(a5 as u64));
				v96 = add_r(mul_r(sub_r(splat(a27 as u32), v70), splat(8u32 as u32)), a28);
				v97 = lda_u32(a3, v64);
				v102 = lda_u32(add64(v91, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v64);
				v103 = cge_r(v96, v102);
				v104 = v103;
				v105 = bic_r(v64, v104);
				v106 = any(&v105);
				if v106 {
					v110 = lda_u32(add64(v93, splat64(360u64 as u64)), v105);
					v111 = cne_r(v110, splat(0u32 as u32));
					v112 = v111;
					v113 = bic_r(v105, v112);
					v115 = lda_u32(add64(v93, splat64(364u64 as u64)), v113);
					v118 = bsl_r(v105, orr_r(v111, cne_r(v115, splat(0u32 as u32))), v103);
					v121 = v118;
					break 'b7;
				} else {
					v121 = v103;
					break 'b7;
				}
			}
			v122 = v121;
			v123 = and_r(v64, v122);
			v124 = orr_r(v63, v123);
			v125 = bic_r(v64, v124);
			v126 = any(&v125);
			if v126 {
				v129 = lda_u32(add64(v83, splat64(32u64 as u64)), v125);
				v133 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v129.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v134 = and_r(v125, v133);
				v135 = any(&v134);
				if v135 {
					'b16: {
						v138 = add64(v77, splat64(8u64 as u64));
						v139 = lda_u32(v138, v134);
						v140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v54, v139);
						v142 = lda_u32(add64(v77, splat64(4u64 as u64)), v134);
						v143 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v54, v142);
						v145 = lda_u64(add64(v83, splat64(8u64 as u64)), v134);
						v148 = add64(v143, cat_w((lo::<1, 2>(v145)), R([vdupq_n_u32(0); 1])));
						if v135 {
							v171 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v171)) {
								v151 = 0u32;
								'l17: loop {
									v154 = (344u32.wrapping_add(4u32.wrapping_mul(v151)) as u64);
									v155 = add64(v140, splat64(v154 as u64));
									v157 = lda_u32(add64(v148, splat64(v154 as u64)), v134);
									sta_u32(v155, v134, v157);
									if v135 {
										v177 = v151.wrapping_add(1u32);
										if v135 {
											if ((v177 < v171)) {
												v151 = v177;
												continue 'l17;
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
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v160 = lda_u32(v138, v134);
					v161 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v54, v160);
					v162 = (((v54 as u64)) as *const u64).read_unaligned();
					v163 = lda_u32(v138, v134);
					v164 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v162, v163);
					v166 = lda_u64(add64(v164, splat64(24u64 as u64)), v134);
					v167 = (l64(v161)[first(&v134)] as u64);
					v168 = (l64(v166)[first(&v134)] as u64);
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v167, v168);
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
		i1d434264f76c3f4d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v48, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `semi_change_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2663fdb9b2419f5(cx: Cx) {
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
	ic21207638c36e3cf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_place_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2860c1178a676d7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 216);
		v9 = fla(cx.fp as u64 + 14336, 216);
		i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 46080, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46080), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v14 = fla(cx.fp as u64 + 21248, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7636, 216);
		v19 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v20 = fla(cx.fp as u64 + 23296, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 29184, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29184), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
	v35 = (((v15 as u64)) as *const u32).read_unaligned();
	v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v35);
	v37 = fla(cx.fp as u64 + 26112, 64);
	cpy(at((cx.fp as u64 + 26112), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v39 = ld_u64(((cx.fp as u64 + 26112)) as *const u8, iota(0), 64);
	v41 = lda_u32(add64(v39, splat64(8u64 as u64)), v2);
	v43 = cne_r(v41, splat(0u32 as u32));
	v44 = bic_r(v2, v43);
	v45 = fla(cx.fp as u64 + 21260, 64);
	v46 = ld_u32(((cx.fp as u64 + 21260)) as *const u8, iota(0), 64);
	return bsl_r(v44, v46, splat(0u32 as u32));
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2877b49283616d5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v17: R<1>;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v61: bool;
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
	let mut v186: R<2>;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v205: R<2>;
	let mut v209: u64;
	let mut v213: u32;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v353: u64;
	let mut v356: R<1>;
	let mut v358: R<2>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v270: R<1>;
	let mut v271: u32;
	let mut v273: u32;
	let mut v275: u32;
	let mut v279: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v364: bool;
	let mut v293: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v370: u32;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v383: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v295: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v389: u64;
	let mut v392: R<1>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v398: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v311: R<1>;
	let mut v313: R<2>;
	let mut v314: u32;
	let mut v315: R<2>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v516: u32;
	let mut v520: R<1>;
	let mut v322: R<1>;
	let mut v344: R<1>;
	let mut v408: R<1>;
	let mut v409: R<2>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v419: R<2>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v431: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v432: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v446: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v449: R<1>;
	let mut v451: R<1>;
	let mut v454: R<1>;
	let mut v447: bool;
	let mut v500: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v513: R<1>;
	let mut v455: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v514: R<1>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<1>;
	let mut v475: R<1>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v480: R<2>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	v17 = k;
	v47 = 0u32;
	v49 = R([vdupq_n_u32(0); 1]);
	v61 = false;
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64 + 7936);
	v76 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64 + 50176);
	{ let f = [(v78 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v76 as u64) as *mut u8, 176); }
	{ let f = [(v76 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v75 as u64) as *mut u8, 176); }
	v81 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, v81);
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
			v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v135);
			v138 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v138);
			v141 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v141);
			v144 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v144);
			v147 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v147);
			v150 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v150);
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
				'b15: {
					v170 = (((v92 as u64)) as *const u32).read_unaligned();
					v172 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v173 = i879e570bba20ec17(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170);
					v174 = (((v152 as u64)) as *const u32).read_unaligned();
					v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v174 as u32), v103), splat(0u32 as u32))));
					v181 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v178), 1);
					v182 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), v181, splat(v170 as u32));
					v183 = v151.wrapping_add(320u64);
					v184 = (((v183 as u64)) as *const u32).read_unaligned();
					v185 = v184.wrapping_sub(1u32);
					v186 = fla(cx.fp as u64 + 22784, 48);
					v188 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v188);
					v191 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v192 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v191);
					v193 = fla(cx.fp as u64 + 24320, 48);
					v195 = splat(if ((v189 == v189)) { u32::MAX } else { 0 });
					v196 = bic_r(v166, v195);
					v198 = splat(if ((v192 == v192)) { u32::MAX } else { 0 });
					v199 = bic_r(v166, v198);
					v200 = orr_r(v196, v199);
					v201 = any(&v200);
					if v201 {
						i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, splat64(v189 as u64), splat64(v192 as u64), 5u32, v172, 2u32);
						v205 = fla(cx.fp as u64 + 36352, 48);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 36352), iota(0), 48), &v166, 48);
						break 'b15;
					} else {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, v189, v192, 5u32, v172, 2u32);
						v209 = (cx.fp as u64 + 36352);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v209 as u64); 8], &v166, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v166, 48);
				v213 = (((v152 as u64)) as *const u32).read_unaligned();
				v217 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v213 as u32), v103), splat(2u32 as u32))));
				v220 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v217), 1);
				v221 = v220;
				v222 = i494b1c462fa24181(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170);
				v223 = cne_r(v222, splat(4294967295u32 as u32));
				v224 = ib3decb24c864ca80(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170, v172);
				v225 = i7d7e53f0c844d94e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v224);
				v226 = and_r(v225, splat(v185 as u32));
				(v228, v229, v230, v231, v232, v233, v234, v235) = (v166, splat(0u32 as u32), v226, splat(v47 as u32), splat(if false { u32::MAX } else { 0 }), splat(v47 as u32), v49, splat(v47 as u32));
				'l16: loop {
					'b21: {
						v236 = any(&v228);
						if v236 {
							v242 = cle_r(v229, splat(v185 as u32));
							v243 = and_r(v228, v242);
							v244 = any(&v243);
							if v244 {
								'b26: {
									v247 = v151.wrapping_add(384u64);
									v248 = mul_r(splat(16u32 as u32), v230);
									v250 = add64(splat64(v247 as u64), cat_w(v248, R([vdupq_n_u32(0); 1])));
									v251 = { let a = at(0u64.wrapping_add((v247 as u64)), v248, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v243); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v252 = bsl_r(v243, v251, v231);
									v254 = ceq_r(v252, splat(0u32 as u32));
									v255 = and_r(v243, v254);
									v256 = any(&v255);
									if v256 {
										v260 = { let a = at(0u64.wrapping_add((v247 as u64)), v248, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v103, splat(1u32 as u32))); let b = bits(&v255); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
										v261 = bsl_r(v255, v260, v252);
										v264 = v261;
										break 'b26;
									} else {
										v264 = v252;
										break 'b26;
									}
								}
								'b33: {
									v266 = ceq_r(v264, splat(0u32 as u32));
									v267 = and_r(v243, v266);
									v268 = any(&v267);
									if v268 {
										v270 = bsl_r(v267, splat(if true { u32::MAX } else { 0 }), v232);
										v271 = (((v183 as u64)) as *const u32).read_unaligned();
										v273 = 384u32.wrapping_add(16u32.wrapping_mul(v271));
										v275 = (((v151.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v279 = bsl_r(v267, add_r(splat(v273 as u32), mul_r(splat(8u32.wrapping_mul(v275) as u32), v230)), v233);
										(v290, v291, v292) = (v267, splat(0u32 as u32), v235);
										'l32: loop {
											'b45: {
												v293 = any(&v290);
												if v293 {
													v299 = add_r(v182, splat(8u32 as u32));
													v302 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v290, v299), 1);
													v303 = bsl_r(v290, v302, v292);
													v305 = clt_r(v291, v303);
													v306 = and_r(v290, v305);
													v307 = any(&v306);
													if v307 {
														v311 = add_r(v279, mul_r(splat(8u32 as u32), v291));
														v313 = add64(splat64(v151 as u64), cat_w(v311, R([vdupq_n_u32(0); 1])));
														v314 = (words1(v291)[first(&v306)] as u32);
														v315 = i4e08d1b324e67c5d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v306, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v314);
														{ let i = words1(v311); stj_u64(v306, v315, |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v317 = bic_r(v306, v165);
														v318 = any(&v317);
														if v318 {
															v322 = bsl_r(v317, add_r(v291, splat(1u32 as u32)), v291);
															(v290, v291, v292) = (v317, v322, v303);
															continue 'l32;
														} else {
															v295 = v303;
															break 'b45;
														}
													} else {
														v295 = v303;
														break 'b45;
													}
												} else {
													v295 = v292;
													break 'b45;
												}
											}
											v296 = bic_r(v267, v165);
											v297 = orr_r(v234, v296);
											(v282, v283, v284, v285) = (v297, v270, v279, v295);
											break 'b33;
										}
									} else {
										(v282, v283, v284, v285) = (v234, v232, v233, v235);
										break 'b33;
									}
								}
								'b46: {
									v286 = bic_r(v243, v282);
									v287 = bic_r(v286, v165);
									v288 = any(&v287);
									if v288 {
										v326 = ifbe881e41bd7f431(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v287, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v224, sub_r(v264, splat(1u32 as u32)), v170, v172);
										v327 = v326;
										v328 = and_r(v287, v327);
										v329 = orr_r(v282, v328);
										v330 = bic_r(v287, v329);
										v331 = bic_r(v330, v165);
										v334 = bsl_r(v331, and_r(add_r(v230, splat(1u32 as u32)), splat(v185 as u32)), v230);
										(v337, v338) = (v329, v334);
										break 'b46;
									} else {
										(v337, v338) = (v282, v230);
										break 'b46;
									}
								}
								v339 = bic_r(v243, v337);
								v340 = bic_r(v339, v165);
								v341 = any(&v340);
								if v341 {
									v344 = bsl_r(v340, add_r(v229, splat(1u32 as u32)), v229);
									(v228, v229, v230, v231, v232, v233, v234, v235) = (v340, v344, v338, v252, v283, v284, v337, v285);
									continue 'l16;
								} else {
									(v238, v239) = (v338, v283);
									break 'b21;
								}
							} else {
								(v238, v239) = (v230, v232);
								break 'b21;
							}
						} else {
							(v238, v239) = (v230, v232);
							break 'b21;
						}
					}
					if v167 {
						'b31: {
							v347 = v223;
							v348 = and_r(v166, v347);
							v349 = bic_r(v166, v347);
							v350 = any(&v348);
							if v350 {
								v353 = v151.wrapping_add(384u64);
								v356 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v238), splat(1u32 as u32)));
								v358 = add64(splat64(v353 as u64), cat_w(v356, R([vdupq_n_u32(0); 1])));
								{ let a = at(0u64.wrapping_add((v353 as u64)), v356, 1); let xs = words1(v221); let ys = [0; 8]; let b = bits(&v348); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v363 = v239;
								break 'b31;
							} else {
								v363 = splat(if v61 { u32::MAX } else { 0 });
								break 'b31;
							}
						}
						'b42: {
							v364 = any(&v349);
							if v364 {
								'b47: {
									v366 = and_r(v224, splat(2147483647u32 as u32));
									v368 = add_r(splat(v172.wrapping_mul(8u32) as u32), v366);
									v370 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v373 = add_r(add_r(splat(v370 as u32), mul_r(splat(128u32 as u32), v368)), splat(8u32 as u32));
									v376 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v349, v373), 1);
									v377 = cne_r(v376, splat(0u32 as u32));
									v378 = v377;
									v379 = and_r(v349, v378);
									v380 = any(&v379);
									if v380 {
										v389 = v151.wrapping_add(384u64);
										v392 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v238), splat(2u32 as u32)));
										v394 = add64(splat64(v389 as u64), cat_w(v392, R([vdupq_n_u32(0); 1])));
										v395 = i9e82966d69455cab(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v379, splat64(v75 as u64), splat64(v136 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103);
										{ let a = at(0u64.wrapping_add((v389 as u64)), v392, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v395)))); let ys = [0; 8]; let b = bits(&v379); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b47;
									} else {
										break 'b47;
									}
								}
								v402 = ceq_r(v239, R([vdupq_n_u32(0); 1]));
								v403 = and_r(v349, v402);
								v404 = bic_r(v349, v402);
								v405 = bsl_r(v403, splat(if false { u32::MAX } else { 0 }), v363);
								v406 = any(&v404);
								if v406 {
									'b60: {
										v408 = and_r(v404, v378);
										v409 = fla(cx.fp as u64 + 22816, 48);
										v410 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
										v413 = and_r(v377, cne_r(v410, splat(0u32 as u32)));
										v414 = and_r(v404, v413);
										v415 = bic_r(v404, v413);
										v416 = any(&v414);
										if v416 {
											v419 = fla(cx.fp as u64 + 27904, 128);
											v420 = i0a179e0824528e0c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v414, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v419);
											v421 = i01ca9b91ff56f488(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v414, splat64(v75 as u64), splat64(v145 as u64), v186, v366, v419, v420);
											v423 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v221.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v424 = and_r(v414, v423);
											v425 = bic_r(v414, v423);
											v426 = ceq_r(v421, splat(0u32 as u32));
											v427 = bsl_r(v424, v426, v405);
											v428 = any(&v425);
											if v428 {
												'b67: {
													v434 = v426;
													v435 = and_r(v425, v434);
													v436 = bic_r(v425, v434);
													v437 = any(&v435);
													if v437 {
														'b70: {
															v440 = ceq_r(v173, splat(4294967295u32 as u32));
															v441 = v440;
															v442 = bic_r(v435, v441);
															v443 = any(&v442);
															if v443 {
																v449 = i3424a3119db1fad4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v442, splat64(v75 as u64), splat64(v145 as u64), splat64(v151 as u64), v238, v420, v173);
																v451 = bsl_r(v442, ceq_r(v449, splat(4294967295u32 as u32)), v440);
																v454 = v451;
																break 'b70;
															} else {
																v454 = v440;
																break 'b70;
															}
														}
														v455 = bsl_r(v435, v454, v427);
														v446 = v455;
														break 'b67;
													} else {
														v446 = v427;
														break 'b67;
													}
												}
												v447 = any(&v436);
												if v447 {
													'b76: {
														v458 = ceq_r(and_r(v421, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v459 = v458;
														v460 = and_r(v436, v459);
														v461 = any(&v460);
														if v461 {
															v464 = fla(cx.fp as u64 + 33280, 176);
															cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v75 as u64); 8], &v460, 176);
															v466 = fla(cx.fp as u64 + 38912, 48);
															cpy(at((cx.fp as u64 + 38912), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v460, 48);
															v468 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
															v469 = fla(cx.fp as u64 + 38936, 48);
															v470 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
															v475 = lda_u32(add64(v468, mul64(cat_w(add_r(v470, v366), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v460);
															v476 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v460, v464, v475);
															v478 = sub_r(and_r(v421, splat(268435455u32 as u32)), splat(1u32 as u32));
															v480 = lda_u64(add64(v476, splat64(600u64 as u64)), v460);
															v486 = lda_u32(add64(v476, add64(v480, cat_w(mul_r(splat(4u32 as u32), v478), R([vdupq_n_u32(0); 1])))), v460);
															v488 = bsl_r(v460, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v486.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v458);
															v491 = v488;
															break 'b76;
														} else {
															v491 = v458;
															break 'b76;
														}
													}
													v492 = bsl_r(v436, v491, v446);
													v431 = v492;
													break 'b60;
												} else {
													v431 = v446;
													break 'b60;
												}
											} else {
												v431 = v427;
												break 'b60;
											}
										} else {
											v431 = v405;
											break 'b60;
										}
									}
									v432 = any(&v415);
									if v432 {
										'b73: {
											v494 = ceq_r(v173, splat(4294967295u32 as u32));
											v495 = v494;
											v496 = bic_r(v415, v495);
											v497 = any(&v496);
											if v497 {
												v500 = add_r(v182, splat(8u32 as u32));
												v503 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v496, v500), 1);
												v504 = i3424a3119db1fad4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v496, splat64(v75 as u64), splat64(v145 as u64), splat64(v151 as u64), v238, v503, v173);
												v505 = cne_r(v504, splat(4294967295u32 as u32));
												v506 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v221.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v507 = and_r(v505, splat(1));
												v510 = bsl_r(v496, ceq_r(v507, and_r(v506, splat(1))), v494);
												v513 = v510;
												break 'b73;
											} else {
												v513 = v494;
												break 'b73;
											}
										}
										v514 = bsl_r(v415, v513, v431);
										v383 = v514;
										break 'b42;
									} else {
										v383 = v431;
										break 'b42;
									}
								} else {
									v383 = v405;
									break 'b42;
								}
							} else {
								v383 = v363;
								break 'b42;
							}
						}
						v385 = ceq_r(v383, R([vdupq_n_u32(0); 1]));
						v386 = and_r(v166, v385);
						v387 = any(&v386);
						if v387 {
							v516 = (((v152 as u64)) as *const u32).read_unaligned();
							v520 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v516 as u32), v103), splat(3u32 as u32))));
							{ let i = words1(v520); stj_u32(v386, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `ow_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2a02d146eb4fb80(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v63: R<1>;
	'b4: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, a4);
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v48 = add64(a3, mul64(cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v49 = lda_u32(v48, v42);
							v50 = ie34ee01af5388633(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a1, v49);
							v51 = lda_u32(v48, v42);
							v52 = ie34ee01af5388633(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a2, v51);
							v54 = ne64(v50, v52);
							v55 = and_r(v42, v54);
							v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v31);
							v57 = orr_r(v32, v55);
							v58 = bic_r(v42, v57);
							v59 = any(&v58);
							if v59 {
								v63 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v58, v63, v56, v57);
								continue 'l3;
							} else {
								(v35, v36) = (v57, v56);
								break 'b9;
							}
						} else {
							(v35, v36) = (v32, v31);
							break 'b9;
						}
					} else {
						(v35, v36) = (v32, v31);
						break 'b9;
					}
				}
				v37 = bic_r(v2, v35);
				v38 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = i891898aff42d38e2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `wave_source_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2bf68f1f26be5b4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<1>;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v7 = k;
	v37 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(add64(v66, splat64(0u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(4u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(8u64 as u64)), v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v82, v83, v84) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v90 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v124 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v58, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v125 = bsl_r(v58, v124, v83);
								v127 = bsl_r(v58, ceq_r(v125, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								(v112, v113) = (v127, v125);
								break 'b18;
							} else {
								(v112, v113) = (splat(if v98 { u32::MAX } else { 0 }), v83);
								break 'b18;
							}
						}
						'b22: {
							v114 = v112;
							v115 = and_r(v58, v114);
							v116 = any(&v115);
							if v116 {
								v132 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v58, v114);
							if v116 {
								v143 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v144 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v115, 176);
								v147 = (((v143.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v148 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v144, splat(v147 as u32));
								v150 = lda_u32(add64(v148, splat64(320u64 as u64)), v115);
								v151 = bsl_r(v115, v150, v84);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v84;
								break 'b25;
							}
						}
						v155 = bsl_r(v138, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v58)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v91, a3, v156);
						if v59 {
							v159 = v82.wrapping_add(1u32);
							if v59 {
								if ((v159 < v46)) {
									(v82, v83, v84) = (v159, v113, v155);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `scan_marked`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2cf378cf3607891(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v51: R<1>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add_r(a2, splat(2u32 as u32));
			v21 = clt_r(a3, v19);
			v22 = and_r(v1, v21);
			v23 = bic_r(v1, v22);
			v24 = any(&v23);
			if v24 {
				v31 = bsl_r(v23, sub_r(a3, v19), a3);
				v34 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-1))))));
				v35 = and_r(v31, splat(1));
				v37 = add_r(v34, mul_r(splat(4u32 as u32), v35));
				v40 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v23, v37), 1);
				v42 = ceq_r(v35, splat(1u32 as u32));
				v43 = bic_r(v23, v42);
				v44 = ceq_r(v40, splat(4294967295u32 as u32));
				v45 = and_r(v44, splat(1));
				v51 = bsl_r(v23, cne_r(bsl_r(v43, and_r(orr_r(v44, ceq_r(v40, splat(4294967294u32 as u32))), splat(1)), v45), R([vdupq_n_u32(0); 1])), splat(if true { u32::MAX } else { 0 }));
				v28 = v51;
				break 'b5;
			} else {
				v28 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v26 = ia0f8c016edf85735(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, a1, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

