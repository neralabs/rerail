//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_fn_pattern`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i07ee06e02e8b30df(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v48: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v86: u32;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v154: u32;
	'b5: {
		v0 = k;
		sta_u32(a5, v0, splat(4294967295u32 as u32));
		v18 = ceq_r(a2, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = sub_r(a2, splat(1u32 as u32));
			v24 = ia66e57570c54cbc9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v20, a0, a1, v23);
			sta_u32(a5, v20, v24);
			v26 = lda_u32(a5, v20);
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = orr_r(v19, v29);
			v31 = bic_r(v20, v30);
			v32 = any(&v31);
			if v32 {
				v37 = lda_u32(a5, v31);
				v38 = i5b1ae446bda286f5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v31, a0, v37);
				v40 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
				(v43, v44, v45) = (v31, 0u32, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v46 = any(&v43);
						if v46 {
							v58 = clt_r(splat(v44 as u32), v23);
							v59 = and_r(v43, v58);
							v60 = any(&v59);
							if v60 {
								'b16: {
									v66 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v44 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
									v67 = and_r(v59, v66);
									v68 = any(&v67);
									if v68 {
										v73 = and_r(v38, splat(if ((v44 < 2u32)) { u32::MAX } else { 0 }));
										v74 = bic_r(v67, v73);
										v79 = bsl_r(v67, orr_r(v45, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(bsl_r(v74, splat(v44 as u32), splat(1u32.wrapping_sub(v44) as u32)).0[r], vdupq_n_u32(31))))))), v45);
										v82 = v79;
										break 'b16;
									} else {
										v82 = v45;
										break 'b16;
									}
								}
								v83 = bic_r(v59, v30);
								v84 = any(&v83);
								if v84 {
									v86 = v44.wrapping_add(1u32);
									(v43, v44, v45) = (v83, v86, v82);
									continue 'l6;
								} else {
									v48 = v82;
									break 'b11;
								}
							} else {
								v48 = v45;
								break 'b11;
							}
						} else {
							v48 = v45;
							break 'b11;
						}
					}
					v51 = cne_r(and_r(a4, v40), splat(0u32 as u32));
					v52 = and_r(v31, v51);
					v53 = orr_r(v30, v52);
					v54 = bic_r(v31, v53);
					v55 = any(&v54);
					if v55 {
						v89 = and_r(v48, v40);
						v91 = ceq_r(v89, v40);
						v92 = and_r(v54, v91);
						v93 = bsl_r(v92, splat(0u32 as u32), splat(4294967295u32 as u32));
						v94 = orr_r(v53, v92);
						v95 = bic_r(v54, v94);
						v96 = any(&v95);
						if v96 {
							v100 = and_r(v40, mvn_r(v48));
							v103 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v108 = orr_r(v103, cne_r(and_r(v100, sub_r(v100, splat(1u32 as u32))), splat(0u32 as u32)));
							v109 = and_r(v95, v108);
							v110 = bsl_r(v109, splat(4294967295u32 as u32), v93);
							v111 = orr_r(v94, v109);
							v112 = bic_r(v95, v111);
							v113 = any(&v112);
							if v113 {
								'b26: {
									if v113 {
										(v118, v119, v120, v121) = (v112, 1u32, v110, v111);
										'l25: loop {
											v122 = lda_u32(a5, v118);
											v123 = 1u32.wrapping_add(v119);
											v125 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v122));
											v130 = lda_u32(add64(a0, cat_w(add_r(v125, splat(4u32.wrapping_mul(v123) as u32)), R([vdupq_n_u32(0); 2]))), v118);
											v131 = cne_r(v130, splat(0u32 as u32));
											v134 = and_r(v131, ceq_r(and_r(v130, splat(15u32 as u32)), v89));
											v140 = and_r(v134, ceq_r(v100, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32)).0[r], vdupq_n_u32(31))))))));
											v141 = and_r(v118, v140);
											v142 = bsl_r(v141, splat(v119 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v154 = v119.wrapping_add(1u32);
												if v145 {
													if ((v154 < 3u32)) {
														(v118, v119, v120, v121) = (v144, v154, v142, v143);
														continue 'l25;
													} else {
														(v147, v148) = (v143, v142);
														break 'b26;
													}
												} else {
													(v147, v148) = (v143, v142);
													break 'b26;
												}
											} else {
												(v147, v148) = (v143, v142);
												break 'b26;
											}
										}
									} else {
										(v147, v148) = (v111, v110);
										break 'b26;
									}
								}
								v149 = bic_r(v112, v147);
								v150 = bsl_r(v149, splat(4294967295u32 as u32), v148);
								v35 = v150;
								break 'b5;
							} else {
								v35 = v110;
								break 'b5;
							}
						} else {
							v35 = v93;
							break 'b5;
						}
					} else {
						v35 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v35 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `sk_add_shared`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i07fdd5acc1424d0f(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v11: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v41: R<2>;
	let mut v43: u64;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v118: R<4>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<4>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<4>;
	let mut v98: i64;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	v11 = k;
	v27 = a1;
	v28 = iac931384489f5fc6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<2, 4>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			i6f851eca3f66cfb2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<2, 4>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words2(v55); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<2, 4>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 2]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

/// `text_byte`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0802cc2f499376a6(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: i32;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v9 = 0i32;
		v15 = add64(a0, splat64(36u64 as u64));
		v16 = lda_u32(v15, v0);
		v17 = add64(a0, splat64(32u64 as u64));
		v18 = lda_u32(v17, v0);
		v20 = ceq_r(v16, v18);
		v21 = and_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(24u64 as u64));
			v26 = i499b887ce277fa2f(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v21, a0, v24, add64(a0, splat64(28u64 as u64)));
			sta_u32(v17, v21, v26);
			sta_u32(v15, v21, splat(0u32 as u32));
			v29 = lda_u32(v17, v21);
			v31 = ceq_r(v29, splat(0u32 as u32));
			v32 = and_r(v21, v31);
			v33 = bic_r(v21, v32);
			v34 = lda_u32(v17, v33);
			v36 = ceq_r(v34, splat(4294967295u32 as u32));
			v37 = and_r(v33, v36);
			v38 = bsl_r(v37, splat((-2i64 as i32) as u32), splat((-1i64 as i32) as u32));
			v39 = orr_r(v32, v37);
			(v42, v43) = (v39, v38);
			break 'b3;
		} else {
			(v42, v43) = (v4, splat(v9 as u32));
			break 'b3;
		}
	}
	'b6: {
		v44 = bic_r(v0, v42);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(a0, splat64(28u64 as u64)), v44);
			v49 = lda_u32(v15, v44);
			sta_u32(v15, v44, add_r(v49, splat(1u32 as u32)));
			v56 = bsl_r(v44, and_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v49).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), v43);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v43;
			break 'b6;
		}
	}
	return v59;
}

