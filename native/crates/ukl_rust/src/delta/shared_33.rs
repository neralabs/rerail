//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_present`, called.
pub(super) unsafe fn i90c41350d2969b83(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: bool;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v65: R<2>;
	let mut v69: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<4>;
	let mut v92: u64;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v100: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	'b3: {
		v3 = k;
		v27 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a2 as u64)) as *const u64).read_unaligned();
		v36 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = sub_r(v43, splat(1u32 as u32));
		v45 = (v27 == 4u32);
		if v45 {
			v47 = (v29 == 1u32);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v45;
			break 'b3;
		}
	}
	'b6: {
		if v50 {
			v52 = i9a45a323cb0884f4(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, a0, a1, a3, a5, a6, v44);
			v54 = ge64s(v52, splat64(((v31 as i64)) as u64));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(if v50 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b10: {
		v58 = v57;
		v59 = and_r(v3, v58);
		v60 = bic_r(v3, v59);
		v61 = any(&v60);
		if v61 {
			(v67, v68) = (v60, 0u32);
			'l9: loop {
				'b15: {
					v69 = any(&v67);
					if v69 {
						v85 = clt_r(splat(v68 as u32), v44);
						v86 = and_r(v67, v85);
						v87 = any(&v86);
						if v87 {
							v90 = fla((cx.fp as u64).wrapping_add(8960), 128);
							v92 = ((v68 as u64)).wrapping_mul(8u64);
							v93 = add64(v90, splat64(v92 as u64));
							v94 = ib867550d7836b192(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v86, a0, a1, a3, a5, a6, v68);
							stj_u64(v86, v94, |j| (((cx.fp as u64).wrapping_add(8960).wrapping_add((v92 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
							v96 = bic_r(v86, v59);
							v97 = any(&v96);
							if v97 {
								v100 = v68.wrapping_add(1u32);
								(v67, v68) = (v96, v100);
								continue 'l9;
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					} else {
						break 'b15;
					}
				}
				v71 = fla((cx.fp as u64).wrapping_add(8960), 128);
				v72 = i5f4aae0f0b93acfa(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v60, a0, a1, a2, a4, v71, v44);
				v73 = ceq_r(v72, splat(0u32 as u32));
				v77 = orr_r(v73, cne_r(and_r(v72, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v78 = and_r(v60, v77);
				v79 = bsl_r(v78, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v80 = orr_r(v59, v78);
				v81 = bic_r(v60, v80);
				v82 = any(&v81);
				if v82 {
					'b22: {
						v104 = sub_r(and_r(v72, splat(268435455u32 as u32)), splat(1u32 as u32));
						v105 = a7;
						v106 = and_r(v81, v105);
						v107 = any(&v106);
						if v107 {
							v111 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
							v114 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v106, v111), 1);
							v116 = bsl_r(v106, cge_r(v104, v114), a7);
							v119 = v116;
							break 'b22;
						} else {
							v119 = a7;
							break 'b22;
						}
					}
					'b25: {
						v120 = v119;
						v121 = and_r(v81, v120);
						v122 = any(&v121);
						if v122 {
							v126 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
							v129 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v121, v126), 1);
							v131 = bsl_r(v121, clt_r(v104, v129), v119);
							v134 = v131;
							break 'b25;
						} else {
							v134 = v119;
							break 'b25;
						}
					}
					'b28: {
						v135 = v134;
						v136 = and_r(v81, v135);
						v137 = any(&v136);
						if v137 {
							v139 = add_r(splat(v36 as u32), a4);
							v143 = ldg_u32_o((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v136, v139), 4);
							v144 = iffd78ce768041283(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v136, a0, v143);
							v146 = lda_u64_o(add64(v144, splat64(600u64 as u64)), v136);
							v152 = lda_u32_o(add64(v144, add64(v146, cat_w(mul_r(splat(4u32 as u32), v104), R([vdupq_n_u32(0); 2])))), v136);
							v154 = bsl_r(v136, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v152.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v134);
							v157 = v154;
							break 'b28;
						} else {
							v157 = v134;
							break 'b28;
						}
					}
					v158 = bsl_r(v81, v157, v79);
					v65 = v158;
					break 'b10;
				} else {
					v65 = v79;
					break 'b10;
				}
			}
		} else {
			v65 = splat(if false { u32::MAX } else { 0 });
			break 'b10;
		}
	}
	return v65;
}

/// `wv_adder`, called.
pub(super) unsafe fn i90f321ab5b1b4498(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: u32;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v33: R<2>;
	let mut v57: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v7 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(v13 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v15), 1);
	v19 = add_r(v18, splat(24u32 as u32));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v19), 1);
	(v24, v25, v26, v27, v28) = (v1, 0u32, splat(v7 as u32), splat(v7 as u32), v5);
	'l1: loop {
		'b6: {
			v29 = any(&v24);
			if v29 {
				v37 = cle_r(splat(v25 as u32), v22);
				v38 = and_r(v24, v37);
				v39 = any(&v38);
				if v39 {
					v42 = i32d651b54b271c86(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v38, a0, a1, v25);
					v43 = add_r(v42, splat(24u32 as u32));
					v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v43), 1);
					v47 = bsl_r(v38, v46, v26);
					v49 = ceq_r(v47, a2);
					v50 = and_r(v38, v49);
					v51 = bsl_r(v50, v42, v27);
					v52 = orr_r(v28, v50);
					v53 = bic_r(v38, v52);
					v54 = any(&v53);
					if v54 {
						v57 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27, v28) = (v53, v57, v47, v51, v52);
						continue 'l1;
					} else {
						(v31, v32) = (v52, v51);
						break 'b6;
					}
				} else {
					(v31, v32) = (v28, v27);
					break 'b6;
				}
			} else {
				(v31, v32) = (v28, v27);
				break 'b6;
			}
		}
		v33 = bic_r(v1, v31);
		return bsl_r(v33, splat(4294967295u32 as u32), v32);
	}
}

