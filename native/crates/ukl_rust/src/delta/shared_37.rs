//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `pcol_whole`, called.
pub(super) unsafe fn i764572866529c852(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v34: R<4>;
	'b5: {
		v3 = k;
		v7 = (l64(a0)[first(&v3) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v3, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32(add64(a0, splat64(0u64 as u64)), v3);
			v16 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, add64(a0, splat64(8u64 as u64)), a1);
			v18 = ceq_r(v14, splat(0u32 as u32));
			v19 = bic_r(v3, v18);
			v20 = any(&v19);
			if v20 {
				v26 = v16;
				v28 = shlv64(v26, and_r(lo::<2, 4>(cat_w(v14, R([vdupq_n_u32(0); 2]))), splat(63)));
				v30 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v19, add64(a0, splat64(72u64 as u64)), a1);
				v34 = bsl_w(v19, orr_r(v28, v30), v16);
				v24 = v34;
				break 'b5;
			} else {
				v24 = v16;
				break 'b5;
			}
		} else {
			v22 = i747b321af022542f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v7, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `probe_val`, called.
pub(super) unsafe fn i766b640bccf12b22(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: i64;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v38: R<4>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v72: u64;
	let mut v76: R<4>;
	let mut v77: R<4>;
	'b5: {
		v2 = k;
		v15 = (l64(a0)[first(&v2) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = add64(a0, splat64(176u64 as u64));
				v22 = lda_u64(v21, v2);
				v24 = eq64(v22, splat64(0u64 as u64));
				v25 = and_r(v2, v24);
				if ((a1 == 0u32)) {
					v33 = lda_u64(add64(a0, splat64(264u64 as u64)), v25);
					v38 = v33;
					break 'b6;
				} else {
					v36 = lda_u64(add64(a0, splat64(272u64 as u64)), v25);
					v38 = v36;
					break 'b6;
				}
			}
			v39 = bic_r(v2, v25);
			v40 = any(&v39);
			if v40 {
				'b11: {
					v42 = add64(a0, splat64(300u64 as u64));
					v43 = lda_u32(v42, v39);
					v45 = cne_r(v43, splat(4294967295u32 as u32));
					v46 = and_r(v39, v45);
					v47 = any(&v46);
					if v47 {
						v50 = lda_u64(v21, v46);
						v51 = lda_u32(v42, v46);
						v56 = lda_u64(add64(v50, cat_w(add_r(v51, splat(8u32.wrapping_mul(a1) as u32)), R([vdupq_n_u32(0); 2]))), v46);
						v57 = bsl_w(v46, v56, v38);
						v58 = orr_r(v25, v46);
						(v61, v62) = (v58, v57);
						break 'b11;
					} else {
						(v61, v62) = (v25, v38);
						break 'b11;
					}
				}
				v63 = bic_r(v39, v61);
				v64 = any(&v63);
				if v64 {
					v66 = lda_u64(v21, v63);
					v68 = lda_u32(add64(a0, splat64(296u64 as u64)), v63);
					v70 = lda_u64(add64(a0, splat64(288u64 as u64)), v63);
					v72 = (4u32.wrapping_mul(a1) as u64);
					v76 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v63, v66, v68, and_r((lo::<2, 4>(shr64(v70, (v72 as u32) % 64))), splat(15u32 as u32)));
					v77 = bsl_w(v63, v76, v62);
					v30 = v77;
					break 'b5;
				} else {
					v30 = v62;
					break 'b5;
				}
			} else {
				v30 = v38;
				break 'b5;
			}
		} else {
			v28 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, a1);
			v30 = splat64(v28 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `merge_places_items`'s chunk of every lane.
pub(super) unsafe fn i7671d6493a98c85c(cx: Cx) {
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
	if4c42c3039d099ef(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `atom_is`, called.
pub(super) unsafe fn i7684ff41754dd99b(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: i32;
	let mut v27: i32;
	let mut v29: i32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v53: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v78: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v82: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = false;
		v17 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v21 = v17.wrapping_add(88u32);
		v24 = (((v21 & ((!0u32)))) as i32);
		v27 = (((v18.wrapping_add(((v21 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = v24.wrapping_add(v27.wrapping_mul((1i64 as i32)));
		v30 = (v29 as u32);
		v32 = ceq_r(a1, splat(0u32 as u32));
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = i78cffbd15f5a8ecb(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, a0, sub_r(a1, splat(1u32 as u32)));
			v38 = bsl_r(v33, v37, splat(0u32 as u32));
			v41 = v38;
			break 'b3;
		} else {
			v41 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v42 = i78cffbd15f5a8ecb(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
	v43 = fla((cx.fp as u64).wrapping_add(2304), 4);
	{ let i = words2(iota(0)); stj_u32(v2, splat(v20 as u32), |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v46, v47, v48, v49, v50) = (v2, splat(v11 as u32), v41, splat(if v15 { u32::MAX } else { 0 }), v8);
	'l4: loop {
		'b9: {
			v51 = any(&v46);
			if v51 {
				v60 = fla((cx.fp as u64).wrapping_add(2560), 4);
				v61 = i6279d3753be2278b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v46, splat64(a2 as u64), v43, v60);
				v62 = bsl_r(v46, v61, v47);
				v63 = cne_r(v61, splat(0u32 as u32));
				v66 = and_r(v63, cne_r(v62, splat(4294967295u32 as u32)));
				v67 = and_r(v46, v66);
				v68 = any(&v67);
				if v68 {
					(v73, v74, v75, v76, v77) = (v67, splat(0u32 as u32), v48, v49, v50);
					'l10: loop {
						'b15: {
							v78 = any(&v73);
							if v78 {
								v85 = clt_r(v74, v62);
								v86 = and_r(v73, v85);
								v87 = any(&v86);
								if v87 {
									v90 = cge_r(v75, v42);
									v91 = v90;
									v92 = bic_r(v86, v91);
									v93 = add_r(splat(v30 as u32), v75);
									v96 = ld_u8(base_on(&v92, 0u64.wrapping_add((v18 as u64))), ix_on(v92, v93), 1);
									v97 = v96;
									v98 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(2560)) as *const u32).add(4 * r))));
									v104 = orr_r(v90, cne_r(v97, and_r(R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v74).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32))));
									v105 = and_r(v86, v104);
									v106 = bsl_r(v105, splat(if false { u32::MAX } else { 0 }), v76);
									v107 = orr_r(v77, v105);
									v108 = bic_r(v86, v107);
									v109 = any(&v108);
									if v109 {
										v113 = bsl_r(v108, add_r(v74, splat(1u32 as u32)), v74);
										v115 = bsl_r(v108, add_r(v75, splat(1u32 as u32)), v75);
										(v73, v74, v75, v76, v77) = (v108, v113, v115, v106, v107);
										continue 'l10;
									} else {
										(v80, v81) = (v107, v106);
										break 'b15;
									}
								} else {
									(v80, v81) = (v77, v76);
									break 'b15;
								}
							} else {
								(v80, v81) = (v77, v76);
								break 'b15;
							}
						}
						v82 = bic_r(v67, v80);
						(v46, v47, v48, v49, v50) = (v82, v62, v75, v81, v80);
						continue 'l4;
					}
				} else {
					v53 = v62;
					break 'b9;
				}
			} else {
				v53 = v47;
				break 'b9;
			}
		}
		v54 = bic_r(v2, v50);
		v55 = ceq_r(v53, splat(0u32 as u32));
		return bsl_r(v54, and_r(v55, ceq_r(v48, v42)), v49);
	}
}