/// `phase_enc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i08177875643c8088(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v6: R<2>;
	let mut v20: i64;
	let mut v27: u64;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: R<4>;
	let mut v72: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v158: R<4>;
	let mut v161: R<4>;
	let mut v153: R<4>;
	let mut v164: R<2>;
	let mut v165: u32;
	let mut v162: R<4>;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v174: R<4>;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: i64;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v201: R<4>;
	let mut v204: R<4>;
	let mut v207: R<4>;
	let mut v210: R<4>;
	let mut v211: u64;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v229: bool;
	let mut v218: u32;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v231: R<2>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v399: R<2>;
	let mut v400: u32;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v254: R<4>;
	let mut v257: R<4>;
	let mut v401: bool;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v277: bool;
	let mut v409: R<4>;
	let mut v411: R<4>;
	let mut v412: R<2>;
	let mut v413: R<4>;
	let mut v414: R<2>;
	let mut v420: R<2>;
	let mut v421: R<4>;
	let mut v423: R<4>;
	let mut v424: R<4>;
	let mut v425: u64;
	let mut v426: u64;
	let mut v428: R<4>;
	let mut v430: R<4>;
	let mut v433: R<4>;
	let mut v434: R<4>;
	let mut v436: R<4>;
	let mut v438: R<4>;
	let mut v441: R<4>;
	let mut v442: R<4>;
	let mut v444: R<4>;
	let mut v446: R<4>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v452: R<4>;
	let mut v454: R<4>;
	let mut v457: R<4>;
	let mut v458: R<4>;
	let mut v460: R<4>;
	let mut v462: R<4>;
	let mut v465: R<4>;
	let mut v466: R<4>;
	let mut v468: R<4>;
	let mut v470: R<4>;
	let mut v473: R<4>;
	let mut v474: R<4>;
	let mut v475: u64;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: u64;
	let mut v296: u64;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<4>;
	let mut v314: R<4>;
	let mut v315: u64;
	let mut v316: R<4>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<4>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v332: R<4>;
	let mut v333: R<4>;
	let mut v335: R<4>;
	let mut v336: R<4>;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v341: R<4>;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v349: R<4>;
	let mut v350: R<4>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v356: R<4>;
	let mut v357: R<4>;
	let mut v359: R<4>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v364: R<4>;
	let mut v366: R<4>;
	let mut v370: R<4>;
	let mut v372: R<4>;
	let mut v373: R<4>;
	let mut v374: R<4>;
	let mut v375: R<4>;
	let mut v380: R<4>;
	let mut v382: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v393: u32;
	let mut v396: R<2>;
	let mut v493: u32;
	v6 = k;
	v20 = 0i64;
	v27 = 0u64;
	v35 = add64(a0, splat64(336u64 as u64));
	v36 = lda_u32(v35, v6);
	v37 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v36); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v38 = lda_u32(v35, v6);
	v39 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v38); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v40 = add64(a0, splat64(248u64 as u64));
	v42 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v43 = i8826e8a8d92e38e7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v6, v40, v42, v37);
	v45 = ceq_r(v43, splat(0u32 as u32));
	v46 = and_r(v6, v45);
	v47 = bic_r(v6, v46);
	v48 = any(&v47);
	if v48 {
		'b5: {
			v50 = fla((cx.fp as u64).wrapping_add(12544), 32);
			v52 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
			v54 = ceq_r(v52, splat(2u32 as u32));
			v55 = bic_r(v47, v54);
			v56 = mul_r(v39, splat(128u32 as u32));
			v58 = bsl_r(v55, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v56.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v59 = fla((cx.fp as u64).wrapping_add(13568), 32);
			v60 = (l64(v40)[first(&v47) & 7] as u64);
			v62 = eq64(v40, splat64(v60 as u64));
			v63 = bic_r(v47, v62);
			v64 = any(&v63);
			if v64 {
				i56e3d84f1c6f726d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v47, v40, v37, splat(0u32 as u32), v58);
				v68 = fla((cx.fp as u64).wrapping_add(42496), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(42496), &v47, 32);
				break 'b5;
			} else {
				i6a0f5c0f82cd93f0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v47, v60, v37, splat(0u32 as u32), v58);
				v72 = fla((cx.fp as u64).wrapping_add(42496), 32);
				cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(42496), &v47, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v47, 32);
			v77 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 32);
			v79 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(20u64)) as *const u8, iota(0), 32);
			v80 = sub_r(v56, v77);
			v81 = add_r(v80, splat(128u32 as u32));
			v83 = clt_r(v79, v81);
			v84 = bic_r(v47, v83);
			v85 = bsl_r(v84, v81, v79);
			v86 = ceq_r(v43, splat(6u32 as u32));
			v87 = ib29887877d4bfbb3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v47, a0, v50, splat(0u32 as u32));
			v88 = fla((cx.fp as u64).wrapping_add(48896), 32);
			cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(12544), &v47, 32);
			v90 = v86;
			v91 = and_r(v47, v90);
			v92 = ld_u32(((cx.fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
			v95 = and_r(v86, ceq_r(v92, splat(0u32 as u32)));
			v96 = and_r(v47, v95);
			v97 = bic_r(v47, v95);
			v98 = any(&v96);
			if v98 {
				v100 = fla((cx.fp as u64).wrapping_add(48912), 32);
				v101 = ld_u32(((cx.fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
				v103 = i87125214237ce6bb(Cx { fp: cx.fp.wrapping_add(51200), ..cx }, v96, a0, add_r(v101, splat(0u32 as u32)), splat(0u32 as u32));
				v106 = v103;
				break 'b8;
			} else {
				v106 = splat64(v20 as u64);
				break 'b8;
			}
		}
		'b11: {
			v107 = bsl_w(v97, splat64((0i64 as i64) as u64), v106);
			v108 = sub_r(v79, splat(1u32 as u32));
			v109 = ib29887877d4bfbb3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v47, a0, v50, v108);
			cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(12544), &v47, 32);
			v111 = ld_u32(((cx.fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
			v114 = and_r(v86, ceq_r(v111, splat(0u32 as u32)));
			v115 = and_r(v47, v114);
			v116 = bic_r(v47, v114);
			v117 = any(&v115);
			if v117 {
				v119 = fla((cx.fp as u64).wrapping_add(48912), 32);
				v120 = ld_u32(((cx.fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
				v122 = i87125214237ce6bb(Cx { fp: cx.fp.wrapping_add(51200), ..cx }, v115, a0, add_r(v120, v108), splat(0u32 as u32));
				v125 = v122;
				break 'b11;
			} else {
				v125 = splat64(v20 as u64);
				break 'b11;
			}
		}
		'b14: {
			v126 = bsl_w(v116, splat64((0i64 as i64) as u64), v125);
			v127 = cgt_r(v80, splat(0u32 as u32));
			v128 = v127;
			v129 = and_r(v47, v128);
			v130 = bic_r(v47, v128);
			v131 = any(&v129);
			if v131 {
				v134 = ib29887877d4bfbb3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v129, a0, v50, sub_r(v80, splat(1u32 as u32)));
				v137 = v134;
				break 'b14;
			} else {
				v137 = splat64(v20 as u64);
				break 'b14;
			}
		}
		'b19: {
			v138 = bsl_w(v130, splat64((0i64 as i64) as u64), v137);
			if v131 {
				'b20: {
					v140 = sub_r(v80, splat(1u32 as u32));
					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(12544), &v129, 32);
					v142 = and_r(v129, v90);
					v143 = ld_u32(((cx.fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
					v146 = and_r(v86, ceq_r(v143, splat(0u32 as u32)));
					v147 = and_r(v129, v146);
					v148 = bic_r(v129, v146);
					v149 = any(&v147);
					if v149 {
						v155 = fla((cx.fp as u64).wrapping_add(48912), 32);
						v156 = ld_u32(((cx.fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
						v158 = i87125214237ce6bb(Cx { fp: cx.fp.wrapping_add(51200), ..cx }, v147, a0, add_r(v156, v140), splat(0u32 as u32));
						v161 = v158;
						break 'b20;
					} else {
						v161 = splat64(v20 as u64);
						break 'b20;
					}
				}
				v162 = bsl_w(v148, splat64((0i64 as i64) as u64), v161);
				v152 = v162;
				break 'b19;
			} else {
				v152 = splat64(v20 as u64);
				break 'b19;
			}
		}
		v153 = bsl_w(v130, splat64((0i64 as i64) as u64), v152);
		(v164, v165) = (v47, 0u32);
		'l21: loop {
			'b26: {
				v166 = any(&v164);
				if v166 {
					v169 = clt_r(splat(v165 as u32), v43);
					v170 = and_r(v164, v169);
					v171 = any(&v170);
					if v171 {
						v174 = fla((cx.fp as u64).wrapping_add(15360), 48);
						v175 = (v165 as u64);
						v176 = v175.wrapping_mul(8u64);
						v177 = add64(v174, splat64(v176 as u64));
						v178 = i4a9ca4c596b33c8f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v170, v165, v87, v107);
						{ let i = words2(iota(0)); stj_u64(v170, v178, |j| (((cx.fp as u64).wrapping_add(15360).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v180 = fla((cx.fp as u64).wrapping_add(16896), 48);
						v181 = add64(v180, splat64(v176 as u64));
						v182 = ld_u64(((cx.fp as u64).wrapping_add(15360).wrapping_add((v176 as u64))) as *const u8, iota(0), 48);
						v183 = i4a9ca4c596b33c8f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v170, v165, v109, v126);
						v184 = i10101122b78b92ea(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v170, v182, v183, v79);
						{ let i = words2(iota(0)); stj_u64(v170, v184, |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v186 = fla((cx.fp as u64).wrapping_add(18432), 48);
						{ let i = words2(iota(0)); stj_u64(v170, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(18432).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v189 = fla((cx.fp as u64).wrapping_add(19968), 48);
						v190 = add64(v189, splat64(v176 as u64));
						v191 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let i = words2(iota(0)); stj_u64(v170, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(19968).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v193 = fla((cx.fp as u64).wrapping_add(21504), 48);
						v194 = add64(v193, splat64(v176 as u64));
						v195 = i4a9ca4c596b33c8f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v170, v165, v138, v153);
						{ let i = words2(iota(0)); stj_u64(v170, v195, |j| (((cx.fp as u64).wrapping_add(21504).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v197 = fla((cx.fp as u64).wrapping_add(23040), 48);
						v198 = add64(v197, splat64(v176 as u64));
						{ let i = words2(iota(0)); stj_u64(v170, splat64(((!0u64)) as u64), |j| (((cx.fp as u64).wrapping_add(23040).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v201 = fla((cx.fp as u64).wrapping_add(26112), 48);
						{ let i = words2(iota(0)); stj_u64(v170, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v204 = fla((cx.fp as u64).wrapping_add(24576), 48);
						{ let i = words2(iota(0)); stj_u64(v170, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(24576).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v207 = fla((cx.fp as u64).wrapping_add(27648), 48);
						{ let i = words2(iota(0)); stj_u64(v170, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v210 = fla((cx.fp as u64).wrapping_add(29184), 24);
						v211 = v175.wrapping_mul(4u64);
						{ let i = words2(iota(0)); stj_u32(v170, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(29184).wrapping_add((v211 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v214 = bic_r(v170, v46);
						v215 = any(&v214);
						if v215 {
							v218 = v165.wrapping_add(1u32);
							(v164, v165) = (v214, v218);
							continue 'l21;
						} else {
							(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
							break 'b26;
						}
					} else {
						(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
						break 'b26;
					}
				} else {
					(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
					break 'b26;
				}
			}
			'l26: loop {
				'b33: {
					v229 = any(&v221);
					if v229 {
						v234 = clt_r(v222, v85);
						v235 = and_r(v221, v234);
						v236 = any(&v235);
						if v236 {
							'b37: {
								v239 = ib29887877d4bfbb3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v235, a0, v50, v222);
								cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(12544), &v235, 32);
								v241 = and_r(v235, v90);
								v242 = ld_u32(((cx.fp as u64).wrapping_add(48896)) as *const u8, iota(0), 32);
								v245 = and_r(v86, ceq_r(v242, splat(0u32 as u32)));
								v246 = and_r(v235, v245);
								v247 = bic_r(v235, v245);
								v248 = any(&v246);
								if v248 {
									v251 = fla((cx.fp as u64).wrapping_add(48912), 32);
									v252 = ld_u32(((cx.fp as u64).wrapping_add(48912)) as *const u8, iota(0), 32);
									v254 = i87125214237ce6bb(Cx { fp: cx.fp.wrapping_add(51200), ..cx }, v246, a0, add_r(v252, v222), splat(0u32 as u32));
									v257 = v254;
									break 'b37;
								} else {
									v257 = splat64(v20 as u64);
									break 'b37;
								}
							}
							v258 = bsl_w(v247, splat64((0i64 as i64) as u64), v257);
							v259 = v239;
							v262 = sub64(v259, v258);
							v263 = eor_r(v239, v258);
							v269 = bsl_r(v235, orr_r(v223, and_r(v86, lt64s(and_r(v263, eor_r(v239, v262)), splat64((0i64 as i64) as u64)))), v223);
							(v271, v272, v273, v274, v275, v276) = (v235, 0u32, v225, v226, v227, v228);
							'l40: loop {
								'b49: {
									v277 = any(&v271);
									if v277 {
										v288 = clt_r(splat(v272 as u32), v43);
										v289 = and_r(v271, v288);
										v290 = any(&v289);
										if v290 {
											v293 = i4a9ca4c596b33c8f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v289, v272, v239, v258);
											v294 = fla((cx.fp as u64).wrapping_add(18432), 48);
											v295 = (v272 as u64);
											v296 = v295.wrapping_mul(8u64);
											v297 = add64(v294, splat64(v296 as u64));
											v298 = ld_u64(((cx.fp as u64).wrapping_add(18432).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v300 = lt64s(v293, v298);
											v301 = bic_r(v289, v300);
											v302 = ld_u64(((cx.fp as u64).wrapping_add(18432).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v289, bsl_w(v301, v302, v293), |j| (((cx.fp as u64).wrapping_add(18432).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v305 = fla((cx.fp as u64).wrapping_add(19968), 48);
											v306 = add64(v305, splat64(v296 as u64));
											v307 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v309 = lt64s(v307, v293);
											v310 = bic_r(v289, v309);
											v311 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v289, bsl_w(v310, v311, v293), |j| (((cx.fp as u64).wrapping_add(19968).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v314 = fla((cx.fp as u64).wrapping_add(29184), 24);
											v315 = v295.wrapping_mul(4u64);
											v316 = add64(v314, splat64(v315 as u64));
											v317 = ceq_r(v224, R([vdupq_n_u32(0); 2]));
											v318 = v317;
											v319 = bic_r(v289, v318);
											v320 = fla((cx.fp as u64).wrapping_add(21504), 48);
											v321 = add64(v320, splat64(v296 as u64));
											v322 = ld_u64(((cx.fp as u64).wrapping_add(21504).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v325 = orr_r(v317, ne64(v293, v322));
											v326 = bic_r(v289, v325);
											v327 = bsl_r(v326, splat(0u32 as u32), splat(1u32 as u32));
											v328 = ld_u32(((cx.fp as u64).wrapping_add(29184).wrapping_add((v315 as u64))) as *const u8, iota(0), 24);
											{ let i = words2(iota(0)); stj_u32(v289, add_r(v328, v327), |j| (((cx.fp as u64).wrapping_add(29184).wrapping_add((v315 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v289, v293, |j| (((cx.fp as u64).wrapping_add(21504).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v332 = fla((cx.fp as u64).wrapping_add(33536), 16);
											v333 = fla((cx.fp as u64).wrapping_add(15360), 48);
											v335 = ld_u64(((cx.fp as u64).wrapping_add(15360).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v336 = fla((cx.fp as u64).wrapping_add(16896), 48);
											v338 = ld_u64(((cx.fp as u64).wrapping_add(16896).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											v339 = fla((cx.fp as u64).wrapping_add(34048), 16);
											i1ce5e38078a5733d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v289, v293, v335, v222, v338);
											v341 = fla((cx.fp as u64).wrapping_add(41984), 16);
											cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(41984), &v289, 16);
											cpyb((cx.fp as u64).wrapping_add(33536), (cx.fp as u64).wrapping_add(34048), &v289, 16);
											v344 = fla((cx.fp as u64).wrapping_add(34560), 16);
											v345 = fla((cx.fp as u64).wrapping_add(23040), 48);
											v346 = add64(v345, splat64(v296 as u64));
											v347 = ld_u64(((cx.fp as u64).wrapping_add(23040).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v289, v347, |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v349 = fla((cx.fp as u64).wrapping_add(34568), 16);
											v350 = fla((cx.fp as u64).wrapping_add(26112), 48);
											v351 = add64(v350, splat64(v296 as u64));
											v352 = ld_u64(((cx.fp as u64).wrapping_add(26112).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v289, v352, |j| (((cx.fp as u64).wrapping_add(34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v354 = fla((cx.fp as u64).wrapping_add(35072), 16);
											v355 = fla((cx.fp as u64).wrapping_add(24576), 48);
											v356 = add64(v355, splat64(v296 as u64));
											v357 = ld_u64(((cx.fp as u64).wrapping_add(24576).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v289, v357, |j| (((cx.fp as u64).wrapping_add(35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v359 = fla((cx.fp as u64).wrapping_add(35080), 16);
											v360 = fla((cx.fp as u64).wrapping_add(27648), 48);
											v361 = add64(v360, splat64(v296 as u64));
											v362 = ld_u64(((cx.fp as u64).wrapping_add(27648).wrapping_add((v296 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v289, v362, |j| (((cx.fp as u64).wrapping_add(35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v364 = fla((cx.fp as u64).wrapping_add(35584), 16);
											i24d9531a6fb28db0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v289, v344, v332);
											v366 = fla((cx.fp as u64).wrapping_add(38912), 16);
											cpyb((cx.fp as u64).wrapping_add(35584), (cx.fp as u64).wrapping_add(38912), &v289, 16);
											cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(35584), &v289, 16);
											v370 = ld_u64(((cx.fp as u64).wrapping_add(35584).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v372 = ld_u64(((cx.fp as u64).wrapping_add(35584).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v373 = bsl_w(v289, v370, v273);
											v374 = bsl_w(v289, v372, v274);
											v375 = fla((cx.fp as u64).wrapping_add(36096), 16);
											i68fff89bdf0423e8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v289, v354, v332);
											cpyb((cx.fp as u64).wrapping_add(36096), (cx.fp as u64).wrapping_add(38912), &v289, 16);
											cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(36096), &v289, 16);
											v380 = ld_u64(((cx.fp as u64).wrapping_add(36096).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v382 = ld_u64(((cx.fp as u64).wrapping_add(36096).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v383 = bsl_w(v289, v380, v275);
											v384 = bsl_w(v289, v382, v276);
											{ let i = words2(iota(0)); stj_u64(v289, v373, |j| (((cx.fp as u64).wrapping_add(23040).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v289, v374, |j| (((cx.fp as u64).wrapping_add(26112).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v289, v383, |j| (((cx.fp as u64).wrapping_add(24576).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v289, v384, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v389 = bic_r(v289, v46);
											v390 = any(&v389);
											if v390 {
												v393 = v272.wrapping_add(1u32);
												(v271, v272, v273, v274, v275, v276) = (v389, v393, v373, v374, v383, v384);
												continue 'l40;
											} else {
												(v279, v280, v281, v282) = (v373, v374, v383, v384);
												break 'b49;
											}
										} else {
											(v279, v280, v281, v282) = (v273, v274, v275, v276);
											break 'b49;
										}
									} else {
										(v279, v280, v281, v282) = (v273, v274, v275, v276);
										break 'b49;
									}
								}
								v283 = bic_r(v235, v46);
								v284 = bsl_r(v283, splat(if true { u32::MAX } else { 0 }), v224);
								v285 = any(&v283);
								if v285 {
									v396 = add_r(v222, splat(1u32 as u32));
									(v221, v222, v223, v224, v225, v226, v227, v228) = (v283, v396, v269, v284, v279, v280, v281, v282);
									continue 'l26;
								} else {
									v231 = v269;
									break 'b33;
								}
							}
						} else {
							v231 = v223;
							break 'b33;
						}
					} else {
						v231 = v223;
						break 'b33;
					}
				}
				(v399, v400) = (v47, 0u32);
				'l36: loop {
					v401 = any(&v399);
					if v401 {
						v404 = clt_r(splat(v400 as u32), v43);
						v405 = and_r(v399, v404);
						v406 = any(&v405);
						if v406 {
							'b50: {
								v409 = fla((cx.fp as u64).wrapping_add(37376), 104);
								cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 104), l64(v40), &v405, 104);
								v411 = fla((cx.fp as u64).wrapping_add(37412), 104);
								v412 = ld_u32(((cx.fp as u64).wrapping_add(37412)) as *const u8, iota(0), 104);
								v413 = fla((cx.fp as u64).wrapping_add(37464), 104);
								v414 = ld_u32(((cx.fp as u64).wrapping_add(37464)) as *const u8, iota(0), 104);
								v420 = add_r(v412, mul_r(add_r(mul_r(add_r(mul_r(v37, v414), v39), splat(6u32 as u32)), splat(v400 as u32)), splat(64u32 as u32)));
								v421 = lda_u64(v40, v405);
								v423 = add64(v421, cat_w(v420, R([vdupq_n_u32(0); 2])));
								v424 = fla((cx.fp as u64).wrapping_add(18432), 48);
								v425 = (v400 as u64);
								v426 = v425.wrapping_mul(8u64);
								v428 = ld_u64(((cx.fp as u64).wrapping_add(18432).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v423, v405, v428);
								v430 = lda_u64(v40, v405);
								v433 = add64(v430, cat_w(add_r(v420, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
								v434 = fla((cx.fp as u64).wrapping_add(19968), 48);
								v436 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v433, v405, v436);
								v438 = lda_u64(v40, v405);
								v441 = add64(v438, cat_w(add_r(v420, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
								v442 = fla((cx.fp as u64).wrapping_add(23040), 48);
								v444 = ld_u64(((cx.fp as u64).wrapping_add(23040).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v441, v405, v444);
								v446 = lda_u64(v40, v405);
								v449 = add64(v446, cat_w(add_r(v420, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
								v450 = fla((cx.fp as u64).wrapping_add(26112), 48);
								v452 = ld_u64(((cx.fp as u64).wrapping_add(26112).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v449, v405, v452);
								v454 = lda_u64(v40, v405);
								v457 = add64(v454, cat_w(add_r(v420, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
								v458 = fla((cx.fp as u64).wrapping_add(24576), 48);
								v460 = ld_u64(((cx.fp as u64).wrapping_add(24576).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v457, v405, v460);
								v462 = lda_u64(v40, v405);
								v465 = add64(v462, cat_w(add_r(v420, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
								v466 = fla((cx.fp as u64).wrapping_add(27648), 48);
								v468 = ld_u64(((cx.fp as u64).wrapping_add(27648).wrapping_add((v426 as u64))) as *const u8, iota(0), 48);
								sta_u64(v465, v405, v468);
								v470 = lda_u64(v40, v405);
								v473 = add64(v470, cat_w(add_r(v420, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
								v474 = fla((cx.fp as u64).wrapping_add(29184), 24);
								v475 = v425.wrapping_mul(4u64);
								v477 = ld_u32(((cx.fp as u64).wrapping_add(29184).wrapping_add((v475 as u64))) as *const u8, iota(0), 24);
								v478 = (v400 == 0u32);
								if v478 {
									v481 = bsl_r(v405, v231, splat(if v478 { u32::MAX } else { 0 }));
									v484 = v481;
									break 'b50;
								} else {
									v484 = splat(if v478 { u32::MAX } else { 0 });
									break 'b50;
								}
							}
							v485 = v484;
							v486 = bic_r(v405, v485);
							sta_u32(v473, v405, orr_r(v477, bsl_r(v486, splat(0u32 as u32), splat(65536u32 as u32))));
							v490 = bic_r(v405, v46);
							v491 = any(&v490);
							if v491 {
								v493 = v400.wrapping_add(1u32);
								(v399, v400) = (v490, v493);
								continue 'l36;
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
	} else {
		return ;
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0828ed2196743859(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = ideb7652fce77c6de(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = i2a778c0558adeb52(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a6, v44);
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

/// `enc_sample_wraps`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i084f228216b4484b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v26: bool;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v38: u32;
	let mut v30: bool;
	let mut v31: u32;
	let mut v33: bool;
	let mut v34: bool;
	let mut v63: bool;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v59: u32;
	let mut v61: bool;
	let mut v79: u32;
	let mut v64: bool;
	let mut v66: u32;
	let mut v69: u32;
	let mut v74: u32;
	'b4: {
		v2 = k;
		v15 = a0.wrapping_add(248u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v19, v20) = (0u32, false);
			'l3: loop {
				'b7: {
					v21 = v19.checked_div(128u32).unwrap_or(0);
					v22 = v21.wrapping_mul(128u32);
					v23 = v19.wrapping_add(256u32);
					v24 = (v23 < a2);
					if v24 {
						v38 = v23;
						break 'b7;
					} else {
						v38 = a2;
						break 'b7;
					}
				}
				'b11: {
					if ((v22 < v38)) {
						(v30, v31) = (v20, v21);
						'l10: loop {
							'b16: {
								if v30 {
									v63 = v30;
									break 'b16;
								} else {
									v44 = (cx.fp as u64).wrapping_add(13312);
									core::ptr::copy((v15 as u64) as *const u8, (v44 as u64) as *mut u8, 104);
									v46 = (cx.fp as u64).wrapping_add(13348);
									v47 = (((v46 as u64)) as *const u32).read_unaligned();
									v48 = (cx.fp as u64).wrapping_add(13400);
									v49 = (((v48 as u64)) as *const u32).read_unaligned();
									v59 = (((v16.wrapping_add(((v47.wrapping_add(a1.wrapping_mul(v49).wrapping_add(v31).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(64u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v61 = (v59.wrapping_shr(16u32 as u32) != 0u32);
									v63 = v61;
									break 'b16;
								}
							}
							v64 = any(&v2);
							if v64 {
								v66 = v31.wrapping_add(1u32);
								if v64 {
									'b27: {
										v69 = v66.wrapping_mul(128u32);
										if v24 {
											v74 = v23;
											break 'b27;
										} else {
											v74 = a2;
											break 'b27;
										}
									}
									if ((v69 < v74)) {
										(v30, v31) = (v63, v66);
										continue 'l10;
									} else {
										v33 = v63;
										break 'b11;
									}
								} else {
									v33 = v63;
									break 'b11;
								}
							} else {
								v33 = v63;
								break 'b11;
							}
						}
					} else {
						v33 = v20;
						break 'b11;
					}
				}
				v34 = any(&v2);
				if v34 {
					v79 = v19.wrapping_add(2048u32);
					if v34 {
						if ((v79 < a2)) {
							(v19, v20) = (v79, v33);
							continue 'l3;
						} else {
							v26 = v33;
							break 'b4;
						}
					} else {
						v26 = v33;
						break 'b4;
					}
				} else {
					v26 = v33;
					break 'b4;
				}
			}
		} else {
			v26 = false;
			break 'b4;
		}
	}
	return v26;
}

/// `desc_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i086252ce4ef6a211(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = R(core::array::from_fn(|r| vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1))));
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
				v33 = lda_u32(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i84be5048195a8a43(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `refs_header`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i092e9233c01c53b9(cx: Cx) {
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
	ie8c953ffd7929c3d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_pscan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i09618ab893861cda(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i45c9d6fdf2a1a5f4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_gate`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0a5aac1800b33b1b(cx: Cx) {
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
	ib44470ea848ac697(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ukl_tg_exclusive_max`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0a7efba1a13bd92e(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v44: u32;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v76: R<2>;
	let mut v77: u32;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v94: u32;
	let mut v96: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	(v14, v15) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v16 = { let v = words2(v14); let l = words2(splat(v15 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
			v17 = iota(cx.lid0 % 32);
			v19 = cge_r(v17, splat(v15 as u32));
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, v14, v16);
			v22 = cge_r(v10, splat(v15 as u32));
			v25 = and_r(v22, cgt_r(v21, v14));
			v26 = and_r(v1, v25);
			v27 = bsl_r(v26, v21, v14);
			v28 = any(&v1);
			if v28 {
				v44 = v15.wrapping_shl(1u32 as u32);
				if v28 {
					if ((v44 < 8u32)) {
						(v14, v15) = (v27, v44);
						continue 'l1;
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
		'b11: {
			v30 = { let v = words2(v27); let l = words2(splat(1u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
			v32 = cge_r(v17, splat(1u32 as u32));
			v33 = bic_r(v1, v32);
			v34 = bsl_r(v33, v27, v30);
			v36 = ceq_r(v10, splat(0u32 as u32));
			v37 = and_r(v1, v36);
			v38 = bsl_r(v37, splat(0u32 as u32), v34);
			v40 = ceq_r(v10, splat(7u32 as u32));
			v41 = and_r(v1, v40);
			v42 = any(&v41);
			if v42 {
				{ let i = words2(v11); stj_u32(v41, v27, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v12)) {
				(v61, v62, v63) = (0u32, splat(0u32 as u32), 0u32);
				'l14: loop {
					'b18: {
						v67 = (((a3.wrapping_add((((v61 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v68 = clt_r(splat(v61 as u32), v11);
						v71 = and_r(v68, cgt_r(splat(v67 as u32), v62));
						v72 = and_r(v1, v71);
						v73 = bsl_r(v72, splat(v67 as u32), v62);
						if ((v67 > v63)) {
							v94 = v67;
							break 'b18;
						} else {
							v94 = v63;
							break 'b18;
						}
					}
					if v28 {
						v96 = v61.wrapping_add(1u32);
						if v28 {
							if ((v96 < v12)) {
								(v61, v62, v63) = (v96, v73, v94);
								continue 'l14;
							} else {
								(v76, v77) = (v73, v94);
								break 'b15;
							}
						} else {
							(v76, v77) = (v73, v94);
							break 'b15;
						}
					} else {
						(v76, v77) = (v73, v94);
						break 'b15;
					}
				}
			} else {
				(v76, v77) = (splat(0u32 as u32), 0u32);
				break 'b15;
			}
		}
		v79 = fla((cx.fp as u64).wrapping_add(2816), 8);
		v81 = cgt_r(v76, v38);
		v82 = bic_r(v1, v81);
		{ let i = words2(iota(0)); stj_u32(v1, bsl_r(v82, v38, v76), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v85 = fla((cx.fp as u64).wrapping_add(2820), 8);
		{ let i = words2(iota(0)); stj_u32(v1, splat(v77 as u32), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v87 = fla((cx.fp as u64).wrapping_add(3584), 8);
		cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v1, 8);
		return ;
	}
}

/// `consolidate_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0ab6b8cf400a06e0(cx: Cx) {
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
	ibd7897b0c43971ca(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_passes_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0ae8807c92344c29(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		ie6c0bb9264eb0079(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v18, v15);
		v21 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `plan_lines_fold_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b1ea161ccce3ab9(cx: Cx) {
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
	i464d5af3b2e9b7ee(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_settled`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b27ae2e8c732ddf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v0: R<2>;
	let mut v17: u32;
	let mut v23: u32;
	let mut v30: u32;
	let mut v36: u32;
	let mut v46: u32;
	let mut v48: bool;
	let mut v50: bool;
	let mut v58: bool;
	let mut v56: bool;
	let mut v66: bool;
	let mut v69: bool;
	let mut v63: bool;
	let mut v61: bool;
	let mut v76: u32;
	let mut v77: bool;
	let mut v80: bool;
	let mut v64: i32;
	let mut v52: i32;
	let mut v81: i32;
	let mut v83: u32;
	'b3: {
		v0 = k;
		v17 = 8u32.wrapping_mul(a2);
		v23 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v23).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v36 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v30 == 4294967295u32)) {
			v46 = 4294967295u32;
			break 'b3;
		} else {
			if ((v30.checked_div(8u32).unwrap_or(0) != a3)) {
				v46 = 4294967295u32;
				break 'b3;
			} else {
				'b20: {
					if ((a4 == 4u32)) {
						'b12: {
							v48 = (v36 == 5u32);
							if v48 {
								v58 = v48;
								break 'b12;
							} else {
								v56 = (v36 == 6u32);
								v58 = v56;
								break 'b12;
							}
						}
						'b18: {
							if v58 {
								v63 = v58;
								break 'b18;
							} else {
								v61 = (v36 == 7u32);
								v63 = v61;
								break 'b18;
							}
						}
						v64 = (v63 as i32);
						v52 = v64;
						break 'b20;
					} else {
						'b13: {
							v50 = (a4 == 3u32);
							if v50 {
								v66 = (v36 == 0u32);
								v69 = v66;
								break 'b13;
							} else {
								v69 = v50;
								break 'b13;
							}
						}
						'b19: {
							if v69 {
								v76 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
								v77 = (v76 == 0u32);
								v80 = v77;
								break 'b19;
							} else {
								v80 = v69;
								break 'b19;
							}
						}
						v81 = (v80 as i32);
						v52 = v81;
						break 'b20;
					}
				}
				if ((v52 != 0)) {
					v83 = v30.checked_rem(8u32).unwrap_or(0);
					v46 = v83;
					break 'b3;
				} else {
					v46 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v46;
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b2cf1fca4576c71(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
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
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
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
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v66 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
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
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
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
								v142 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b434530b43b987a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<4>;
	let mut v43: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	'b3: {
		v0 = k;
		v9 = add64(a1, splat64(24u64 as u64));
		v10 = lda_u64(v9, v0);
		v11 = add64(a1, splat64(32u64 as u64));
		v12 = lda_u64(v11, v0);
		v13 = if415fbe86887d4b9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10, v12, a2);
		v14 = lda_u64(v9, v0);
		v15 = lda_u64(v11, v0);
		v16 = add64(a0, splat64(180u64 as u64));
		v17 = lda_u32(v16, v0);
		v18 = i33371c578793892a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v17, v13);
		v19 = fla((cx.fp as u64).wrapping_add(24320), 80);
		v20 = (l64(a0)[first(&v0) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v18);
			v27 = fla((cx.fp as u64).wrapping_add(36352), 80);
			cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(36352), &v0, 80);
			break 'b3;
		} else {
			i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, v20, v18);
			v31 = fla((cx.fp as u64).wrapping_add(36352), 80);
			cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(36352), &v0, 80);
			break 'b3;
		}
	}
	'b6: {
		v34 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, v19, v13, splat(2u32 as u32));
		v35 = lda_u32(v16, v0);
		v36 = i33371c578793892a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v35, v13);
		if v24 {
			ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v36);
			v39 = fla((cx.fp as u64).wrapping_add(36352), 80);
			cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(36352), &v0, 80);
			break 'b6;
		} else {
			i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, v20, v36);
			v43 = fla((cx.fp as u64).wrapping_add(36352), 80);
			cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(36352), &v0, 80);
			break 'b6;
		}
	}
	v46 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, v19, v13, splat(3u32 as u32));
	v47 = i87fe8a0b67294977(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v14, v15, v34, v46);
	return v47;
}

/// `replaced_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b77f00705acf53c(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v146: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v75: R<2>;
	let mut v154: R<2>;
	let mut v196: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v156: u32;
	let mut v161: u64;
	let mut v162: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v95: R<2>;
	let mut v157: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v101: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v175: u32;
	let mut v218: R<2>;
	let mut v103: R<2>;
	let mut v143: R<2>;
	let mut v224: R<4>;
	let mut v228: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v105: R<2>;
	let mut v106: u32;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v237: bool;
	let mut v313: R<2>;
	let mut v306: R<4>;
	let mut v308: R<4>;
	let mut v311: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v231: R<2>;
	let mut v315: R<2>;
	let mut v316: u32;
	let mut v317: R<2>;
	let mut v135: u32;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v318: bool;
	let mut v254: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v260: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v403: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v262: R<2>;
	let mut v302: R<2>;
	let mut v405: u32;
	let mut v410: R<2>;
	let mut v412: u64;
	let mut v413: R<2>;
	let mut v333: R<4>;
	let mut v335: R<4>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v264: R<2>;
	let mut v265: u32;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v280: u64;
	let mut v281: R<2>;
	let mut v406: R<2>;
	let mut v407: R<4>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v270: R<4>;
	let mut v272: R<4>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v426: u32;
	let mut v349: R<2>;
	let mut v294: u32;
	let mut v355: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v357: R<2>;
	let mut v397: u32;
	let mut v359: R<2>;
	let mut v360: u32;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v375: u64;
	let mut v376: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<4>;
	let mut v365: R<4>;
	let mut v367: R<4>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v389: u32;
	'b5: {
		v2 = k;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 2]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((cx.fp as u64).wrapping_add(7680), 368);
									v62 = fla((cx.fp as u64).wrapping_add(19456), 368);
									id5dceb842ba10d1c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v40, a0, splat(a1 as u32), a2, a3, a5);
									v64 = fla((cx.fp as u64).wrapping_add(62976), 368);
									cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(62976), &v40, 368);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(19456), &v40, 368);
									v67 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v40, v61);
									(v70, v71, v72) = (v40, v67, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v73 = any(&v70);
											if v73 {
												v81 = cne_r(v71, splat(4294967295u32 as u32));
												v82 = and_r(v70, v81);
												v83 = any(&v82);
												if v83 {
													'b45: {
														v86 = ic77ccf51a5575a68(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v82, a0, a1, v71, a2, a3, a5);
														v87 = v86;
														v88 = and_r(v82, v87);
														v89 = any(&v88);
														if v89 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v89 {
																			if ((0u32 < a4)) {
																				(v105, v106) = (v88, 0u32);
																				'l69: loop {
																					v107 = add_r(a7, v72);
																					v108 = i43e89cb472cf4ee5(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v105, a0, splat(a1 as u32), v71);
																					v109 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v105, a0, v108);
																					v111 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v105, 80);
																					v113 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v105, v109, v71, splat(v106 as u32));
																					id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v105, a6, v107, v106, v113);
																					v115 = bic_r(v105, v29);
																					v116 = any(&v115);
																					if v116 {
																						v135 = v106.wrapping_add(1u32);
																						if v116 {
																							if ((v135 < a4)) {
																								(v105, v106) = (v115, v135);
																								continue 'l69;
																							} else {
																								break 'b63;
																							}
																						} else {
																							break 'b63;
																						}
																					} else {
																						break 'b63;
																					}
																				}
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																	v118 = bic_r(v88, v29);
																	v119 = add_r(a7, v72);
																	v121 = (((base_on(&v118, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v122 = mul_r(splat(4u32 as u32), v119);
																	{ let i = words2(v122); stj_u32(v118, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v121 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v118, a6, v119, (-1i64 as i32));
																	v101 = v118;
																	break 'b54;
																} else {
																	v101 = v88;
																	break 'b54;
																}
															}
															v103 = bsl_r(v101, add_r(v72, splat(1u32 as u32)), v72);
															v95 = v103;
															break 'b45;
														} else {
															v95 = v72;
															break 'b45;
														}
													}
													v96 = bic_r(v82, v29);
													v97 = any(&v96);
													if v97 {
														v143 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v96, v61);
														(v70, v71, v72) = (v96, v143, v95);
														continue 'l18;
													} else {
														v75 = v95;
														break 'b31;
													}
												} else {
													v75 = v72;
													break 'b31;
												}
											} else {
												v75 = v72;
												break 'b31;
											}
										}
										v76 = bic_r(v40, v29);
										v77 = bsl_r(v76, v75, splat(0u32 as u32));
										v78 = orr_r(v29, v76);
										(v49, v50) = (v78, v77);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				v146 = (a1 == 4294967295u32);
				if v146 {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v156 = 0u32;
										'l39: loop {
											v157 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a2, a3, v156);
											id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a6, a7, v156, v157);
											if v52 {
												v175 = v156.wrapping_add(1u32);
												if v52 {
													if ((v175 < a4)) {
														v156 = v175;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v161 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v162 = mul_r(splat(4u32 as u32), a7);
							{ let i = words2(v162); stj_u32(v51, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v161 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v154 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v154;
					break 'b5;
				} else {
					if v52 {
						v183 = fla((cx.fp as u64).wrapping_add(7424), 368);
						v184 = fla((cx.fp as u64).wrapping_add(19200), 368);
						id5dceb842ba10d1c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a0, splat(a1 as u32), a2, a3, a5);
						v186 = fla((cx.fp as u64).wrapping_add(62976), 368);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(62976), &v51, 368);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(19200), &v51, 368);
						v189 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, v183);
						(v192, v193, v194, v195) = (v51, v189, v50, v49);
						'l28: loop {
							'b42: {
								v196 = any(&v192);
								if v196 {
									v204 = cne_r(v193, splat(4294967295u32 as u32));
									v205 = and_r(v192, v204);
									v206 = any(&v205);
									if v206 {
										v209 = ic77ccf51a5575a68(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v205, a0, a1, v193, a2, a3, a4);
										v210 = v209;
										v211 = and_r(v205, v210);
										v212 = bsl_r(v211, splat(0u32 as u32), v194);
										v213 = orr_r(v195, v211);
										v214 = bic_r(v205, v213);
										v215 = any(&v214);
										if v215 {
											v218 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v214, v183);
											(v192, v193, v194, v195) = (v214, v218, v212, v213);
											continue 'l28;
										} else {
											(v198, v199) = (v213, v212);
											break 'b42;
										}
									} else {
										(v198, v199) = (v195, v194);
										break 'b42;
									}
								} else {
									(v198, v199) = (v195, v194);
									break 'b42;
								}
							}
							v200 = bic_r(v51, v198);
							v201 = any(&v200);
							if v201 {
								'b77: {
									if ((a5 > 0u32)) {
										v224 = fla((cx.fp as u64).wrapping_add(31232), 368);
										id5dceb842ba10d1c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a0, splat(a1 as u32), a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(62976), &v200, 368);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(31232), &v200, 368);
										v228 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, v183);
										(v234, v235, v236) = (v200, v228, splat(0u32 as u32));
										'l66: loop {
											v237 = any(&v234);
											if v237 {
												v240 = cne_r(v235, splat(4294967295u32 as u32));
												v241 = and_r(v234, v240);
												v242 = any(&v241);
												if v242 {
													'b91: {
														v245 = ic77ccf51a5575a68(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v241, a0, a1, v235, a2, a3, a5);
														v246 = v245;
														v247 = and_r(v241, v246);
														v248 = any(&v247);
														if v248 {
															'b99: {
																if ((a6 != 0u64)) {
																	'b109: {
																		if v248 {
																			if ((0u32 < a4)) {
																				(v264, v265) = (v247, 0u32);
																				'l112: loop {
																					v266 = add_r(a7, v236);
																					v267 = i43e89cb472cf4ee5(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v264, a0, splat(a1 as u32), v235);
																					v268 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v264, a0, v267);
																					v270 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v264, 80);
																					v272 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v264, v268, v235, splat(v265 as u32));
																					id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v264, a6, v266, v265, v272);
																					v274 = bic_r(v264, v198);
																					v275 = any(&v274);
																					if v275 {
																						v294 = v265.wrapping_add(1u32);
																						if v275 {
																							if ((v294 < a4)) {
																								(v264, v265) = (v274, v294);
																								continue 'l112;
																							} else {
																								break 'b109;
																							}
																						} else {
																							break 'b109;
																						}
																					} else {
																						break 'b109;
																					}
																				}
																			} else {
																				break 'b109;
																			}
																		} else {
																			break 'b109;
																		}
																	}
																	v277 = bic_r(v247, v198);
																	v278 = add_r(a7, v236);
																	v280 = (((base_on(&v277, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v281 = mul_r(splat(4u32 as u32), v278);
																	{ let i = words2(v281); stj_u32(v277, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v280 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v277, a6, v278, (-1i64 as i32));
																	v260 = v277;
																	break 'b99;
																} else {
																	v260 = v247;
																	break 'b99;
																}
															}
															v262 = bsl_r(v260, add_r(v236, splat(1u32 as u32)), v236);
															v254 = v262;
															break 'b91;
														} else {
															v254 = v236;
															break 'b91;
														}
													}
													v255 = bic_r(v241, v198);
													v256 = any(&v255);
													if v256 {
														v302 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v255, v183);
														(v234, v235, v236) = (v255, v302, v254);
														continue 'l66;
													} else {
														v231 = v254;
														break 'b77;
													}
												} else {
													v231 = v236;
													break 'b77;
												}
											} else {
												v231 = v236;
												break 'b77;
											}
										}
									} else {
										'b72: {
											if v146 {
												v313 = splat(0u32 as u32);
												break 'b72;
											} else {
												v306 = fla((cx.fp as u64).wrapping_add(49920), 80);
												ieacb9f3658d5a15c(Cx { fp: cx.fp.wrapping_add(53248), ..cx }, v200, a0, a1);
												v308 = fla((cx.fp as u64).wrapping_add(61952), 80);
												cpyb((cx.fp as u64).wrapping_add(49920), (cx.fp as u64).wrapping_add(61952), &v200, 80);
												v311 = ld_u32(((cx.fp as u64).wrapping_add(49920).wrapping_add(48u64)) as *const u8, iota(0), 80);
												v313 = v311;
												break 'b72;
											}
										}
										(v315, v316, v317) = (v200, 0u32, splat(0u32 as u32));
										'l78: loop {
											v318 = any(&v315);
											if v318 {
												v321 = clt_r(splat(v316 as u32), v313);
												v322 = and_r(v315, v321);
												v323 = any(&v322);
												if v323 {
													'b111: {
														v326 = i874434a4bcf82a24(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v322, a0, a1, v316);
														v327 = cne_r(v326, splat(4294967295u32 as u32));
														v328 = v327;
														v329 = and_r(v322, v328);
														v330 = any(&v329);
														if v330 {
															v333 = fla((cx.fp as u64).wrapping_add(50432), 80);
															i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v329, a0, v326);
															v335 = fla((cx.fp as u64).wrapping_add(62464), 80);
															cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v329, 80);
															v337 = ib33bad4290825e00(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v329, splat64(a0 as u64), splat(a1 as u32), v326, v333, splat(v316 as u32));
															v338 = bsl_r(v329, v337, v327);
															v341 = v338;
															break 'b111;
														} else {
															v341 = v327;
															break 'b111;
														}
													}
													'b123: {
														v342 = v341;
														v343 = and_r(v322, v342);
														v344 = any(&v343);
														if v344 {
															'b130: {
																if ((a6 != 0u64)) {
																	'b137: {
																		if v344 {
																			if ((0u32 < a4)) {
																				(v359, v360) = (v343, 0u32);
																				'l138: loop {
																					v361 = add_r(a7, v317);
																					v362 = i43e89cb472cf4ee5(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v359, a0, splat(a1 as u32), splat(v316 as u32));
																					v363 = fla((cx.fp as u64).wrapping_add(50432), 80);
																					i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v359, a0, v362);
																					v365 = fla((cx.fp as u64).wrapping_add(62464), 80);
																					cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v359, 80);
																					v367 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v359, v363, splat(v316 as u32), splat(v360 as u32));
																					id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v359, a6, v361, v360, v367);
																					v369 = bic_r(v359, v198);
																					v370 = any(&v369);
																					if v370 {
																						v389 = v360.wrapping_add(1u32);
																						if v370 {
																							if ((v389 < a4)) {
																								(v359, v360) = (v369, v389);
																								continue 'l138;
																							} else {
																								break 'b137;
																							}
																						} else {
																							break 'b137;
																						}
																					} else {
																						break 'b137;
																					}
																				}
																			} else {
																				break 'b137;
																			}
																		} else {
																			break 'b137;
																		}
																	}
																	v372 = bic_r(v343, v198);
																	v373 = add_r(a7, v317);
																	v375 = (((base_on(&v372, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v376 = mul_r(splat(4u32 as u32), v373);
																	{ let i = words2(v376); stj_u32(v372, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v375 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v372, a6, v373, (-1i64 as i32));
																	v355 = v372;
																	break 'b130;
																} else {
																	v355 = v343;
																	break 'b130;
																}
															}
															v357 = bsl_r(v355, add_r(v317, splat(1u32 as u32)), v317);
															v349 = v357;
															break 'b123;
														} else {
															v349 = v317;
															break 'b123;
														}
													}
													v350 = bic_r(v322, v198);
													v351 = any(&v350);
													if v351 {
														v397 = v316.wrapping_add(1u32);
														(v315, v316, v317) = (v350, v397, v349);
														continue 'l78;
													} else {
														v231 = v349;
														break 'b77;
													}
												} else {
													v231 = v317;
													break 'b77;
												}
											} else {
												v231 = v317;
												break 'b77;
											}
										}
									}
								}
								'b94: {
									if ((a6 != 0u64)) {
										'b104: {
											if v201 {
												if ((0u32 < a4)) {
													v405 = 0u32;
													'l110: loop {
														v406 = add_r(a7, v231);
														v407 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a2, a3, v405);
														id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a6, v406, v405, v407);
														if v201 {
															v426 = v405.wrapping_add(1u32);
															if v201 {
																if ((v426 < a4)) {
																	v405 = v426;
																	continue 'l110;
																} else {
																	break 'b104;
																}
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
												} else {
													break 'b104;
												}
											} else {
												break 'b104;
											}
										}
										v410 = add_r(a7, v231);
										v412 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v413 = mul_r(splat(4u32 as u32), v410);
										{ let i = words2(v413); stj_u32(v200, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v412 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v200, a6, v410, (1i64 as i32));
										break 'b94;
									} else {
										break 'b94;
									}
								}
								v403 = bsl_r(v200, add_r(v231, splat(1u32 as u32)), v199);
								v44 = v403;
								break 'b5;
							} else {
								v44 = v199;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b9201c704cdb154(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b3: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i185960f8fc1070ab(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = (v23 as u32);
		if ((v24 != 255u32)) {
			v29 = splat(v24 as u32);
			break 'b3;
		} else {
			(v31, v32, v33) = (v0, v0, splat(v14 as u32));
			'l4: loop {
				v34 = any(&v31);
				if v34 {
					v36 = iota(cx.lid0 % 32);
					v37 = (words2(v36)[first(&v31) & 7] as u32);
					v39 = ceq_r(v36, splat(v37 as u32));
					v40 = and_r(v31, v39);
					v41 = i2a778c0558adeb52(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v40, a0, a1, a2, a6, a7);
					v42 = bsl_r(v40, splat(v41 as u32), v33);
					v43 = bic_r(v31, v40);
					(v31, v32, v33) = (v43, v40, v42);
					continue 'l4;
				} else {
					v29 = v33;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