/// `span_set`, called.
pub(super) unsafe fn i9138ecd1836eb6b6(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `merge_seal_items`'s chunk of every lane.
pub(super) unsafe fn i91615dc215a652b1(cx: Cx) {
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
	ia6cc1225abda9a1b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_count`'s chunk of every lane.
pub(super) unsafe fn i91cd6263f3726980(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i479ec96d6743bd94(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `seq_val`, called.
pub(super) unsafe fn i91d19e147dcce9d2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v4: i64;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v24: R<4>;
	'b3: {
		v0 = k;
		v4 = 0i64;
		v8 = if242018d7deca7f1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		v9 = lda_u32(a1, v0);
		v11 = ceq_r(v9, splat(0u32 as u32));
		v12 = and_r(v0, v11);
		v13 = bic_r(v0, v11);
		v14 = any(&v12);
		if v14 {
			v16 = add64(a1, splat64(8u64 as u64));
			v17 = lda_u32(v16, v12);
			v18 = lda_u32(v16, v12);
			v20 = i813d844f76a9c3a7(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, a0, a1, a2, cge_r(v18, splat(3u32 as u32)));
			v21 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, v17, v8, v20);
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat64(v4 as u64);
			break 'b3;
		}
	}
	return bsl_w(v13, v8, v24);
}

/// `wave_seed_open_inner`, called.
pub(super) unsafe fn i91e1f1cd01f679e3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v18: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v174: u32;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v169: bool;
	let mut v180: u64;
	let mut v182: u32;
	let mut v187: u32;
	let mut v213: bool;
	let mut v194: u32;
	let mut v220: u32;
	let mut v221: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v203: u32;
	v18 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v18, v113);
			v115 = bic_r(v18, v114);
			v116 = any(&v115);
			if v116 {
				v119 = cne_r(v106, splat(0u32 as u32));
				v120 = and_r(v115, v119);
				v121 = orr_r(v114, v120);
				v122 = bic_r(v115, v121);
				v123 = any(&v122);
				if v123 {
					'b16: {
						v127 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v122, v66, v127);
						v130 = (((v83.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v130 != 0u32)) {
							'b17: {
								(((v128.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v128.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v128.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v128.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v128.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
								v144 = v128.wrapping_add(352u64);
								v146 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								if ((v146 != 0u32)) {
									v174 = 1u32;
									break 'b17;
								} else {
									v174 = 0u32;
									break 'b17;
								}
							}
							'b24: {
								(((v144 as u64)) as *mut u32).write_unaligned(v174);
								(((v128.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v128.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
								v180 = v128.wrapping_add(364u64);
								v182 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								if ((v182 == 1u32)) {
									v187 = 0u32;
									break 'b24;
								} else {
									v187 = 1u32;
									break 'b24;
								}
							}
							(((v180 as u64)) as *mut u32).write_unaligned(v187);
							(((v128.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((v128.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
							if v123 {
								v194 = 0u32;
								'l31: loop {
									(((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v194)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
									if v123 {
										v203 = v194.wrapping_add(1u32);
										if v123 {
											if ((v203 < 16u32)) {
												v194 = v203;
												continue 'l31;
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
					v151 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v122, v66, v151);
					v154 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v156 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v157 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v122, v66, v156);
					v159 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v160 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v122, v66, v159);
					v161 = i09604e20e3a09635(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v122, v152, v157, v128, v160, v154);
					v163 = (((v152.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v164 = 4u32.wrapping_add(v163);
					v169 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v122, v91, 2u32, ((384u32.wrapping_add(4u32.wrapping_mul(v164).wrapping_mul(v161)) as u64)));
					if ((!v169)) {
						return ;
					} else {
						if v123 {
							v213 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v122, v91, 4u32, 384u64);
							if ((!v213)) {
								return ;
							} else {
								if v123 {
									v220 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v221 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v122, v66, v220);
									v223 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v224 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v122, v66, v223);
									(((v221.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v161);
									(((v221.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v164);
									(((v224.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
									(((v224.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v164);
									return ;
								} else {
									return ;
								}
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
}

/// `wv_xany`, called.
pub(super) unsafe fn i9255b8d841764ce3(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v88: R<2>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v21 = add_r(a2, splat(4u32 as u32));
		v24 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v3, v21), 1);
		v25 = id8c06c5274850e59(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v16, v24);
		v27 = ceq_r(v25, splat(4294967295u32 as u32));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			v33 = (((v20.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v33 as u32), a1), splat(2u32 as u32))));
			v40 = ldg_u32_o((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v29, v37), 1);
			v42 = i415039e6579e0da1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v29, a0, a1, v25, a3, v40);
			v44 = ceq_r(v42, splat(4294967295u32 as u32));
			v45 = and_r(v29, v44);
			v46 = orr_r(v28, v45);
			v47 = bic_r(v29, v46);
			v48 = any(&v47);
			if v48 {
				v53 = fla((cx.fp as u64).wrapping_add(9216), 352);
				v54 = fla((cx.fp as u64).wrapping_add(20480), 352);
				ia7fe011fb3d38794(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v47, a0, a1, a2, v25, v42);
				v56 = fla((cx.fp as u64).wrapping_add(65536), 352);
				cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(65536), &v47, 352);
				cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20480), &v47, 352);
				v59 = i500331883cf954c0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v47, v53);
				(v62, v63, v64, v65) = (v47, v59, splat(if false { u32::MAX } else { 0 }), v46);
				'l6: loop {
					'b11: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								v79 = i461bc0ede59819a6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v75, a0, a1, a2, v25, v42, v63);
								v80 = v79;
								v81 = and_r(v75, v80);
								v82 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v64);
								v83 = orr_r(v65, v81);
								v84 = bic_r(v75, v83);
								v85 = any(&v84);
								if v85 {
									v88 = i500331883cf954c0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v84, v53);
									(v62, v63, v64, v65) = (v84, v88, v82, v83);
									continue 'l6;
								} else {
									(v68, v69) = (v83, v82);
									break 'b11;
								}
							} else {
								(v68, v69) = (v65, v64);
								break 'b11;
							}
						} else {
							(v68, v69) = (v65, v64);
							break 'b11;
						}
					}
					v70 = bic_r(v47, v68);
					v71 = bsl_r(v70, splat(if false { u32::MAX } else { 0 }), v69);
					v51 = v71;
					break 'b5;
				}
			} else {
				v51 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v51;
}

/// `clif_f17_cell`, called.
pub(super) unsafe fn i9259716b98ffda08(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u32;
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
		v12 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i23a96802edcc5c36(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v12 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a6, v44);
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

/// `rel_open`, called.
pub(super) unsafe fn i92c225f5ef35919b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: bool) -> R<2> {
	let mut v4: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v48: R<2>;
	let mut v52: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v94: u32;
	let mut v117: R<2>;
	let mut v118: u32;
	let mut v113: R<2>;
	let mut v119: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v121: R<2>;
	let mut v140: u32;
	'b3: {
		v4 = k;
		v21 = add_r(a3, splat(0u32 as u32));
		v24 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v21), 1);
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
		v35 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, mul_r(splat(16u32 as u32), v28), 8u32);
		v36 = 120u32.wrapping_mul(v33);
		v37 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a1, a2, v36, 8u32);
		v38 = ceq_r(v35, splat(4294967295u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(4294967295u32 as u32)));
		v42 = and_r(v4, v41);
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			(v50, v51) = (v43, 0u32);
			'l6: loop {
				'b12: {
					v52 = any(&v50);
					if v52 {
						v56 = clt_r(splat(v51 as u32), v24);
						v57 = and_r(v50, v56);
						v58 = any(&v57);
						if v58 {
							v61 = 16u32.wrapping_mul(v51);
							v62 = add_r(v35, splat(v61 as u32));
							{ let i = words2(v62); stj_u64(v57, splat64((9223372036854775807i64 as i64) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v66 = add_r(v62, splat(8u32 as u32));
							v68 = add64(splat64(a0 as u64), cat_w(v66, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v66); stj_u64(v57, splat64(((-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64))) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v71 = bic_r(v57, v42);
							v72 = any(&v71);
							if v72 {
								v75 = v51.wrapping_add(1u32);
								(v50, v51) = (v71, v75);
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
							v78 = 0u32;
							'l20: loop {
								v79 = add_r(v37, splat(v78 as u32));
								{ let i = words2(v79); stj_u64(v43, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v44 {
									v94 = v78.wrapping_add(8u32);
									if v44 {
										if ((v94 < v36)) {
											v78 = v94;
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
					i839b7cc6c33f79ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(120u32 as u32)), v35, v24, 8u32);
					ia6a3939fa33aa7b1(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a0, add_r(a3, splat(112u32 as u32)), v37, v33, 8u32);
					if a5 {
						v103 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v43, a1, a2, mul_r(splat(8u32 as u32), v28), 8u32);
						v105 = ceq_r(v103, splat(4294967295u32 as u32));
						v106 = and_r(v43, v105);
						v107 = orr_r(v42, v106);
						v108 = bic_r(v43, v107);
						v109 = any(&v108);
						if v109 {
							(v117, v118) = (v108, 0u32);
							'l30: loop {
								'b37: {
									v119 = any(&v117);
									if v119 {
										v126 = clt_r(splat(v118 as u32), v28);
										v127 = and_r(v117, v126);
										v128 = any(&v127);
										if v128 {
											v131 = 8u32.wrapping_mul(v118);
											v132 = add_r(v103, splat(v131 as u32));
											{ let i = words2(v132); stj_u64(v127, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v136 = bic_r(v127, v107);
											v137 = any(&v136);
											if v137 {
												v140 = v118.wrapping_add(1u32);
												(v117, v118) = (v136, v140);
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
								v121 = add_r(a3, splat(216u32 as u32));
								i839b7cc6c33f79ce(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v108, a0, v121, v103, mul_r(splat(8u32 as u32), v24), 1u32);
								v112 = v108;
								break 'b27;
							}
						} else {
							v112 = v108;
							break 'b27;
						}
					} else {
						v112 = v43;
						break 'b27;
					}
				}
				v113 = bsl_r(v112, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v48 = v113;
				break 'b7;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v48;
}

/// `sha_block`, called.
pub(super) unsafe fn i93039b8b60a75ed9(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v11: R<2>;
	let mut v82: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u64;
	let mut v157: u64;
	let mut v159: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v211: u64;
	let mut v213: u64;
	let mut v215: u64;
	let mut v217: u64;
	let mut v219: u64;
	let mut v221: u64;
	let mut v223: u64;
	let mut v225: u64;
	let mut v227: u64;
	let mut v229: u64;
	let mut v231: u64;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v249: u32;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v252: u32;
	let mut v255: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v277: R<4>;
	let mut v279: u64;
	let mut v285: u32;
	let mut v293: u32;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v309: u32;
	let mut v312: u64;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v328: u64;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v343: u64;
	let mut v344: R<4>;
	let mut v347: u64;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v353: u64;
	let mut v355: R<2>;
	let mut v377: u32;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v367: R<2>;
	let mut v368: R<4>;
	let mut v369: R<2>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v373: R<2>;
	let mut v374: R<4>;
	let mut v375: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v412: u64;
	let mut v414: u32;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v464: u32;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v454: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	v11 = k;
	v82 = 0u32;
	v106 = (cx.fp as u64).wrapping_add(1280);
	core::ptr::write_bytes((v106 as u64) as *mut u8, 0, 256);
	(((v106 as u64)) as *mut u32).write_unaligned(1116352408u32);
	v109 = (cx.fp as u64).wrapping_add(1284);
	(((v109 as u64)) as *mut u32).write_unaligned(1899447441u32);
	v111 = (cx.fp as u64).wrapping_add(1288);
	(((v111 as u64)) as *mut u32).write_unaligned(3049323471u32);
	v113 = (cx.fp as u64).wrapping_add(1292);
	(((v113 as u64)) as *mut u32).write_unaligned(3921009573u32);
	v115 = (cx.fp as u64).wrapping_add(1296);
	(((v115 as u64)) as *mut u32).write_unaligned(961987163u32);
	v117 = (cx.fp as u64).wrapping_add(1300);
	(((v117 as u64)) as *mut u32).write_unaligned(1508970993u32);
	v119 = (cx.fp as u64).wrapping_add(1304);
	(((v119 as u64)) as *mut u32).write_unaligned(2453635748u32);
	v121 = (cx.fp as u64).wrapping_add(1308);
	(((v121 as u64)) as *mut u32).write_unaligned(2870763221u32);
	v123 = (cx.fp as u64).wrapping_add(1312);
	(((v123 as u64)) as *mut u32).write_unaligned(3624381080u32);
	v125 = (cx.fp as u64).wrapping_add(1316);
	(((v125 as u64)) as *mut u32).write_unaligned(310598401u32);
	v127 = (cx.fp as u64).wrapping_add(1320);
	(((v127 as u64)) as *mut u32).write_unaligned(607225278u32);
	v129 = (cx.fp as u64).wrapping_add(1324);
	(((v129 as u64)) as *mut u32).write_unaligned(1426881987u32);
	v131 = (cx.fp as u64).wrapping_add(1328);
	(((v131 as u64)) as *mut u32).write_unaligned(1925078388u32);
	v133 = (cx.fp as u64).wrapping_add(1332);
	(((v133 as u64)) as *mut u32).write_unaligned(2162078206u32);
	v135 = (cx.fp as u64).wrapping_add(1336);
	(((v135 as u64)) as *mut u32).write_unaligned(2614888103u32);
	v137 = (cx.fp as u64).wrapping_add(1340);
	(((v137 as u64)) as *mut u32).write_unaligned(3248222580u32);
	v139 = (cx.fp as u64).wrapping_add(1344);
	(((v139 as u64)) as *mut u32).write_unaligned(3835390401u32);
	v141 = (cx.fp as u64).wrapping_add(1348);
	(((v141 as u64)) as *mut u32).write_unaligned(4022224774u32);
	v143 = (cx.fp as u64).wrapping_add(1352);
	(((v143 as u64)) as *mut u32).write_unaligned(264347078u32);
	v145 = (cx.fp as u64).wrapping_add(1356);
	(((v145 as u64)) as *mut u32).write_unaligned(604807628u32);
	v147 = (cx.fp as u64).wrapping_add(1360);
	(((v147 as u64)) as *mut u32).write_unaligned(770255983u32);
	v149 = (cx.fp as u64).wrapping_add(1364);
	(((v149 as u64)) as *mut u32).write_unaligned(1249150122u32);
	v151 = (cx.fp as u64).wrapping_add(1368);
	(((v151 as u64)) as *mut u32).write_unaligned(1555081692u32);
	v153 = (cx.fp as u64).wrapping_add(1372);
	(((v153 as u64)) as *mut u32).write_unaligned(1996064986u32);
	v155 = (cx.fp as u64).wrapping_add(1376);
	(((v155 as u64)) as *mut u32).write_unaligned(2554220882u32);
	v157 = (cx.fp as u64).wrapping_add(1380);
	(((v157 as u64)) as *mut u32).write_unaligned(2821834349u32);
	v159 = (cx.fp as u64).wrapping_add(1384);
	(((v159 as u64)) as *mut u32).write_unaligned(2952996808u32);
	v161 = (cx.fp as u64).wrapping_add(1388);
	(((v161 as u64)) as *mut u32).write_unaligned(3210313671u32);
	v163 = (cx.fp as u64).wrapping_add(1392);
	(((v163 as u64)) as *mut u32).write_unaligned(3336571891u32);
	v165 = (cx.fp as u64).wrapping_add(1396);
	(((v165 as u64)) as *mut u32).write_unaligned(3584528711u32);
	v167 = (cx.fp as u64).wrapping_add(1400);
	(((v167 as u64)) as *mut u32).write_unaligned(113926993u32);
	v169 = (cx.fp as u64).wrapping_add(1404);
	(((v169 as u64)) as *mut u32).write_unaligned(338241895u32);
	v171 = (cx.fp as u64).wrapping_add(1408);
	(((v171 as u64)) as *mut u32).write_unaligned(666307205u32);
	v173 = (cx.fp as u64).wrapping_add(1412);
	(((v173 as u64)) as *mut u32).write_unaligned(773529912u32);
	v175 = (cx.fp as u64).wrapping_add(1416);
	(((v175 as u64)) as *mut u32).write_unaligned(1294757372u32);
	v177 = (cx.fp as u64).wrapping_add(1420);
	(((v177 as u64)) as *mut u32).write_unaligned(1396182291u32);
	v179 = (cx.fp as u64).wrapping_add(1424);
	(((v179 as u64)) as *mut u32).write_unaligned(1695183700u32);
	v181 = (cx.fp as u64).wrapping_add(1428);
	(((v181 as u64)) as *mut u32).write_unaligned(1986661051u32);
	v183 = (cx.fp as u64).wrapping_add(1432);
	(((v183 as u64)) as *mut u32).write_unaligned(2177026350u32);
	v185 = (cx.fp as u64).wrapping_add(1436);
	(((v185 as u64)) as *mut u32).write_unaligned(2456956037u32);
	v187 = (cx.fp as u64).wrapping_add(1440);
	(((v187 as u64)) as *mut u32).write_unaligned(2730485921u32);
	v189 = (cx.fp as u64).wrapping_add(1444);
	(((v189 as u64)) as *mut u32).write_unaligned(2820302411u32);
	v191 = (cx.fp as u64).wrapping_add(1448);
	(((v191 as u64)) as *mut u32).write_unaligned(3259730800u32);
	v193 = (cx.fp as u64).wrapping_add(1452);
	(((v193 as u64)) as *mut u32).write_unaligned(3345764771u32);
	v195 = (cx.fp as u64).wrapping_add(1456);
	(((v195 as u64)) as *mut u32).write_unaligned(3516065817u32);
	v197 = (cx.fp as u64).wrapping_add(1460);
	(((v197 as u64)) as *mut u32).write_unaligned(3600352804u32);
	v199 = (cx.fp as u64).wrapping_add(1464);
	(((v199 as u64)) as *mut u32).write_unaligned(4094571909u32);
	v201 = (cx.fp as u64).wrapping_add(1468);
	(((v201 as u64)) as *mut u32).write_unaligned(275423344u32);
	v203 = (cx.fp as u64).wrapping_add(1472);
	(((v203 as u64)) as *mut u32).write_unaligned(430227734u32);
	v205 = (cx.fp as u64).wrapping_add(1476);
	(((v205 as u64)) as *mut u32).write_unaligned(506948616u32);
	v207 = (cx.fp as u64).wrapping_add(1480);
	(((v207 as u64)) as *mut u32).write_unaligned(659060556u32);
	v209 = (cx.fp as u64).wrapping_add(1484);
	(((v209 as u64)) as *mut u32).write_unaligned(883997877u32);
	v211 = (cx.fp as u64).wrapping_add(1488);
	(((v211 as u64)) as *mut u32).write_unaligned(958139571u32);
	v213 = (cx.fp as u64).wrapping_add(1492);
	(((v213 as u64)) as *mut u32).write_unaligned(1322822218u32);
	v215 = (cx.fp as u64).wrapping_add(1496);
	(((v215 as u64)) as *mut u32).write_unaligned(1537002063u32);
	v217 = (cx.fp as u64).wrapping_add(1500);
	(((v217 as u64)) as *mut u32).write_unaligned(1747873779u32);
	v219 = (cx.fp as u64).wrapping_add(1504);
	(((v219 as u64)) as *mut u32).write_unaligned(1955562222u32);
	v221 = (cx.fp as u64).wrapping_add(1508);
	(((v221 as u64)) as *mut u32).write_unaligned(2024104815u32);
	v223 = (cx.fp as u64).wrapping_add(1512);
	(((v223 as u64)) as *mut u32).write_unaligned(2227730452u32);
	v225 = (cx.fp as u64).wrapping_add(1516);
	(((v225 as u64)) as *mut u32).write_unaligned(2361852424u32);
	v227 = (cx.fp as u64).wrapping_add(1520);
	(((v227 as u64)) as *mut u32).write_unaligned(2428436474u32);
	v229 = (cx.fp as u64).wrapping_add(1524);
	(((v229 as u64)) as *mut u32).write_unaligned(2756734187u32);
	v231 = (cx.fp as u64).wrapping_add(1528);
	(((v231 as u64)) as *mut u32).write_unaligned(3204031479u32);
	v233 = (cx.fp as u64).wrapping_add(1532);
	(((v233 as u64)) as *mut u32).write_unaligned(3329325298u32);
	(v236, v237) = (0u32, splat(v82 as u32));
	'l1: loop {
		'b5: {
			v238 = any(&v11);
			if v238 {
				(v249, v250, v251) = (0u32, v237, splat(0u32 as u32));
				'l4: loop {
					v252 = 64u32.wrapping_mul(a4);
					v255 = v252.wrapping_add(4u32.wrapping_mul(v236)).wrapping_add(v249);
					v257 = clt_r(splat(v255 as u32), a3);
					v258 = and_r(v11, v257);
					v259 = bic_r(v11, v257);
					v263 = lda_u8(add64(a1, cat_w(add_r(a2, splat(v255 as u32)), R([vdupq_n_u32(0); 2]))), v258);
					v265 = bsl_r(v258, v263, v250);
					v267 = ceq_r(splat(v255 as u32), a3);
					v268 = and_r(v259, v267);
					v269 = bic_r(v259, v267);
					v271 = bsl_r(v269, splat(0u32 as u32), bsl_r(v268, splat(128u32 as u32), v265));
					v273 = orr_r(R(core::array::from_fn(|r| vshlq_u32(v251.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))), v271);
					if v238 {
						v285 = v249.wrapping_add(1u32);
						if v238 {
							if ((v285 < 4u32)) {
								(v249, v250, v251) = (v285, v271, v273);
								continue 'l4;
							} else {
								(v275, v276) = (v273, v271);
								break 'b5;
							}
						} else {
							(v275, v276) = (v273, v271);
							break 'b5;
						}
					} else {
						(v275, v276) = (v273, v271);
						break 'b5;
					}
				}
			} else {
				(v275, v276) = (splat(0u32 as u32), v237);
				break 'b5;
			}
		}
		'b14: {
			v277 = fla((cx.fp as u64).wrapping_add(9472), 256);
			v279 = ((v236 as u64)).wrapping_mul(4u64);
			stj_u32(v11, v275, |j| (((cx.fp as u64).wrapping_add(9472).wrapping_add((v279 as u64))).wrapping_add(j as u64 * 256)) as *mut u8);
			if v238 {
				v293 = v236.wrapping_add(1u32);
				if v238 {
					if ((v293 < 16u32)) {
						(v236, v237) = (v293, v276);
						continue 'l1;
					} else {
						break 'b14;
					}
				} else {
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		'b21: {
			v242 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(a3, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			v245 = ceq_r(splat(a4.wrapping_add(1u32) as u32), v242);
			v246 = and_r(v11, v245);
			v247 = any(&v246);
			if v247 {
				v301 = fla((cx.fp as u64).wrapping_add(9528), 256);
				stj_u32(v246, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((29u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64).wrapping_add(9528)).wrapping_add(j as u64 * 256)) as *mut u8);
				v304 = fla((cx.fp as u64).wrapping_add(9532), 256);
				stj_u32(v246, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64).wrapping_add(9532)).wrapping_add(j as u64 * 256)) as *mut u8);
				v309 = 16u32;
				break 'b21;
			} else {
				v309 = 16u32;
				break 'b21;
			}
		}
		'l21: loop {
			'b26: {
				v312 = ((v309.wrapping_sub(15u32) as u64)).wrapping_mul(4u64);
				v313 = add64(v277, splat64(v312 as u64));
				v314 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v315 = R(core::array::from_fn(|r| vshlq_u32(v314.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
				v317 = orr_r(v315, R(core::array::from_fn(|r| vshlq_u32(v314.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))))));
				v318 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v319 = R(core::array::from_fn(|r| vshlq_u32(v318.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32)))));
				v322 = eor_r(v317, orr_r(v319, R(core::array::from_fn(|r| vshlq_u32(v318.0[r], vdupq_n_s32((((14u32 as u32) % 32) as i32)))))));
				v323 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v325 = eor_r(v322, R(core::array::from_fn(|r| vshlq_u32(v323.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))));
				v328 = ((v309.wrapping_sub(2u32) as u64)).wrapping_mul(4u64);
				v329 = add64(v277, splat64(v328 as u64));
				v330 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v331 = R(core::array::from_fn(|r| vshlq_u32(v330.0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
				v333 = orr_r(v331, R(core::array::from_fn(|r| vshlq_u32(v330.0[r], vdupq_n_s32((((15u32 as u32) % 32) as i32))))));
				v334 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v335 = R(core::array::from_fn(|r| vshlq_u32(v334.0[r], vdupq_n_s32(-(((19u32 as u32) % 32) as i32)))));
				v338 = eor_r(v333, orr_r(v335, R(core::array::from_fn(|r| vshlq_u32(v334.0[r], vdupq_n_s32((((13u32 as u32) % 32) as i32)))))));
				v339 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v341 = eor_r(v338, R(core::array::from_fn(|r| vshlq_u32(v339.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v343 = ((v309 as u64)).wrapping_mul(4u64);
				v344 = add64(v277, splat64(v343 as u64));
				v347 = ((v309.wrapping_sub(16u32) as u64)).wrapping_mul(4u64);
				v349 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v347 as u64))) as *const u8, iota(0), 256);
				v350 = add_r(v349, v325);
				v353 = ((v309.wrapping_sub(7u32) as u64)).wrapping_mul(4u64);
				v355 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v353 as u64))) as *const u8, iota(0), 256);
				stj_u32(v11, add_r(add_r(v350, v355), v341), |j| (((cx.fp as u64).wrapping_add(9472).wrapping_add((v343 as u64))).wrapping_add(j as u64 * 256)) as *mut u8);
				if v238 {
					v377 = v309.wrapping_add(1u32);
					if v238 {
						if ((v377 < 64u32)) {
							v309 = v377;
							continue 'l21;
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
			v360 = add64(a0, splat64(0u64 as u64));
			v361 = lda_u32(v360, v11);
			v362 = add64(a0, splat64(4u64 as u64));
			v363 = lda_u32(v362, v11);
			v364 = add64(a0, splat64(8u64 as u64));
			v365 = lda_u32(v364, v11);
			v366 = add64(a0, splat64(12u64 as u64));
			v367 = lda_u32(v366, v11);
			v368 = add64(a0, splat64(16u64 as u64));
			v369 = lda_u32(v368, v11);
			v370 = add64(a0, splat64(20u64 as u64));
			v371 = lda_u32(v370, v11);
			v372 = add64(a0, splat64(24u64 as u64));
			v373 = lda_u32(v372, v11);
			v374 = add64(a0, splat64(28u64 as u64));
			v375 = lda_u32(v374, v11);
			(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v369, v371, v373, v375, 0u32, v361, v363, v365, v367);
			'l29: loop {
				'b34: {
					v394 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32)))));
					v396 = orr_r(v394, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((26u32 as u32) % 32) as i32))))));
					v397 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((11u32 as u32) % 32) as i32)))));
					v400 = eor_r(v396, orr_r(v397, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((21u32 as u32) % 32) as i32)))))));
					v401 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32)))));
					v404 = eor_r(v400, orr_r(v401, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((7u32 as u32) % 32) as i32)))))));
					v405 = and_r(v385, v386);
					v408 = eor_r(v405, and_r(mvn_r(v385), v387));
					v410 = add_r(add_r(v388, v404), v408);
					v412 = ((v389 as u64)).wrapping_mul(4u64);
					v414 = (((v106.wrapping_add(v412) as u64)) as *const u32).read_unaligned();
					v415 = add_r(v410, splat(v414 as u32));
					v417 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v412 as u64))) as *const u8, iota(0), 256);
					v418 = add_r(v415, v417);
					v419 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32)))));
					v421 = orr_r(v419, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((30u32 as u32) % 32) as i32))))));
					v422 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32)))));
					v425 = eor_r(v421, orr_r(v422, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((19u32 as u32) % 32) as i32)))))));
					v426 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((22u32 as u32) % 32) as i32)))));
					v429 = eor_r(v425, orr_r(v426, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32)))))));
					v430 = and_r(v390, v391);
					v432 = eor_r(v430, and_r(v390, v392));
					v434 = eor_r(v432, and_r(v391, v392));
					v435 = add_r(v393, v418);
					v437 = add_r(add_r(v418, v429), v434);
					if v238 {
						v464 = v389.wrapping_add(1u32);
						if v238 {
							if ((v464 < 64u32)) {
								(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v435, v385, v386, v387, v464, v437, v390, v391, v392);
								continue 'l29;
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
				v439 = lda_u32(v360, v11);
				sta_u32(v360, v11, add_r(v439, v437));
				v442 = lda_u32(v362, v11);
				sta_u32(v362, v11, add_r(v442, v390));
				v445 = lda_u32(v364, v11);
				sta_u32(v364, v11, add_r(v445, v391));
				v448 = lda_u32(v366, v11);
				sta_u32(v366, v11, add_r(v448, v392));
				v451 = lda_u32(v368, v11);
				sta_u32(v368, v11, add_r(v451, v435));
				v454 = lda_u32(v370, v11);
				sta_u32(v370, v11, add_r(v454, v385));
				v457 = lda_u32(v372, v11);
				sta_u32(v372, v11, add_r(v457, v386));
				v460 = lda_u32(v374, v11);
				sta_u32(v374, v11, add_r(v460, v387));
				return ;
			}
		}
	}
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
pub(super) unsafe fn i930ff78e33c7a8f1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v44: u64;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v68: bool;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v102: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v120: R<2>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = if1ebdcb272a14029(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<2, 4>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = ibf19862febecc379(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v43 = id123cdc133d1b1bd(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<2, 4>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<2, 4>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = i4a44cf10c100a2d3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v109, a0, a1, a2, 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v120 = add_r(v98, splat(1u32 as u32));
									(v97, v98, v99) = (v116, v120, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<2, 4>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `clif_f16_end`, called.
pub(super) unsafe fn i936ab0ea590a20bc(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v8 = i8a4d387ac97bc9d2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i44b591abf1fde218(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = lda_u32_o(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
	v20 = clt_r(v13, v18);
	v21 = bic_r(v0, v20);
	return bsl_r(v21, v18, v13);
}

/// `chains_finish_items`'s chunk of every lane.
pub(super) unsafe fn i93ddb1c2f5322162(cx: Cx) {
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
	i5d28f4aff12bc8d3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_passes`'s chunk of every lane.
pub(super) unsafe fn i9411911e86e01068(cx: Cx) {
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
	i22250828d3d3f4a0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_places_items_n`, called.
pub(super) unsafe fn i9421f7c83bb97284(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v64: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v55: u32;
	let mut v56: u32;
	let mut v58: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v72: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: u32;
	'b3: {
		v2 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14080);
		i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, a1, a2, true);
		v16 = (cx.fp as u64).wrapping_add(80896);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 208);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		v20 = (((v14.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (((v14.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(20736);
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v26, v22);
		v29 = (cx.fp as u64).wrapping_add(64512);
		core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		core::ptr::copy((v27 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		v32 = (((v24 as u64)) as *const u32).read_unaligned();
		v33 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(61440);
		core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v38 != 0u32)) {
			v64 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v43 = (((v34 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (cx.fp as u64).wrapping_add(25088);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v13);
				v48 = (cx.fp as u64).wrapping_add(76800);
				core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 216);
				v50 = (((v46 as u64)) as *const u32).read_unaligned();
				v51 = (cx.fp as u64).wrapping_add(32000);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v51 as u64) as *mut u8, 216);
				v55 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v56 = v50.wrapping_add(v55);
				core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v58 = (((v34 as u64)) as *const u64).read_unaligned();
				v60 = (((v58.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v61 = v56.wrapping_mul(v60);
				if ((v45 > v61)) {
					v68 = v45;
					break 'b6;
				} else {
					v68 = v61;
					break 'b6;
				}
			}
			'b9: {
				v69 = (cx.fp as u64).wrapping_add(38912);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v13);
				core::ptr::copy((v48 as u64) as *const u8, (v69 as u64) as *mut u8, 216);
				v72 = (((v69 as u64)) as *const u32).read_unaligned();
				v73 = (cx.fp as u64).wrapping_add(45824);
				i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v13, v33);
				v75 = (cx.fp as u64).wrapping_add(98304);
				core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 472);
				v78 = (((v73.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
				v80 = v72.wrapping_mul(v78.wrapping_add(1u32));
				if ((v68 > v80)) {
					v85 = v68;
					break 'b9;
				} else {
					v85 = v80;
					break 'b9;
				}
			}
			v86 = i7ca2e0a95151121e(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v20);
			core::ptr::copy((v23 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
			v88 = (((v34 as u64)) as *const u64).read_unaligned();
			v90 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v91 = v86.wrapping_mul(v90);
			if ((v85 > v91)) {
				v64 = v85;
				break 'b3;
			} else {
				v64 = v91;
				break 'b3;
			}
		}
	}
	return v64;
}

/// `order_open_items_inner`, called.
pub(super) unsafe fn i94b35ed9a907d6ae(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ida11ec7e038226d4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `seq_b`, called.
pub(super) unsafe fn i94baae38fb9203f7(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) {
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u64;
	'b3: {
		v0 = k;
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		if ((a2 == 0u32)) {
			v40 = 3u32;
			break 'b3;
		} else {
			v40 = 4u32;
			break 'b3;
		}
	}
	v51 = (((v25.wrapping_add(((v29.wrapping_add(v27.wrapping_add(a1).wrapping_mul(v31).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	v52 = v51.wrapping_add(a2);
	v58 = v33.wrapping_add(2u32.wrapping_mul(a1).wrapping_add(a2).wrapping_mul(v35).wrapping_add(0u32).wrapping_mul(64u32));
	v59 = (cx.fp as u64).wrapping_add(5120);
	(((v59.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v40);
	(((v59.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v59.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(a2);
	(((v59.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v59.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v59.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v52);
	(((v59.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v58);
	(((v59.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(64u32);
	return ;
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn i951695fbf460dc20(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	v8 = (a2 ^ a3);
	v9 = (v8 as u32);
	v11 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = v11.wrapping_shl(16u32 as u32);
	v14 = (v12 | v11.wrapping_shr(16u32 as u32));
	v15 = v9.wrapping_shl(16u32 as u32);
	v17 = (v15 | v9.wrapping_shr(16u32 as u32));
	v18 = (v9 ^ v14);
	v20 = v18.wrapping_mul(((18446744072069020081u64 as u32)));
	v21 = (v11 ^ v17);
	v23 = v21.wrapping_mul(((18446744071661406839u64 as u32)));
	v25 = (v20 ^ v20.wrapping_shr(15u32 as u32));
	v27 = (v23 ^ v23.wrapping_shr(13u32 as u32));
	v29 = (v25 ^ v27.wrapping_shr(16u32 as u32));
	v31 = (v27 ^ v25.wrapping_shr(16u32 as u32));
	v32 = (v29 as u64);
	return (((((v31 as u64)).wrapping_shl(32u64 as u32)) | v32));
}

/// `k0_walk`, called.
pub(super) unsafe fn i9589a3e93e203e91(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v8: u32;
	let mut v46: u32;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v65: R<2>;
	let mut v73: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v110: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: u64;
	let mut v169: i64;
	let mut v170: i64;
	let mut v171: i64;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v221: u64;
	let mut v222: u64;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v276: i64;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v287: bool;
	let mut v458: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v315: bool;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v375: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v349: i64;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v388: i64;
	let mut v389: R<4>;
	let mut v390: i64;
	let mut v392: i64;
	let mut v393: R<4>;
	let mut v397: R<2>;
	let mut v398: u32;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v406: R<2>;
	let mut v410: R<2>;
	let mut v408: R<2>;
	let mut v411: u32;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v428: i64;
	let mut v429: i64;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v445: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v46 = i7fbea5e7797258a3(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if ((((v46 & 65535u32)) != 21u32)) {
			(((a3 as u64)) as *mut u32).write_unaligned(a2);
			(v53, v54, v55) = (v6, v1, 4u32);
			break 'b3;
		} else {
			(v53, v54, v55) = (v1, v6, v8);
			break 'b3;
		}
	}
	'b7: {
		v56 = any(&v53);
		if v56 {
			v58 = a0.wrapping_add(8u64);
			v59 = (((v58 as u64)) as *const u64).read_unaligned();
			v60 = a0.wrapping_add(32u64);
			v61 = (((v58 as u64)) as *const u64).read_unaligned();
			v62 = ibb6155bdb10192d3(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v53, v59, v60, v61, splat(a2 as u32));
			(v67, v68, v69, v70, v71, v72) = (v53, v62, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v73 = any(&v67);
					if v73 {
						v84 = cne_r(v68, splat(4294967295u32 as u32));
						v85 = and_r(v67, v84);
						v86 = any(&v85);
						if v86 {
							v89 = i9b6541a573b2173f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v85, a0, v68);
							v93 = bsl_r(v85, R(core::array::from_fn(|r| vshlq_u32(and_r(v89, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v69);
							v95 = ceq_r(v93, splat(26u32 as u32));
							v96 = and_r(v85, v95);
							v98 = ceq_r(v70, splat(0u32 as u32));
							v99 = and_r(v96, v98);
							v100 = bic_r(v96, v98);
							v102 = bsl_r(v100, v72, bsl_r(v99, v68, v71));
							v103 = bsl_r(v96, v102, v72);
							v105 = bsl_r(v96, add_r(v70, splat(1u32 as u32)), v70);
							v106 = bic_r(v85, v54);
							v107 = any(&v106);
							if v107 {
								v110 = i54e9bc48648f013b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v106, a0, a2, v68);
								(v67, v68, v69, v70, v71, v72) = (v106, v110, v93, v105, v102, v103);
								continue 'l6;
							} else {
								(v75, v76) = (v105, v103);
								break 'b12;
							}
						} else {
							(v75, v76) = (v70, v72);
							break 'b12;
						}
					} else {
						(v75, v76) = (v70, v72);
						break 'b12;
					}
				}
				'b17: {
					v77 = bic_r(v53, v54);
					v79 = cne_r(v75, splat(1u32 as u32));
					v80 = and_r(v77, v79);
					v81 = any(&v80);
					if v81 {
						(((a3 as u64)) as *mut u32).write_unaligned(a2);
						v114 = bsl_r(v80, splat(5u32 as u32), splat(v55 as u32));
						v115 = orr_r(v54, v80);
						(v118, v119) = (v115, v114);
						break 'b17;
					} else {
						(v118, v119) = (v54, splat(v55 as u32));
						break 'b17;
					}
				}
				v120 = bic_r(v77, v118);
				v121 = any(&v120);
				if v121 {
					'b22: {
						v123 = ia8ca5fa587322523(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v120, a0, v76, 29u32);
						v125 = cne_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v120, v125);
						v127 = any(&v126);
						if v127 {
							(((a3 as u64)) as *mut u32).write_unaligned((words2(v76)[last(&v126)] as u32));
							v131 = bsl_r(v126, splat(6u32 as u32), v119);
							v132 = orr_r(v118, v126);
							(v135, v136) = (v132, v131);
							break 'b22;
						} else {
							(v135, v136) = (v118, v119);
							break 'b22;
						}
					}
					v137 = bic_r(v120, v135);
					v138 = any(&v137);
					if v138 {
						'b27: {
							v140 = ica0ea590f8a2d516(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v137, a0, a2, 28u32);
							v142 = cne_r(v140, splat(4294967295u32 as u32));
							v143 = and_r(v137, v142);
							v144 = any(&v143);
							if v144 {
								(((a3 as u64)) as *mut u32).write_unaligned(a2);
								v148 = bsl_r(v143, splat(7u32 as u32), v136);
								v149 = orr_r(v135, v143);
								(v152, v153) = (v149, v148);
								break 'b27;
							} else {
								(v152, v153) = (v135, v136);
								break 'b27;
							}
						}
						v154 = bic_r(v137, v152);
						v155 = any(&v154);
						if v155 {
							v157 = (cx.fp as u64).wrapping_add(1792);
							v158 = i577b1a4338253b6b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v154, a0, v76, v157, a3);
							v160 = cne_r(v158, splat(4294967295u32 as u32));
							v161 = and_r(v154, v160);
							v162 = bsl_r(v161, v158, v153);
							v163 = orr_r(v152, v161);
							v164 = bic_r(v154, v163);
							v165 = any(&v164);
							if v165 {
								'b34: {
									v168 = a0.wrapping_add(168u64);
									v169 = (((v168 as u64)) as *const i64).read_unaligned();
									v170 = (a2 as i64);
									v171 = (((v157 as u64)) as *const i64).read_unaligned();
									i13687346e70cccaf(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v164, a1, 0u32, splat64(v169 as u64), splat64(v170 as u64), splat64(v171 as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v173 = ia8ca5fa587322523(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v164, a0, v76, 30u32);
									v175 = cne_r(v173, splat(4294967295u32 as u32));
									v176 = and_r(v164, v175);
									v177 = any(&v176);
									if v177 {
										v180 = i53a0c2f2a1012ee6(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v176, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), v173, a3);
										v182 = cne_r(v180, splat(4294967295u32 as u32));
										v183 = and_r(v176, v182);
										v184 = bsl_r(v183, v180, v162);
										v185 = orr_r(v163, v183);
										(v188, v189) = (v185, v184);
										break 'b34;
									} else {
										(v188, v189) = (v163, v162);
										break 'b34;
									}
								}
								v190 = bic_r(v164, v188);
								v191 = any(&v190);
								if v191 {
									v193 = ica0ea590f8a2d516(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v190, a0, a2, 27u32);
									v195 = ceq_r(v193, splat(4294967295u32 as u32));
									v196 = and_r(v190, v195);
									v197 = bsl_r(v196, splat(4294967295u32 as u32), v189);
									v198 = orr_r(v188, v196);
									v199 = bic_r(v190, v198);
									v200 = any(&v199);
									if v200 {
										'b41: {
											v203 = i9b6541a573b2173f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v199, a0, v193);
											v206 = cne_r(and_r(v203, splat(65535u32 as u32)), splat(23u32 as u32));
											v207 = and_r(v199, v206);
											v208 = any(&v207);
											if v208 {
												(((a3 as u64)) as *mut u32).write_unaligned((words2(v193)[last(&v207)] as u32));
												v212 = bsl_r(v207, splat(8u32 as u32), v197);
												v213 = orr_r(v198, v207);
												(v216, v217) = (v213, v212);
												break 'b41;
											} else {
												(v216, v217) = (v198, v197);
												break 'b41;
											}
										}
										v218 = bic_r(v199, v216);
										v219 = any(&v218);
										if v219 {
											v221 = (((v58 as u64)) as *const u64).read_unaligned();
											v222 = (((v58 as u64)) as *const u64).read_unaligned();
											v223 = ibb6155bdb10192d3(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v218, v221, v60, v222, v193);
											(v226, v227, v228, v229, v230, v231, v232, v233) = (v218, v223, v216, splat(v8 as u32), splat((0i64 as i32) as u32), v217, splat(v8 as u32), splat(v8 as u32));
											'l44: loop {
												'b49: {
													v234 = any(&v226);
													if v234 {
														v242 = cne_r(v227, splat(4294967295u32 as u32));
														v243 = and_r(v226, v242);
														v244 = any(&v243);
														if v244 {
															'b54: {
																v247 = i59716471cacb4586(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v243, a0, v227);
																v249 = ceq_r(v247, R([vdupq_n_u32(0); 2]));
																v250 = and_r(v243, v249);
																v251 = bic_r(v243, v250);
																v252 = bic_r(v251, v228);
																v253 = any(&v252);
																if v253 {
																	'b55: {
																		v256 = i9b6541a573b2173f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v252, a0, v227);
																		v258 = bsl_r(v252, and_r(v256, splat(65535u32 as u32)), v229);
																		v260 = ceq_r(v258, splat(25u32 as u32));
																		v261 = and_r(v252, v260);
																		v262 = bic_r(v252, v260);
																		v263 = any(&v261);
																		if v263 {
																			v276 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																			v277 = i24f397f7d0dd3287(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v261, a0, a1, splat(a2 as u32), v230, splat64(v276 as u64), v227, a3);
																			v279 = cne_r(v277, splat(4294967295u32 as u32));
																			v280 = and_r(v261, v279);
																			v281 = bsl_r(v280, v277, v231);
																			v282 = orr_r(v228, v280);
																			(v285, v286) = (v281, v282);
																			break 'b55;
																		} else {
																			(v285, v286) = (v231, v228);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v287 = any(&v262);
																		if v287 {
																			'b65: {
																				v290 = ceq_r(v258, splat(26u32 as u32));
																				v291 = and_r(v262, v290);
																				v292 = bic_r(v262, v290);
																				v293 = any(&v291);
																				if v293 {
																					'b66: {
																						v305 = ia8ca5fa587322523(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v291, a0, v227, 33u32);
																						v307 = ceq_r(v305, splat(4294967295u32 as u32));
																						v308 = and_r(v291, v307);
																						v309 = any(&v308);
																						if v309 {
																							(((a3 as u64)) as *mut u32).write_unaligned((words2(v227)[last(&v308)] as u32));
																							v318 = bsl_r(v308, splat(9u32 as u32), v285);
																							v319 = orr_r(v286, v308);
																							(v322, v323) = (v319, v318);
																							break 'b66;
																						} else {
																							(v322, v323) = (v286, v285);
																							break 'b66;
																						}
																					}
																					v324 = bic_r(v291, v250);
																					v325 = bic_r(v324, v322);
																					v326 = any(&v325);
																					if v326 {
																						'b78: {
																							v328 = i9b6541a573b2173f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v325, a0, v305);
																							v330 = bsl_r(v325, and_r(v328, splat(65535u32 as u32)), v232);
																							v332 = cne_r(v330, splat(25u32 as u32));
																							v333 = and_r(v325, v332);
																							v334 = any(&v333);
																							if v334 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v305)[last(&v333)] as u32));
																								v338 = bsl_r(v333, splat(10u32 as u32), v323);
																								v339 = orr_r(v322, v333);
																								(v342, v343) = (v339, v338);
																								break 'b78;
																							} else {
																								(v342, v343) = (v322, v323);
																								break 'b78;
																							}
																						}
																						v344 = bic_r(v325, v250);
																						v345 = bic_r(v344, v342);
																						v346 = any(&v345);
																						if v346 {
																							v349 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																							v350 = i24f397f7d0dd3287(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v345, a0, a1, splat(a2 as u32), v230, splat64(v349 as u64), v305, a3);
																							v352 = cne_r(v350, splat(4294967295u32 as u32));
																							v353 = and_r(v345, v352);
																							v354 = bsl_r(v353, v350, v343);
																							v355 = orr_r(v342, v353);
																							(v312, v313, v314) = (v354, v355, v330);
																							break 'b65;
																						} else {
																							(v312, v313, v314) = (v343, v342, v330);
																							break 'b65;
																						}
																					} else {
																						(v312, v313, v314) = (v323, v322, v232);
																						break 'b65;
																					}
																				} else {
																					(v312, v313, v314) = (v285, v286, v232);
																					break 'b65;
																				}
																			}
																			v315 = any(&v292);
																			if v315 {
																				'b77: {
																					v359 = ceq_r(v258, splat(27u32 as u32));
																					v360 = and_r(v292, v359);
																					v361 = bic_r(v292, v359);
																					v362 = any(&v360);
																					if v362 {
																						'b79: {
																							v365 = ia8ca5fa587322523(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v360, a0, v227, 35u32);
																							v367 = ceq_r(v365, splat(4294967295u32 as u32));
																							v368 = and_r(v360, v367);
																							v369 = any(&v368);
																							if v369 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v227)[last(&v368)] as u32));
																								v378 = bsl_r(v368, splat(11u32 as u32), v312);
																								v379 = orr_r(v313, v368);
																								(v382, v383) = (v379, v378);
																								break 'b79;
																							} else {
																								(v382, v383) = (v313, v312);
																								break 'b79;
																							}
																						}
																						v384 = bic_r(v360, v250);
																						v385 = bic_r(v384, v382);
																						v386 = any(&v385);
																						if v386 {
																							v388 = (((v168 as u64)) as *const i64).read_unaligned();
																							v389 = sx64(v230);
																							v390 = ((-1i64 as i32) as i64);
																							v392 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																							v393 = i1187b1ca729a91e0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v385, a0, v365);
																							i13687346e70cccaf(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v385, a1, 1u32, splat64(v388 as u64), splat64(v170 as u64), v389, v390, splat64(v392 as u64), v393);
																							if v386 {
																								(v397, v398, v399, v400, v401) = (v385, 0u32, v233, v383, v382);
																								'l88: loop {
																									'b91: {
																										if ((v398 == 0u32)) {
																											v406 = bsl_r(v397, splat(34u32 as u32), v399);
																											v410 = v406;
																											break 'b91;
																										} else {
																											v408 = bsl_r(v397, splat(36u32 as u32), v399);
																											v410 = v408;
																											break 'b91;
																										}
																									}
																									'b94: {
																										v411 = (words2(v410)[first(&v397) & 7] as u32);
																										v412 = ia8ca5fa587322523(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v397, a0, v227, v411);
																										v414 = ceq_r(v412, splat(4294967295u32 as u32));
																										v415 = and_r(v397, v414);
																										v416 = any(&v415);
																										if v416 {
																											(((a3 as u64)) as *mut u32).write_unaligned((words2(v227)[last(&v415)] as u32));
																											v419 = bsl_r(v415, splat(12u32 as u32), v400);
																											v420 = orr_r(v401, v415);
																											(v423, v424) = (v420, v419);
																											break 'b94;
																										} else {
																											(v423, v424) = (v401, v400);
																											break 'b94;
																										}
																									}
																									'b97: {
																										v425 = bic_r(v397, v423);
																										v426 = any(&v425);
																										if v426 {
																											v428 = (((v168 as u64)) as *const i64).read_unaligned();
																											v429 = (v398 as i64);
																											i13687346e70cccaf(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v425, a1, 2u32, splat64(v428 as u64), splat64(v170 as u64), v389, v390, splat64(v429 as u64), cat_w(v412, R([vdupq_n_u32(0); 2])));
																											v432 = ia38b2cdb459277ab(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v425, a0, a1, v412, a3);
																											v434 = cne_r(v432, splat(4294967295u32 as u32));
																											v435 = and_r(v425, v434);
																											v436 = bsl_r(v435, v432, v424);
																											v437 = orr_r(v423, v435);
																											(v440, v441) = (v437, v436);
																											break 'b97;
																										} else {
																											(v440, v441) = (v423, v424);
																											break 'b97;
																										}
																									}
																									v442 = bic_r(v397, v440);
																									v443 = any(&v442);
																									if v443 {
																										v445 = v398.wrapping_add(1u32);
																										if v443 {
																											if ((v445 < 2u32)) {
																												(v397, v398, v399, v400, v401) = (v442, v445, v410, v441, v440);
																												continue 'l88;
																											} else {
																												(v372, v373, v374) = (v441, v440, v410);
																												break 'b77;
																											}
																										} else {
																											(v372, v373, v374) = (v441, v440, v410);
																											break 'b77;
																										}
																									} else {
																										(v372, v373, v374) = (v441, v440, v410);
																										break 'b77;
																									}
																								}
																							} else {
																								(v372, v373, v374) = (v383, v382, v233);
																								break 'b77;
																							}
																						} else {
																							(v372, v373, v374) = (v383, v382, v233);
																							break 'b77;
																						}
																					} else {
																						(v372, v373, v374) = (v312, v313, v233);
																						break 'b77;
																					}
																				}
																				v375 = any(&v361);
																				if v375 {
																					(((a3 as u64)) as *mut u32).write_unaligned((words2(v227)[last(&v361)] as u32));
																					v454 = bsl_r(v361, splat(13u32 as u32), v372);
																					v455 = orr_r(v373, v361);
																					(v296, v297, v298, v299) = (v455, v454, v314, v374);
																					break 'b62;
																				} else {
																					(v296, v297, v298, v299) = (v373, v372, v314, v374);
																					break 'b62;
																				}
																			} else {
																				(v296, v297, v298, v299) = (v313, v312, v314, v233);
																				break 'b62;
																			}
																		} else {
																			(v296, v297, v298, v299) = (v286, v285, v232, v233);
																			break 'b62;
																		}
																	}
																	v300 = bic_r(v252, v250);
																	v301 = bic_r(v300, v296);
																	v303 = bsl_r(v301, add_r(v230, splat((1i64 as i32) as u32)), v230);
																	(v266, v267, v268, v269, v270, v271) = (v296, v258, v303, v297, v298, v299);
																	break 'b54;
																} else {
																	(v266, v267, v268, v269, v270, v271) = (v228, v229, v230, v231, v232, v233);
																	break 'b54;
																}
															}
															v272 = bic_r(v243, v266);
															v273 = any(&v272);
															if v273 {
																v458 = i0435b2b106429e90(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v272, a0, v193, v227);
																(v226, v227, v228, v229, v230, v231, v232, v233) = (v272, v458, v266, v267, v268, v269, v270, v271);
																continue 'l44;
															} else {
																(v236, v237) = (v266, v269);
																break 'b49;
															}
														} else {
															(v236, v237) = (v228, v231);
															break 'b49;
														}
													} else {
														(v236, v237) = (v228, v231);
														break 'b49;
													}
												}
												v238 = bic_r(v218, v236);
												v239 = bsl_r(v238, splat(4294967295u32 as u32), v237);
												v65 = v239;
												break 'b7;
											}
										} else {
											v65 = v217;
											break 'b7;
										}
									} else {
										v65 = v197;
										break 'b7;
									}
								} else {
									v65 = v189;
									break 'b7;
								}
							} else {
								v65 = v162;
								break 'b7;
							}
						} else {
							v65 = v153;
							break 'b7;
						}
					} else {
						v65 = v136;
						break 'b7;
					}
				} else {
					v65 = v119;
					break 'b7;
				}
			}
		} else {
			v65 = splat(v55 as u32);
			break 'b7;
		}
	}
	return v65;
}

/// `semi_change_clear_items`'s chunk of every lane.
pub(super) unsafe fn i95bfae155440af98(cx: Cx) {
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
	ie7ee3fe8cbdc9139(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_scan_items`'s chunk of every lane.
pub(super) unsafe fn i95d90d8409be5542(cx: Cx) {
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
	i1d3d701a29d79b9c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