/// `runs_get`, called.
pub(super) unsafe fn i7697ede1aaab7698(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v28: R<4>;
	let mut v34: R<2>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64(add64(splat64(a0 as u64), add64(v13, splat64(((8u32.wrapping_mul(a1) as u64)) as u64))), v21);
	v34 = lda_u32(add64(splat64(a0 as u64), add64(v13, splat64(((4u32.wrapping_mul(a1) as u64)) as u64))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `drop_parts_drop_inner`, called.
pub(super) unsafe fn i76a7b735fac09068(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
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
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<2>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: u32;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v122: R<2>;
	let mut v144: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v146: R<2>;
	let mut v156: R<2>;
	let mut v159: R<4>;
	let mut v160: u32;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v147: u32;
	let mut v167: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v177: u32;
	let mut v182: R<2>;
	let mut v183: u32;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v202: R<2>;
	let mut v205: R<4>;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v232: i64;
	let mut v233: i32;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v244: u32;
	v7 = k;
	v48 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(8704);
	v57 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(208384);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a5, a3, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a5, a3, v62);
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
				v112 = (words2(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 7] as u32);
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
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v56, v128);
			v131 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v56, v131);
			v133 = (((v125 as u64)) as *const u64).read_unaligned();
			v134 = (v133 as u32);
			v135 = fla((cx.fp as u64).wrapping_add(22016), 5200);
			v136 = ia7e5315e09c5b006(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, splat64(v56 as u64), v134, v135);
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
							v160 = (words2(v136)[first(&v151) & 7] as u32);
							v161 = ifd6f1b3d954bf96c(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v151, v135, v160, v159, 0u64, splat(0u32 as u32), (0i64 as i32));
							v163 = bsl_r(v151, add_r(v143, v161), v143);
							if v152 {
								v167 = bsl_r(v151, add_r(v142, splat(a31 as u32)), v142);
								(v141, v142, v143) = (v151, v167, v163);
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
					v147 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v146, a30, a31, a27);
					if v86 {
						v170 = a28.wrapping_add(0u64);
						v171 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v85, v132, v147);
						(((v170 as u64)) as *mut u32).write_unaligned(v171);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v177 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v177 == 4294967295u32)) {
					return ;
				} else {
					(v182, v183, v184) = (v7, 0u32, splat(0u32 as u32));
					'l27: loop {
						v185 = any(&v182);
						if v185 {
							v188 = splat(if ((v183 < v139)) { u32::MAX } else { 0 });
							v189 = and_r(v182, v188);
							v190 = any(&v189);
							if v190 {
								'b34: {
									v193 = add_r(splat(v183 as u32), a30);
									v195 = clt_r(v193, splat(v139 as u32));
									v196 = and_r(v189, v195);
									v197 = bic_r(v189, v195);
									v198 = any(&v196);
									if v198 {
										v202 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v193));
										v205 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v196, v202), 1);
										v206 = (words2(v136)[first(&v196) & 7] as u32);
										v207 = ifd6f1b3d954bf96c(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v196, v135, v206, v205, 0u64, splat(0u32 as u32), (0i64 as i32));
										v210 = v207;
										break 'b34;
									} else {
										v210 = splat(v48 as u32);
										break 'b34;
									}
								}
								'b37: {
									v211 = bsl_r(v197, splat(0u32 as u32), v210);
									v212 = fla((cx.fp as u64).wrapping_add(190464), 8);
									v213 = fla((cx.fp as u64).wrapping_add(190720), 8);
									ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v189, v211, a30, a31, a27);
									v215 = fla((cx.fp as u64).wrapping_add(194560), 8);
									cpyb((cx.fp as u64).wrapping_add(190720), (cx.fp as u64).wrapping_add(194560), &v189, 8);
									cpyb((cx.fp as u64).wrapping_add(190464), (cx.fp as u64).wrapping_add(190720), &v189, 8);
									v219 = cne_r(v211, splat(0u32 as u32));
									v220 = and_r(v189, v219);
									v221 = any(&v220);
									if v221 {
										v224 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v193));
										v227 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v220, v224), 1);
										v228 = add_r(splat(v177 as u32), v184);
										v229 = ld_u32(((cx.fp as u64).wrapping_add(190464)) as *const u8, iota(0), 8);
										v230 = add_r(v228, v229);
										v231 = (cx.fp as u64).wrapping_add(21000);
										v232 = (((v231 as u64)) as *const i64).read_unaligned();
										v233 = (v232 as i32);
										v234 = (words2(v136)[first(&v220) & 7] as u32);
										v235 = ifd6f1b3d954bf96c(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v220, v135, v234, v227, v132, v230, v233);
										break 'b37;
									} else {
										break 'b37;
									}
								}
								v238 = fla((cx.fp as u64).wrapping_add(190468), 8);
								v239 = ld_u32(((cx.fp as u64).wrapping_add(190468)) as *const u8, iota(0), 8);
								v241 = bsl_r(v189, add_r(v184, v239), v184);
								if v190 {
									v244 = if any(&v189) { v183.wrapping_add(a31) } else { v183 };
									(v182, v183, v184) = (v189, v244, v241);
									continue 'l27;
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
		}
	}
}

/// `consolidate_header_items`'s chunk of every lane.
pub(super) unsafe fn i76a82cc982dab847(cx: Cx) {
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
	i6f358312c1253537(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_next`, called.
pub(super) unsafe fn i76df4ad01839c845(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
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
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i089cb100b364259b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i089cb100b364259b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, splat(a1 as u32));
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `chains_finish_inner`, called.
pub(super) unsafe fn i76eb62e916fe6b8c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v26: R<2>;
	let mut v57: R<2>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v142: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: u64;
	let mut v154: u64;
	let mut v156: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v240: bool;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v226: u32;
	let mut v227: bool;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v216: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<4>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v297: bool;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: u32;
	let mut v274: bool;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v352: bool;
	let mut v283: R<2>;
	let mut v325: u32;
	let mut v326: bool;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v393: bool;
	let mut v292: R<2>;
	let mut v335: R<2>;
	let mut v337: R<4>;
	let mut v338: R<2>;
	let mut v373: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v347: R<2>;
	let mut v383: R<2>;
	let mut v428: u32;
	let mut v429: bool;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v447: bool;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v588: bool;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v564: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: bool;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v478: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v483: R<2>;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v615: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v623: R<2>;
	let mut v624: u64;
	let mut v625: u32;
	let mut v626: R<4>;
	let mut v628: R<2>;
	let mut v629: R<4>;
	let mut v631: R<4>;
	let mut v633: R<4>;
	let mut v634: R<2>;
	let mut v635: u32;
	let mut v637: R<2>;
	let mut v640: R<4>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v972: u64;
	let mut v973: u32;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v1001: bool;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v665: u32;
	let mut v666: bool;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v1012: u64;
	let mut v1014: u32;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1020: bool;
	let mut v530: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v544: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v688: bool;
	let mut v676: R<2>;
	let mut v677: bool;
	let mut v1022: u64;
	let mut v550: u32;
	let mut v551: u32;
	let mut v552: bool;
	let mut v553: R<2>;
	let mut v556: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v560: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: bool;
	let mut v969: R<2>;
	let mut v557: R<2>;
	let mut v696: R<2>;
	let mut v698: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v710: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v724: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v729: R<2>;
	let mut v733: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: bool;
	let mut v743: R<2>;
	let mut v745: R<4>;
	let mut v746: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v762: bool;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v790: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: bool;
	let mut v764: R<2>;
	let mut v965: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v803: R<2>;
	let mut v806: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: bool;
	let mut v765: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v778: R<4>;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v817: R<2>;
	let mut v821: R<2>;
	let mut v823: R<2>;
	let mut v829: R<2>;
	let mut v830: bool;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v845: R<2>;
	let mut v847: R<2>;
	let mut v853: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v854: bool;
	let mut v929: bool;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: bool;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: bool;
	let mut v931: R<2>;
	let mut v862: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v873: R<2>;
	let mut v939: R<2>;
	let mut v942: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: bool;
	let mut v879: u32;
	let mut v880: u32;
	let mut v881: bool;
	let mut v882: R<2>;
	let mut v885: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v953: R<2>;
	let mut v956: R<2>;
	let mut v958: R<4>;
	let mut v959: R<2>;
	let mut v886: R<2>;
	let mut v889: R<2>;
	let mut v891: R<2>;
	let mut v897: R<2>;
	let mut v898: bool;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: bool;
	let mut v906: R<2>;
	let mut v908: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v918: R<2>;
	let mut v920: R<2>;
	v26 = k;
	v57 = R([vdupq_n_u32(0); 2]);
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(60928);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v92 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, a27);
	if ((v92 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v96 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, v92);
			v100 = a1.wrapping_add((((v92.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v103 = a2.wrapping_add(((v92.wrapping_mul(v84) as u64)));
			v109 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v110 = a4.wrapping_add(v109);
			v111 = a5.wrapping_add(v109);
			v114 = add_r(splat(a27.wrapping_sub(v96).wrapping_mul(8u32) as u32), a28);
			v119 = (((v110.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v114, splat(v119 as u32));
			v121 = v120;
			v122 = bic_r(v26, v121);
			v123 = any(&v122);
			if v123 {
				'b8: {
					v126 = (((v111.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v127 = (v126 != 0u32);
					if v127 {
						v142 = splat(if v127 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v138 = (((v111.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v140 = bsl_r(v122, splat(if ((v138 != 0u32)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v142 = v140;
						break 'b8;
					}
				}
				v143 = bsl_r(v122, v142, v120);
				v130 = v143;
				break 'b7;
			} else {
				v130 = v120;
				break 'b7;
			}
		}
		v131 = v130;
		v132 = and_r(v26, v131);
		v133 = bic_r(v26, v132);
		v134 = any(&v133);
		if v134 {
			v146 = cne_r(v114, splat(0u32 as u32));
			v147 = and_r(v133, v146);
			v148 = orr_r(v132, v147);
			v149 = bic_r(v133, v148);
			v150 = any(&v149);
			if v150 {
				v153 = (cx.fp as u64).wrapping_add(19968);
				v154 = (cx.fp as u64).wrapping_add(26880);
				if090ee4e42f84352(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v149, v86, v103);
				v156 = (cx.fp as u64).wrapping_add(58880);
				core::ptr::copy((v156 as u64) as *const u8, (v154 as u64) as *mut u8, 216);
				core::ptr::copy((v154 as u64) as *const u8, (v153 as u64) as *mut u8, 216);
				v160 = (((v100.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v161 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v149, v86, v160);
				v162 = i091bf1ae9ad426a1(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v149, v86, v103);
				v164 = (((v161.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v165 = v161.wrapping_add(504u64);
				v166 = (((v165 as u64)) as *const u32).read_unaligned();
				(v169, v170) = (v149, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v171 = any(&v169);
						if v171 {
							v174 = clt_r(v170, splat(v162 as u32));
							v175 = and_r(v169, v174);
							v176 = any(&v175);
							if v176 {
								'b25: {
									v180 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v170));
									v183 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v175, v180), 1);
									v184 = add_r(v180, splat(4u32 as u32));
									v187 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v175, v184), 1);
									v188 = add_r(v180, splat(12u32 as u32));
									v191 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v175, v188), 1);
									v192 = ceq_r(v191, splat(0u32 as u32));
									v195 = and_r(v192, cgt_r(v187, splat(0u32 as u32)));
									v196 = and_r(v175, v195);
									v197 = any(&v196);
									if v197 {
										'b29: {
											v201 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), v183));
											v204 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v196, v201), 1);
											v205 = add_r(v204, splat(20u32 as u32));
											v208 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v196, v205), 1);
											v209 = cne_r(v208, splat(0u32 as u32));
											v210 = v209;
											v211 = and_r(v196, v210);
											v212 = any(&v211);
											if v212 {
												v226 = (words2(v204)[first(&v211) & 7] as u32);
												v227 = i3ede2ae22d452afb(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v211, v161, v226);
												v228 = bsl_r(v211, splat(if v227 { u32::MAX } else { 0 }), v209);
												v231 = v228;
												break 'b29;
											} else {
												v231 = v209;
												break 'b29;
											}
										}
										v232 = bsl_r(v196, v231, splat(if false { u32::MAX } else { 0 }));
										v215 = v232;
										break 'b25;
									} else {
										v215 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v216 = add_r(v180, splat(8u32 as u32));
								v218 = add64(splat64(v161 as u64), cat_w(v216, R([vdupq_n_u32(0); 2])));
								v219 = v215;
								v220 = bic_r(v175, v219);
								{ let i = words2(v216); stj_u32(v175, bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v223 = bic_r(v175, v148);
								v224 = any(&v223);
								if v224 {
									v235 = bsl_r(v223, add_r(v170, splat(1u32 as u32)), v170);
									(v169, v170) = (v223, v235);
									continue 'l13;
								} else {
									(v238, v239) = (v149, splat(0u32 as u32));
									break 'b18;
								}
							} else {
								(v238, v239) = (v149, splat(0u32 as u32));
								break 'b18;
							}
						} else {
							(v238, v239) = (v149, splat(0u32 as u32));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v240 = any(&v238);
							if v240 {
								v243 = clt_r(v239, splat(v162 as u32));
								v244 = and_r(v238, v243);
								v245 = any(&v244);
								if v245 {
									'b36: {
										v249 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v239));
										v250 = add_r(v249, splat(8u32 as u32));
										v252 = add64(splat64(v161 as u64), cat_w(v250, R([vdupq_n_u32(0); 2])));
										v253 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v244, v250), 1);
										v255 = cne_r(and_r(v253, splat(1u32 as u32)), splat(0u32 as u32));
										v256 = v255;
										v257 = and_r(v244, v256);
										v258 = any(&v257);
										if v258 {
											v263 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v257, v249), 1);
											v265 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), v263));
											v268 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v257, v265), 1);
											v269 = add_r(v268, splat(8u32 as u32));
											v272 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v257, v269), 1);
											v273 = (words2(v272)[first(&v257) & 7] as u32);
											v274 = i02ef27b2b66b08ef(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v257, v161, v162, v164, v273, v273);
											v275 = bsl_r(v257, splat(if v274 { u32::MAX } else { 0 }), v255);
											v278 = v275;
											break 'b36;
										} else {
											v278 = v255;
											break 'b36;
										}
									}
									'b46: {
										v279 = v278;
										v280 = and_r(v244, v279);
										v281 = any(&v280);
										if v281 {
											v283 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v280, v250), 1);
											{ let i = words2(v250); stj_u32(v280, orr_r(v283, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v288 = bic_r(v244, v148);
									v289 = any(&v288);
									if v289 {
										v292 = bsl_r(v288, add_r(v239, splat(1u32 as u32)), v239);
										(v238, v239) = (v288, v292);
										continue 'l18;
									} else {
										(v295, v296) = (v149, splat(0u32 as u32));
										break 'b28;
									}
								} else {
									(v295, v296) = (v149, splat(0u32 as u32));
									break 'b28;
								}
							} else {
								(v295, v296) = (v149, splat(0u32 as u32));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v297 = any(&v295);
								if v297 {
									v300 = clt_r(v296, splat(v162 as u32));
									v301 = and_r(v295, v300);
									v302 = any(&v301);
									if v302 {
										'b47: {
											v306 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v296));
											v307 = add_r(v306, splat(12u32 as u32));
											v310 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v301, v307), 1);
											v311 = ceq_r(v310, splat(0u32 as u32));
											v312 = v311;
											v313 = and_r(v301, v312);
											v314 = add_r(v306, splat(4u32 as u32));
											v317 = ld_u32(base_on(&v313, 0u64.wrapping_add((v161 as u64))), ix_on(v313, v314), 1);
											v319 = and_r(v311, cgt_r(v317, splat(0u32 as u32)));
											v320 = v319;
											v321 = and_r(v301, v320);
											v322 = any(&v321);
											if v322 {
												v325 = (words2(v296)[first(&v321) & 7] as u32);
												v326 = ibc0a4330e1f8b526(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v321, v161, v162, v164, v325);
												v327 = bsl_r(v321, splat(if v326 { u32::MAX } else { 0 }), v319);
												v330 = v327;
												break 'b47;
											} else {
												v330 = v319;
												break 'b47;
											}
										}
										'b59: {
											v331 = v330;
											v332 = and_r(v301, v331);
											v333 = any(&v332);
											if v333 {
												v335 = add_r(v306, splat(8u32 as u32));
												v337 = add64(splat64(v161 as u64), cat_w(v335, R([vdupq_n_u32(0); 2])));
												v338 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v332, v335), 1);
												{ let i = words2(v335); stj_u32(v332, orr_r(v338, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v343 = bic_r(v301, v148);
										v344 = any(&v343);
										if v344 {
											v347 = bsl_r(v343, add_r(v296, splat(1u32 as u32)), v296);
											(v295, v296) = (v343, v347);
											continue 'l28;
										} else {
											(v350, v351) = (v149, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v350, v351) = (v149, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v350, v351) = (v149, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v352 = any(&v350);
									if v352 {
										v355 = clt_r(v351, splat(v162 as u32));
										v356 = and_r(v350, v355);
										v357 = any(&v356);
										if v357 {
											'b60: {
												v361 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v351));
												v362 = add_r(v361, splat(8u32 as u32));
												v365 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v356, v362), 1);
												v368 = cne_r(and_r(v365, splat(8u32 as u32)), splat(0u32 as u32));
												v369 = and_r(v356, v368);
												v370 = any(&v369);
												if v370 {
													v373 = add_r(v361, splat(12u32 as u32));
													{ let i = words2(v373); stj_u32(v369, splat(9u32 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v379 = bic_r(v356, v148);
											v380 = any(&v379);
											if v380 {
												v383 = bsl_r(v379, add_r(v351, splat(1u32 as u32)), v351);
												(v350, v351) = (v379, v383);
												continue 'l39;
											} else {
												(v386, v387, v388, v389, v390, v391, v392) = (v149, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v386, v387, v388, v389, v390, v391, v392) = (v149, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v386, v387, v388, v389, v390, v391, v392) = (v149, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v393 = any(&v386);
										if v393 {
											v402 = clt_r(v387, splat(v162 as u32));
											v403 = and_r(v386, v402);
											v404 = any(&v403);
											if v404 {
												'b73: {
													v408 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v387));
													v411 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v403, v408), 1);
													v412 = add_r(v408, splat(4u32 as u32));
													v415 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v403, v412), 1);
													v416 = add_r(v408, splat(12u32 as u32));
													v419 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v403, v416), 1);
													v421 = cne_r(v419, splat(0u32 as u32));
													v422 = and_r(v403, v421);
													v423 = bic_r(v403, v422);
													v424 = bic_r(v423, v148);
													v425 = any(&v424);
													if v425 {
														v428 = (words2(v387)[first(&v424) & 7] as u32);
														v429 = i485da5934c6bed52(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v424, v161, v162, v164, v428);
														(v440, v441, v442, v443, v444, v445, v446) = (v424, splat(0u32 as u32), v388, v389, v390, v391, v392);
														'l72: loop {
															v447 = any(&v440);
															if v447 {
																v450 = clt_r(v441, v415);
																v451 = and_r(v440, v450);
																v452 = any(&v451);
																if v452 {
																	'b92: {
																		v457 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), add_r(v411, v441)));
																		v460 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v451, v457), 1);
																		v461 = add_r(v460, splat(20u32 as u32));
																		v464 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v451, v461), 1);
																		v466 = ceq_r(v464, splat(0u32 as u32));
																		v467 = and_r(v451, v466);
																		v468 = bic_r(v451, v467);
																		v470 = ceq_r(v464, splat(2u32 as u32));
																		v471 = and_r(v468, v470);
																		v472 = bsl_r(v471, splat(3u32 as u32), splat(0u32 as u32));
																		v473 = orr_r(v467, v471);
																		v474 = bic_r(v468, v473);
																		v475 = add_r(v460, splat(16u32 as u32));
																		v478 = ld_u32(base_on(&v474, 0u64.wrapping_add((v161 as u64))), ix_on(v474, v475), 1);
																		v480 = ceq_r(v478, splat(4294967295u32 as u32));
																		v481 = bic_r(v474, v480);
																		v483 = bsl_r(v474, bsl_r(v481, splat(2u32 as u32), splat(1u32 as u32)), v472);
																		if v429 {
																			v487 = bsl_r(v451, ceq_r(v483, splat(3u32 as u32)), splat(if v429 { u32::MAX } else { 0 }));
																			v490 = v487;
																			break 'b92;
																		} else {
																			v490 = splat(if v429 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b103: {
																		v491 = v490;
																		v492 = and_r(v451, v491);
																		v493 = bic_r(v451, v492);
																		v494 = bic_r(v493, v148);
																		v495 = any(&v494);
																		if v495 {
																			'b110: {
																				v498 = ceq_r(v483, splat(0u32 as u32));
																				v499 = and_r(v494, v498);
																				v500 = bic_r(v494, v498);
																				v502 = bsl_r(v499, add_r(v442, splat(1u32 as u32)), v442);
																				v504 = ceq_r(v483, splat(1u32 as u32));
																				v505 = and_r(v500, v504);
																				v506 = bic_r(v500, v504);
																				v508 = bsl_r(v505, add_r(v443, splat(1u32 as u32)), v443);
																				v509 = ceq_r(v483, splat(2u32 as u32));
																				v510 = v509;
																				v511 = and_r(v506, v510);
																				v512 = bic_r(v506, v510);
																				v514 = bsl_r(v511, add_r(v444, splat(1u32 as u32)), v444);
																				v516 = bsl_r(v512, add_r(v445, splat(1u32 as u32)), v445);
																				v517 = and_r(v494, v510);
																				v518 = any(&v517);
																				if v518 {
																					'b117: {
																						v530 = add_r(add_r(v460, splat(48u32 as u32)), splat(4u32 as u32));
																						v533 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v517, v530), 1);
																						v534 = add_r(v460, splat(8u32 as u32));
																						v537 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v517, v534), 1);
																						v538 = ceq_r(v533, v537);
																						v539 = v538;
																						v540 = bic_r(v517, v539);
																						v541 = any(&v540);
																						if v541 {
																							v550 = (words2(v533)[first(&v540) & 7] as u32);
																							v551 = (words2(v537)[first(&v540) & 7] as u32);
																							v552 = i02ef27b2b66b08ef(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v540, v161, v162, v164, v550, v551);
																							v553 = bsl_r(v540, splat(if v552 { u32::MAX } else { 0 }), v538);
																							v556 = v553;
																							break 'b117;
																						} else {
																							v556 = v538;
																							break 'b117;
																						}
																					}
																					v557 = bsl_r(v517, v556, v509);
																					v544 = v557;
																					break 'b110;
																				} else {
																					v544 = v509;
																					break 'b110;
																				}
																			}
																			v545 = v544;
																			v546 = and_r(v494, v545);
																			v548 = bsl_r(v546, add_r(v446, splat(1u32 as u32)), v446);
																			(v521, v522, v523, v524, v525) = (v502, v508, v514, v516, v548);
																			break 'b103;
																		} else {
																			(v521, v522, v523, v524, v525) = (v442, v443, v444, v445, v446);
																			break 'b103;
																		}
																	}
																	v526 = bic_r(v451, v148);
																	v527 = any(&v526);
																	if v527 {
																		v560 = bsl_r(v526, add_r(v441, splat(1u32 as u32)), v441);
																		(v440, v441, v442, v443, v444, v445, v446) = (v526, v560, v521, v522, v523, v524, v525);
																		continue 'l72;
																	} else {
																		(v432, v433, v434, v435, v436) = (v521, v522, v523, v524, v525);
																		break 'b73;
																	}
																} else {
																	(v432, v433, v434, v435, v436) = (v442, v443, v444, v445, v446);
																	break 'b73;
																}
															} else {
																(v432, v433, v434, v435, v436) = (v442, v443, v444, v445, v446);
																break 'b73;
															}
														}
													} else {
														(v432, v433, v434, v435, v436) = (v388, v389, v390, v391, v392);
														break 'b73;
													}
												}
												v437 = bic_r(v403, v148);
												v438 = any(&v437);
												if v438 {
													v564 = bsl_r(v437, add_r(v387, splat(1u32 as u32)), v387);
													(v386, v387, v388, v389, v390, v391, v392) = (v437, v564, v432, v433, v434, v435, v436);
													continue 'l50;
												} else {
													(v395, v396, v397, v398, v399) = (v432, v433, v434, v436, v435);
													break 'b63;
												}
											} else {
												(v395, v396, v397, v398, v399) = (v388, v389, v390, v392, v391);
												break 'b63;
											}
										} else {
											(v395, v396, v397, v398, v399) = (v388, v389, v390, v392, v391);
											break 'b63;
										}
									}
									if v150 {
										v568 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v395));
										v570 = add_r(v568, mul_r(splat(4u32 as u32), v396));
										v572 = add_r(v570, mul_r(splat(4u32 as u32), v397));
										(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587) = (v149, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v398, splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v588 = any(&v575);
												if v588 {
													v598 = clt_r(v576, splat(v162 as u32));
													v599 = and_r(v575, v598);
													v600 = any(&v599);
													if v600 {
														'b93: {
															v604 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v576));
															v607 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v599, v604), 1);
															v608 = add_r(v604, splat(4u32 as u32));
															v611 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v599, v608), 1);
															v612 = add_r(v604, splat(12u32 as u32));
															v615 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v599, v612), 1);
															v617 = cne_r(v615, splat(0u32 as u32));
															v618 = and_r(v599, v617);
															v619 = any(&v618);
															if v619 {
																v623 = bsl_r(v618, add_r(v577, splat(1u32 as u32)), v577);
																v624 = (cx.fp as u64).wrapping_add(20144);
																v625 = (((v624 as u64)) as *const u32).read_unaligned();
																v626 = fla((cx.fp as u64).wrapping_add(44032), 176);
																cpy(at((cx.fp as u64).wrapping_add(44032), iota(0), 176), [(v86 as u64); 8], &v618, 176);
																v628 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v626, splat(v625 as u32), v576);
																v629 = fla((cx.fp as u64).wrapping_add(50432), 80);
																i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v626, v628);
																v631 = fla((cx.fp as u64).wrapping_add(62464), 80);
																cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v618, 80);
																v633 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v629, v576, splat(0u32 as u32));
																v634 = lo::<2, 4>(v633);
																v635 = (((v624 as u64)) as *const u32).read_unaligned();
																cpy(at((cx.fp as u64).wrapping_add(44032), iota(0), 176), [(v86 as u64); 8], &v618, 176);
																v637 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v626, splat(v635 as u32), v576);
																i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v626, v637);
																cpyb((cx.fp as u64).wrapping_add(50432), (cx.fp as u64).wrapping_add(62464), &v618, 80);
																v640 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(53760), ..cx }, v618, v629, v576, splat(1u32 as u32));
																v641 = lo::<2, 4>(v640);
																v642 = ceq_r(v578, splat(0u32 as u32));
																v644 = orr_r(v642, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v634.0[r]), vreinterpretq_s32_u32(v579.0[r])))));
																v645 = ceq_r(v634, v579);
																v649 = orr_r(v644, and_r(v645, clt_r(v641, v580)));
																v650 = and_r(v618, v649);
																v651 = bsl_r(v650, v634, v579);
																v652 = bsl_r(v650, v641, v580);
																v653 = bsl_r(v650, v615, v578);
																(v656, v657, v658, v659, v660) = (v618, v623, v653, v651, v652);
																break 'b93;
															} else {
																(v656, v657, v658, v659, v660) = (v57, v577, v578, v579, v580);
																break 'b93;
															}
														}
														'b105: {
															v661 = bic_r(v599, v656);
															v662 = bic_r(v661, v148);
															v663 = any(&v662);
															if v663 {
																v665 = (words2(v576)[first(&v662) & 7] as u32);
																v666 = i485da5934c6bed52(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v662, v161, v162, v164, v665);
																(v679, v680, v681, v682, v683, v684, v685, v686, v687) = (v662, splat(0u32 as u32), v581, v582, v583, v584, v585, v586, v587);
																'l104: loop {
																	v688 = any(&v679);
																	if v688 {
																		v691 = clt_r(v680, v611);
																		v692 = and_r(v679, v691);
																		v693 = any(&v692);
																		if v693 {
																			'b122: {
																				v696 = add_r(v607, v680);
																				v698 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), v696));
																				v701 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v692, v698), 1);
																				v702 = add_r(v701, splat(24u32 as u32));
																				v705 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v692, v702), 1);
																				v706 = add_r(v701, splat(48u32 as u32));
																				v707 = add_r(v701, splat(20u32 as u32));
																				v710 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v692, v707), 1);
																				v712 = ceq_r(v710, splat(0u32 as u32));
																				v713 = and_r(v692, v712);
																				v714 = bic_r(v692, v713);
																				v716 = ceq_r(v710, splat(2u32 as u32));
																				v717 = and_r(v714, v716);
																				v718 = bsl_r(v717, splat(3u32 as u32), splat(0u32 as u32));
																				v719 = orr_r(v713, v717);
																				v720 = bic_r(v714, v719);
																				v721 = add_r(v701, splat(16u32 as u32));
																				v724 = ld_u32(base_on(&v720, 0u64.wrapping_add((v161 as u64))), ix_on(v720, v721), 1);
																				v726 = ceq_r(v724, splat(4294967295u32 as u32));
																				v727 = bic_r(v720, v726);
																				v729 = bsl_r(v720, bsl_r(v727, splat(2u32 as u32), splat(1u32 as u32)), v718);
																				if v666 {
																					v733 = bsl_r(v692, ceq_r(v729, splat(3u32 as u32)), splat(if v666 { u32::MAX } else { 0 }));
																					v736 = v733;
																					break 'b122;
																				} else {
																					v736 = splat(if v666 { u32::MAX } else { 0 });
																					break 'b122;
																				}
																			}
																			'b126: {
																				v737 = v736;
																				v738 = and_r(v692, v737);
																				v739 = bic_r(v692, v738);
																				v740 = bic_r(v739, v148);
																				v741 = any(&v740);
																				if v741 {
																					v743 = add_r(v701, splat(8u32 as u32));
																					v745 = add64(splat64(v161 as u64), cat_w(v743, R([vdupq_n_u32(0); 2])));
																					v746 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v740, v743), 1);
																					(v759, v760, v761) = (v740, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l125: loop {
																						'b133: {
																							v762 = any(&v759);
																							if v762 {
																								v790 = clt_r(v760, splat(8u32 as u32));
																								v793 = and_r(v790, ceq_r(v761, splat(4294967295u32 as u32)));
																								v794 = and_r(v759, v793);
																								v795 = any(&v794);
																								if v795 {
																									v798 = cne_r(v746, splat(0u32 as u32));
																									v799 = v798;
																									v800 = and_r(v794, v799);
																									v803 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v760)));
																									v806 = ld_u32(base_on(&v800, 0u64.wrapping_add((v161 as u64))), ix_on(v800, v803), 1);
																									v809 = and_r(v798, ceq_r(v806, v746));
																									v810 = and_r(v794, v809);
																									v811 = bsl_r(v810, v760, v761);
																									v812 = bic_r(v794, v148);
																									v813 = any(&v812);
																									if v813 {
																										v817 = bsl_r(v812, add_r(v760, splat(1u32 as u32)), v760);
																										(v759, v760, v761) = (v812, v817, v811);
																										continue 'l125;
																									} else {
																										v764 = v811;
																										break 'b133;
																									}
																								} else {
																									v764 = v761;
																									break 'b133;
																								}
																							} else {
																								v764 = v761;
																								break 'b133;
																							}
																						}
																						'b138: {
																							v765 = add_r(v701, splat(44u32 as u32));
																							{ let i = words2(v765); stj_u32(v740, v764, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v769 = ceq_r(v764, splat(4294967295u32 as u32));
																							v770 = ceq_r(v729, splat(0u32 as u32));
																							v772 = and_r(v769, v770);
																							v773 = and_r(v740, v772);
																							v775 = bsl_r(v773, add_r(v681, splat(1u32 as u32)), v681);
																							v776 = add_r(v701, splat(28u32 as u32));
																							v778 = add64(splat64(v161 as u64), cat_w(v776, R([vdupq_n_u32(0); 2])));
																							v779 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v740, v776), 1);
																							v781 = cgt_r(v779, v682);
																							v782 = and_r(v740, v781);
																							v783 = ld_u32(base_on(&v782, 0u64.wrapping_add((v161 as u64))), ix_on(v782, v776), 1);
																							v784 = bsl_r(v782, v783, v682);
																							v785 = v770;
																							v786 = and_r(v740, v785);
																							v787 = bic_r(v740, v785);
																							v788 = any(&v786);
																							if v788 {
																								v821 = bsl_r(v786, add_r(v683, splat(1u32 as u32)), v683);
																								v823 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v683));
																								{ let i = words2(v823); stj_u32(v786, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v829 = v821;
																								break 'b138;
																							} else {
																								v829 = v683;
																								break 'b138;
																							}
																						}
																						'b143: {
																							v830 = any(&v787);
																							if v830 {
																								'b144: {
																									v833 = ceq_r(v729, splat(1u32 as u32));
																									v834 = and_r(v787, v833);
																									v835 = bic_r(v787, v833);
																									v836 = any(&v834);
																									if v836 {
																										v845 = bsl_r(v834, add_r(v684, splat(1u32 as u32)), v684);
																										v847 = add_r(v568, mul_r(splat(4u32 as u32), v684));
																										{ let i = words2(v847); stj_u32(v834, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v853 = v845;
																										break 'b144;
																									} else {
																										v853 = v684;
																										break 'b144;
																									}
																								}
																								v854 = any(&v835);
																								if v854 {
																									'b157: {
																										v856 = ceq_r(v729, splat(2u32 as u32));
																										v857 = v856;
																										v858 = and_r(v835, v857);
																										v859 = any(&v858);
																										if v859 {
																											'b162: {
																												v862 = add_r(v706, splat(4u32 as u32));
																												v865 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v858, v862), 1);
																												v866 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v858, v743), 1);
																												v867 = ceq_r(v865, v866);
																												v868 = v867;
																												v869 = bic_r(v858, v868);
																												v870 = any(&v869);
																												if v870 {
																													v879 = (words2(v865)[first(&v869) & 7] as u32);
																													v880 = (words2(v866)[first(&v869) & 7] as u32);
																													v881 = i02ef27b2b66b08ef(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v869, v161, v162, v164, v879, v880);
																													v882 = bsl_r(v869, splat(if v881 { u32::MAX } else { 0 }), v867);
																													v885 = v882;
																													break 'b162;
																												} else {
																													v885 = v867;
																													break 'b162;
																												}
																											}
																											v886 = bsl_r(v858, v885, v856);
																											v873 = v886;
																											break 'b157;
																										} else {
																											v873 = v856;
																											break 'b157;
																										}
																									}
																									'b165: {
																										v874 = v873;
																										v875 = and_r(v835, v874);
																										v876 = bic_r(v835, v874);
																										v877 = any(&v875);
																										if v877 {
																											v889 = bsl_r(v875, add_r(v685, splat(1u32 as u32)), v685);
																											v891 = add_r(v570, mul_r(splat(4u32 as u32), v685));
																											{ let i = words2(v891); stj_u32(v875, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v897 = v889;
																											break 'b165;
																										} else {
																											v897 = v685;
																											break 'b165;
																										}
																									}
																									v898 = any(&v876);
																									if v898 {
																										'b170: {
																											v900 = and_r(v876, v857);
																											v901 = bic_r(v876, v857);
																											v902 = any(&v900);
																											if v902 {
																												v906 = bsl_r(v900, add_r(v686, splat(1u32 as u32)), v686);
																												v908 = add_r(v570, mul_r(splat(4u32 as u32), v686));
																												{ let i = words2(v908); stj_u32(v900, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v914 = v906;
																												break 'b170;
																											} else {
																												v914 = v686;
																												break 'b170;
																											}
																										}
																										v915 = any(&v901);
																										if v915 {
																											v918 = bsl_r(v901, add_r(v687, splat(1u32 as u32)), v687);
																											v920 = add_r(v572, mul_r(splat(4u32 as u32), v687));
																											{ let i = words2(v920); stj_u32(v901, v696, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v839, v840, v841, v842) = (v853, v897, v914, v918);
																											break 'b143;
																										} else {
																											(v839, v840, v841, v842) = (v853, v897, v914, v687);
																											break 'b143;
																										}
																									} else {
																										(v839, v840, v841, v842) = (v853, v897, v686, v687);
																										break 'b143;
																									}
																								} else {
																									(v839, v840, v841, v842) = (v853, v685, v686, v687);
																									break 'b143;
																								}
																							} else {
																								(v839, v840, v841, v842) = (v684, v685, v686, v687);
																								break 'b143;
																							}
																						}
																						(v926, v927, v928) = (v740, splat(0u32 as u32), v706);
																						'l145: loop {
																							'b154: {
																								v929 = any(&v926);
																								if v929 {
																									v934 = clt_r(v927, v705);
																									v935 = and_r(v926, v934);
																									v936 = any(&v935);
																									if v936 {
																										v939 = add_r(v928, splat(8u32 as u32));
																										v942 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v935, v939), 1);
																										v947 = bsl_r(v935, add_r(v928, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v942)))), v928);
																										v948 = bic_r(v935, v148);
																										v949 = any(&v948);
																										if v949 {
																											v953 = bsl_r(v948, add_r(v927, splat(1u32 as u32)), v927);
																											(v926, v927, v928) = (v948, v953, v947);
																											continue 'l145;
																										} else {
																											v931 = v947;
																											break 'b154;
																										}
																									} else {
																										v931 = v928;
																										break 'b154;
																									}
																								} else {
																									v931 = v928;
																									break 'b154;
																								}
																							}
																							if v666 {
																								v956 = add_r(v931, splat(12u32 as u32));
																								v958 = add64(splat64(v161 as u64), cat_w(v956, R([vdupq_n_u32(0); 2])));
																								v959 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v740, v956), 1);
																								{ let i = words2(v956); stj_u32(v740, orr_r(v959, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v749, v750, v751, v752, v753, v754, v755) = (v775, v784, v829, v839, v840, v841, v842);
																								break 'b126;
																							} else {
																								(v749, v750, v751, v752, v753, v754, v755) = (v775, v784, v829, v839, v840, v841, v842);
																								break 'b126;
																							}
																						}
																					}
																				} else {
																					(v749, v750, v751, v752, v753, v754, v755) = (v681, v682, v683, v684, v685, v686, v687);
																					break 'b126;
																				}
																			}
																			v756 = bic_r(v692, v148);
																			v757 = any(&v756);
																			if v757 {
																				v965 = bsl_r(v756, add_r(v680, splat(1u32 as u32)), v680);
																				(v679, v680, v681, v682, v683, v684, v685, v686, v687) = (v756, v965, v749, v750, v751, v752, v753, v754, v755);
																				continue 'l104;
																			} else {
																				(v669, v670, v671, v672, v673, v674, v675) = (v749, v750, v751, v752, v753, v754, v755);
																				break 'b105;
																			}
																		} else {
																			(v669, v670, v671, v672, v673, v674, v675) = (v681, v682, v683, v684, v685, v686, v687);
																			break 'b105;
																		}
																	} else {
																		(v669, v670, v671, v672, v673, v674, v675) = (v681, v682, v683, v684, v685, v686, v687);
																		break 'b105;
																	}
																}
															} else {
																(v669, v670, v671, v672, v673, v674, v675) = (v581, v582, v583, v584, v585, v586, v587);
																break 'b105;
															}
														}
														v676 = bic_r(v599, v148);
														v677 = any(&v676);
														if v677 {
															v969 = bsl_r(v676, add_r(v576, splat(1u32 as u32)), v576);
															(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587) = (v676, v969, v657, v658, v659, v660, v669, v670, v671, v672, v673, v674, v675);
															continue 'l74;
														} else {
															(v590, v591, v592, v593, v594, v595) = (v657, v670, v669, v658, v659, v660);
															break 'b85;
														}
													} else {
														(v590, v591, v592, v593, v594, v595) = (v577, v582, v581, v578, v579, v580);
														break 'b85;
													}
												} else {
													(v590, v591, v592, v593, v594, v595) = (v577, v582, v581, v578, v579, v580);
													break 'b85;
												}
											}
											if v150 {
												'b100: {
													v972 = v161.wrapping_add(476u64);
													v973 = id3b0b5b4c9834422(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v149, v161, v162);
													(((v972 as u64)) as *mut u32).write_unaligned(v973);
													(((v161.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v590)[last(&v149)] as u32));
													(((v161.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v591)[last(&v149)] as u32));
													(((v161.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v395)[last(&v149)] as u32));
													(((v165 as u64)) as *mut u32).write_unaligned(v166);
													(((v161.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v396)[last(&v149)] as u32));
													(((v161.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v568)[last(&v149)] as u32));
													(((v161.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v397)[last(&v149)] as u32));
													(((v161.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v570)[last(&v149)] as u32));
													(((v161.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v399)[last(&v149)] as u32));
													(((v161.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v572)[last(&v149)] as u32));
													(((v161.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v592)[last(&v149)] as u32));
													(((v161.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v398)[last(&v149)] as u32));
													v999 = cne_r(v593, splat(0u32 as u32));
													v1000 = and_r(v149, v999);
													v1001 = any(&v1000);
													if v1001 {
														(((v161.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v593)[last(&v1000)] as u32));
														(((v161.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v594)[last(&v1000)] as i32));
														(((v161.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v595)[last(&v1000)] as u32));
														break 'b100;
													} else {
														break 'b100;
													}
												}
												v1012 = v111.wrapping_add(412u64);
												v1014 = (((v161.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1012 as u64)) as *mut u32).write_unaligned(v1014.wrapping_sub(320u32));
												v1018 = cne_r(v590, splat(0u32 as u32));
												v1019 = and_r(v149, v1018);
												v1020 = any(&v1019);
												if v1020 {
													v1022 = v111.wrapping_add(360u64);
													(((v1022 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v593))[last(&v1019)] as u32));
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
								}
							}
						}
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

/// `wv_same`, called.
pub(super) unsafe fn i76f37b75eea44e09(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>, a10: R<2>, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v53: R<2>;
	let mut v66: u32;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a10), splat(0u32 as u32))));
		v28 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v28, a11);
		v30 = i3e5145232f5ae181(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v31 = ceq_r(v30, a9);
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = add_r(v29, splat(8u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v36), 1);
			v40 = add_r(a8, splat(8u32 as u32));
			v43 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v40), 1);
			v45 = bsl_r(v33, ceq_r(v39, v43), v31);
			(v48, v49, v50) = (v1, splat(0u32 as u32), v45);
			break 'b3;
		} else {
			(v48, v49, v50) = (v1, splat(0u32 as u32), v31);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v51 = any(&v48);
			if v51 {
				v55 = add_r(a8, splat(8u32 as u32));
				v58 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v48, v55), 1);
				v61 = and_r(clt_r(v49, v58), v50);
				v62 = and_r(v48, v61);
				v63 = any(&v62);
				if v63 {
					v66 = (words2(v49)[first(&v62) & 7] as u32);
					v67 = i36d1210723ce58e8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v62, a0, a1, a2, a3, a4, a5, a6, a7, a8, v66);
					v68 = i36d1210723ce58e8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v62, a0, a1, a2, a3, a4, a5, a6, a10, v29, v66);
					v70 = bsl_r(v62, eq64(v67, v68), v50);
					if v63 {
						v74 = bsl_r(v62, add_r(v49, splat(1u32 as u32)), v49);
						(v48, v49, v50) = (v62, v74, v70);
						continue 'l3;
					} else {
						v53 = v70;
						break 'b8;
					}
				} else {
					v53 = v50;
					break 'b8;
				}
			} else {
				v53 = v50;
				break 'b8;
			}
		}
		return v53;
	}
}

/// `blob_find`, called.
pub(super) unsafe fn i77203c0c3c3de3d4(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: R<4>;
	let mut v20: i64;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v36: R<2>;
	let mut v50: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v52: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v96: u64;
	let mut v97: R<2>;
	let mut v100: R<4>;
	let mut v103: u64;
	let mut v104: R<2>;
	let mut v107: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v17 = false;
	v18 = fla((cx.fp as u64).wrapping_add(6400), 368);
	v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
	v21 = fla((cx.fp as u64).wrapping_add(18176), 368);
	i9c41be5a23e72066(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, a0, a1, 0u32, v20);
	v23 = fla((cx.fp as u64).wrapping_add(61440), 368);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(61440), &v3, 368);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v3, 368);
	v26 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v3, v18);
	(v28, v29, v30, v31) = (v3, v26, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = cne_r(v29, splat(4294967295u32 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					(v47, v48, v49) = (v41, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b12: {
							v50 = any(&v47);
							if v50 {
								v63 = and_r(clt_r(v48, splat(4u32 as u32)), v49);
								v64 = and_r(v47, v63);
								v65 = any(&v64);
								if v65 {
									v68 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, a1, v29);
									v69 = fla((cx.fp as u64).wrapping_add(37632), 80);
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, v68);
									v71 = fla((cx.fp as u64).wrapping_add(49664), 80);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v64, 80);
									v73 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, v69, v29, v48);
									v77 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v64, v48), 8);
									v79 = bsl_r(v64, eq64(v73, v77), v49);
									v80 = bic_r(v64, v30);
									v81 = any(&v80);
									if v81 {
										v85 = bsl_r(v80, add_r(v48, splat(1u32 as u32)), v48);
										(v47, v48, v49) = (v80, v85, v79);
										continue 'l7;
									} else {
										v52 = v79;
										break 'b12;
									}
								} else {
									v52 = v49;
									break 'b12;
								}
							} else {
								v52 = v49;
								break 'b12;
							}
						}
						'b17: {
							v53 = bic_r(v41, v30);
							v55 = ceq_r(v52, R([vdupq_n_u32(0); 2]));
							v56 = and_r(v53, v55);
							v57 = bic_r(v53, v56);
							v58 = bic_r(v57, v30);
							v59 = any(&v58);
							if v59 {
								v88 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, a1, v29);
								v89 = fla((cx.fp as u64).wrapping_add(37632), 80);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v88);
								v91 = fla((cx.fp as u64).wrapping_add(49664), 80);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v58, 80);
								v93 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, v89, v29, splat(4u32 as u32));
								(((a3 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v93)))[last(&v58)] as u32));
								v96 = a3.wrapping_add(4u64);
								v97 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, a1, v29);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v97);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v58, 80);
								v100 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, v89, v29, splat(5u32 as u32));
								(((v96 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v100)))[last(&v58)] as u32));
								v103 = a3.wrapping_add(8u64);
								v104 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, a1, v29);
								ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v104);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v58, 80);
								v107 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, v89, v29, splat(6u32 as u32));
								(((v103 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(v107)))[last(&v58)] as u32));
								v110 = bsl_r(v58, splat(if true { u32::MAX } else { 0 }), v31);
								v111 = orr_r(v30, v58);
								(v114, v115) = (v111, v110);
								break 'b17;
							} else {
								(v114, v115) = (v30, v31);
								break 'b17;
							}
						}
						v116 = bic_r(v41, v114);
						v117 = any(&v116);
						if v117 {
							v119 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v116, v18);
							v120 = bsl_r(v116, v119, v29);
							(v28, v29, v30, v31) = (v116, v120, v114, v115);
							continue 'l1;
						} else {
							(v34, v35) = (v114, v115);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v34);
		return bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
	}
}

/// `wave_retract_scan_items_inner`, called.
pub(super) unsafe fn i7740ca29785a4d69(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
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
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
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
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_settle`'s chunk of every lane.
pub(super) unsafe fn i77a9fc9fc4cef9a9(cx: Cx) {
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
	i547e7731fad51f52(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_given`, called.
pub(super) unsafe fn i77ba31d7d3996486(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v111: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v154: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v226: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	'b5: {
		v4 = k;
		v26 = (l64(a0)[first(&v4) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = (l64(a1)[first(&v4) & 7] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v4, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = add64(a0, splat64(184u64 as u64));
				v38 = lda_u64(v37, v4);
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v4);
				v44 = lda_u32(add64(v40, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
				v45 = i1cd38c58c7b913f5(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, v38, v44);
				v46 = ceq_r(v45, splat(4294967295u32 as u32));
				v47 = v46;
				v48 = bic_r(v4, v47);
				v49 = any(&v48);
				if v49 {
					v55 = add64(a0, splat64(192u64 as u64));
					v56 = lda_u64(v55, v48);
					v57 = lda_u64(v55, v48);
					v59 = lda_u32(add64(a0, splat64(200u64 as u64)), v48);
					v61 = lda_u32(add64(v57, splat64(324u64 as u64)), v48);
					v68 = lda_u32(add64(v56, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, v59), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
					v75 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v68), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
					v77 = bsl_r(v48, cne_r(v75, v45), v46);
					v80 = v77;
					break 'b6;
				} else {
					v80 = v46;
					break 'b6;
				}
			}
			'b9: {
				v81 = v80;
				v82 = bic_r(v4, v81);
				v83 = any(&v82);
				if v83 {
					v85 = add64(a0, splat64(208u64 as u64));
					v86 = add64(a0, splat64(192u64 as u64));
					v87 = lda_u64(v86, v82);
					v88 = lda_u64(v86, v82);
					v90 = lda_u32(add64(a0, splat64(200u64 as u64)), v82);
					v92 = lda_u32(add64(v88, splat64(324u64 as u64)), v82);
					v99 = lda_u32(add64(v87, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v92, v90), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v82);
					v100 = if9d87e20a13a2bad(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v82, v85, v99);
					v102 = bsl_r(v82, ceq_r(v100, R([vdupq_n_u32(0); 2])), v80);
					v105 = v102;
					break 'b9;
				} else {
					v105 = v80;
					break 'b9;
				}
			}
			v106 = v105;
			v107 = and_r(v4, v106);
			v108 = bic_r(v4, v107);
			v109 = any(&v108);
			if v109 {
				v111 = lda_u64(v37, v108);
				v118 = lda_u32(add64(v111, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v45), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v108);
				v119 = add64(a0, splat64(192u64 as u64));
				v120 = lda_u64(v119, v108);
				v121 = lda_u64(v119, v108);
				v123 = lda_u32(add64(a0, splat64(200u64 as u64)), v108);
				v125 = lda_u32(add64(v121, splat64(324u64 as u64)), v108);
				v132 = lda_u32(add64(v120, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v125, v123), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v108);
				v134 = ceq_r(v118, splat(4294967295u32 as u32));
				v135 = and_r(v108, v134);
				v136 = orr_r(v107, v135);
				v137 = bic_r(v108, v136);
				v138 = any(&v137);
				if v138 {
					(v143, v144, v145, v146) = (v137, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v136);
					'l14: loop {
						'b19: {
							v147 = any(&v143);
							if v147 {
								v154 = lda_u64(v39, v143);
								v158 = lda_u32(add64(v154, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v143);
								v160 = clt_r(v144, v158);
								v161 = and_r(v143, v160);
								v162 = any(&v161);
								if v162 {
									'b22: {
										v168 = add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v144))));
										v169 = lda_u64(v39, v161);
										v172 = lda_u32(add64(v169, cat_w(v168, R([vdupq_n_u32(0); 2]))), v161);
										v173 = ceq_r(v172, splat(3u32 as u32));
										v174 = v173;
										v175 = and_r(v161, v174);
										v176 = any(&v175);
										if v176 {
											v179 = lda_u64(v37, v175);
											v180 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v175, a0, v179, v45, v118, v132, v144);
											v181 = lda_u64(v37, v175);
											v182 = lda_u64(v39, v175);
											v186 = lda_u32(add64(v182, cat_w(add_r(v168, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v175);
											v189 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v175, a0, v181, v45, v118, v132, and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
											v191 = bsl_r(v175, ne64(v180, v189), v173);
											v194 = v191;
											break 'b22;
										} else {
											v194 = v173;
											break 'b22;
										}
									}
									'b27: {
										v195 = v194;
										v196 = and_r(v161, v195);
										v197 = bsl_r(v196, splat(if false { u32::MAX } else { 0 }), v145);
										v198 = orr_r(v146, v196);
										v199 = bic_r(v161, v198);
										v200 = any(&v199);
										if v200 {
											'b28: {
												v202 = ceq_r(v172, splat(4u32 as u32));
												v204 = orr_r(v202, ceq_r(v172, splat(5u32 as u32)));
												v205 = v204;
												v206 = and_r(v199, v205);
												v207 = any(&v206);
												if v207 {
													v215 = lda_u64(v37, v206);
													v216 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v206, a0, v215, v45, v118, v132, v144);
													v217 = lda_u64(v39, v206);
													v221 = lda_u32(add64(v217, cat_w(add_r(v168, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
													v222 = cat_w(v221, R([vdupq_n_u32(0); 2]));
													v226 = lda_u32(add64(v217, cat_w(add_r(v168, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
													v232 = bsl_r(v206, ne64(v216, orr_r(v222, shl64(cat_w(v226, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v204);
													v235 = v232;
													break 'b28;
												} else {
													v235 = v204;
													break 'b28;
												}
											}
											v236 = v235;
											v237 = and_r(v199, v236);
											v238 = bsl_r(v237, splat(if false { u32::MAX } else { 0 }), v197);
											v239 = orr_r(v198, v237);
											(v210, v211) = (v239, v238);
											break 'b27;
										} else {
											(v210, v211) = (v198, v197);
											break 'b27;
										}
									}
									v212 = bic_r(v161, v210);
									v213 = any(&v212);
									if v213 {
										v242 = bsl_r(v212, add_r(v144, splat(1u32 as u32)), v144);
										(v143, v144, v145, v146) = (v212, v242, v211, v210);
										continue 'l14;
									} else {
										(v149, v150) = (v210, v211);
										break 'b19;
									}
								} else {
									(v149, v150) = (v146, v145);
									break 'b19;
								}
							} else {
								(v149, v150) = (v146, v145);
								break 'b19;
							}
						}
						v151 = bic_r(v137, v149);
						v152 = bsl_r(v151, splat(if true { u32::MAX } else { 0 }), v150);
						v53 = v152;
						break 'b5;
					}
				} else {
					v53 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = ia8c509181cfe2001(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v26, v30, a2);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `merge_ranges_items`'s chunk of every lane.
pub(super) unsafe fn i77f5fd0a37440058(cx: Cx) {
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
	i0518c2480ad0a89b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

