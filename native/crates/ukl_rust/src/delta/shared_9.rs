//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_head_col`, called.
pub(super) unsafe fn i22738fc79bb0941e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v18: i64;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v96: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v132: R<4>;
	let mut v136: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	'b5: {
		v1 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v18 = 0i64;
		v21 = (l64(a0)[first(&v1) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = (l64(a1)[first(&v1) & 7] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a2)[first(&v1) & 7] as u64);
		v32 = eq64(a2, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v1) & 7] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a4)[first(&v1) & 7] as u64);
		v42 = eq64(a4, splat64(v40 as u64));
		v43 = bic_r(v1, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a5)[first(&v1) & 7] as u64);
		v47 = eq64(a5, splat64(v45 as u64));
		v48 = bic_r(v1, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a6)[first(&v1) & 7] as u64);
		v52 = eq64(a6, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v57 = add64(a6, splat64(324u64 as u64));
				v58 = lda_u32(v57, v1);
				v65 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v58, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v66 = i30a9eb8ad52494b1(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v1, a1, v65);
				v68 = cne_r(v66, splat(0u32 as u32));
				v69 = and_r(v1, v68);
				v70 = any(&v69);
				if v70 {
					v76 = fla((cx.fp as u64).wrapping_add(37376), 256);
					cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 256), l64(a0), &v69, 176);
					v78 = fla((cx.fp as u64).wrapping_add(37552), 256);
					{ let i = words2(iota(0)); stj_u64(v69, a1, |j| (((cx.fp as u64).wrapping_add(37552)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v80 = fla((cx.fp as u64).wrapping_add(37560), 256);
					{ let i = words2(iota(0)); stj_u64(v69, a4, |j| (((cx.fp as u64).wrapping_add(37560)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v82 = fla((cx.fp as u64).wrapping_add(37568), 256);
					{ let i = words2(iota(0)); stj_u64(v69, a6, |j| (((cx.fp as u64).wrapping_add(37568)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v84 = fla((cx.fp as u64).wrapping_add(37576), 256);
					{ let i = words2(iota(0)); stj_u32(v69, a7, |j| (((cx.fp as u64).wrapping_add(37576)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					cpy(at((cx.fp as u64).wrapping_add(37376).wrapping_add(208u64), iota(0), 256), l64(a5), &v69, 48);
					v88 = fla((cx.fp as u64).wrapping_add(45568), 256);
					cpyb((cx.fp as u64).wrapping_add(45568), (cx.fp as u64).wrapping_add(37376), &v69, 256);
					v90 = fla((cx.fp as u64).wrapping_add(9216), 256);
					cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(45568), &v69, 256);
					v96 = ic1c09fd5f8fb36e1(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v69, v90, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
					(v99, v100) = (v69, v96);
					break 'b6;
				} else {
					(v99, v100) = (v12, splat64(v18 as u64));
					break 'b6;
				}
			}
			v101 = bic_r(v1, v99);
			v102 = any(&v101);
			if v102 {
				'b11: {
					v104 = lda_u32(v57, v101);
					v111 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v101);
					v112 = fla((cx.fp as u64).wrapping_add(17664), 168);
					v113 = fla((cx.fp as u64).wrapping_add(23040), 168);
					v114 = (l64(a0)[first(&v101) & 7] as u64);
					v116 = eq64(a0, splat64(v114 as u64));
					v117 = bic_r(v101, v116);
					v118 = (l64(a2)[first(&v101) & 7] as u64);
					v120 = eq64(a2, splat64(v118 as u64));
					v121 = bic_r(v101, v120);
					v122 = orr_r(v117, v121);
					v123 = (l64(a3)[first(&v101) & 7] as u64);
					v125 = eq64(a3, splat64(v123 as u64));
					v126 = bic_r(v101, v125);
					v127 = orr_r(v122, v126);
					v128 = any(&v127);
					if v128 {
						ib8c387e8e022f773(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v101, a0, a2, v111, a3);
						v132 = fla((cx.fp as u64).wrapping_add(40960), 168);
						cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(40960), &v101, 168);
						break 'b11;
					} else {
						i459eabcde7a20d86(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v101, v114, v118, v111, v123);
						v136 = fla((cx.fp as u64).wrapping_add(40960), 168);
						cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(40960), &v101, 168);
						break 'b11;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(23040), &v101, 168);
				v146 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v111), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v101);
				v147 = v146;
				v152 = i166a9b99bfe48624(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v101, a1, v112, v147, a6, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
				v153 = bsl_w(v101, v152, v100);
				v74 = v153;
				break 'b5;
			} else {
				v74 = v100;
				break 'b5;
			}
		} else {
			v72 = i6b1298c3b7ccd7e1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v21, v25, v30, v35, v40, v45, v50, a7, a8, a9);
			v74 = v72;
			break 'b5;
		}
	}
	return v74;
}

/// `due_to_merge`, called.
pub(super) unsafe fn i2277a855a451a488(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	(v12, v13, v14, v15, v16) = (v2, splat(a1 as u32), splat(a2 as u32), v7, splat(1u32 as u32));
	'l1: loop {
		v17 = any(&v12);
		if v17 {
			v20 = cne_r(v13, splat(4294967295u32 as u32));
			v21 = and_r(v12, v20);
			v22 = any(&v21);
			if v22 {
				v25 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v21, a0, v13);
				v27 = lda_u32(add64(v25, splat64(360u64 as u64)), v21);
				v29 = lda_u32(add64(v25, splat64(364u64 as u64)), v21);
				v30 = add_r(v27, v29);
				v33 = cle_r(v14, R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-1)))));
				v34 = and_r(v21, v33);
				v35 = orr_r(v15, v34);
				v36 = bic_r(v21, v35);
				v37 = any(&v36);
				if v37 {
					v41 = bsl_r(v36, add_r(v14, v30), v14);
					v43 = bsl_r(v36, add_r(v16, splat(1u32 as u32)), v16);
					v44 = fla((cx.fp as u64).wrapping_add(7424), 80);
					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v36, a0, v13);
					v46 = fla((cx.fp as u64).wrapping_add(19456), 80);
					cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(19456), &v36, 80);
					v49 = ld_u32(((cx.fp as u64).wrapping_add(7424).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v50 = bsl_r(v36, v49, v13);
					(v12, v13, v14, v15, v16) = (v36, v50, v41, v35, v43);
					continue 'l1;
				} else {
					(v12, v13, v14, v15, v16) = (v36, v13, v14, v35, v16);
					continue 'l1;
				}
			} else {
				return v16;
			}
		} else {
			return v16;
		}
	}
}

/// `change_rows_header_inner`, called.
pub(super) unsafe fn i22f4fb34349c46f7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v6, v85);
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
		v96 = and_r(v6, v95);
		v97 = bic_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_header`'s chunk of every lane.
pub(super) unsafe fn i22f69f6ddebb69be(cx: Cx) {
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
	idaf6679b3ac92298(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_pick`, called.
pub(super) unsafe fn i232e47576ad76c5c(cx: Cx, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v7: R<2>;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: i64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: bool;
	let mut v81: u64;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: bool;
	let mut v157: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: i64;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: i64;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: i64;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: u32;
	let mut v196: u64;
	let mut v197: u64;
	let mut v199: u64;
	v4 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = (cx.fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v14 as u64) as *mut u8, 248);
	v16 = (cx.fp as u64).wrapping_add(88);
	v17 = ((((v16 as u64)) as *const u8).read_unaligned() != 0);
	if v17 {
		v19 = v14.wrapping_add(96u64);
		v20 = (cx.fp as u64).wrapping_add(12800);
		core::ptr::copy((v19 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v23 = (cx.fp as u64).wrapping_add(7936);
			v24 = (cx.fp as u64).wrapping_add(84);
			v25 = (((v24 as u64)) as *const u32).read_unaligned();
			v26 = (((v14 as u64)) as *const i64).read_unaligned();
			v27 = (cx.fp as u64).wrapping_add(15360);
			(((v27 as u64)) as *mut u32).write_unaligned(0u32);
			v29 = (cx.fp as u64).wrapping_add(15364);
			(((v29 as u64)) as *mut u32).write_unaligned(0u32);
			v31 = (cx.fp as u64).wrapping_add(15368);
			(((v31 as u64)) as *mut u32).write_unaligned(0u32);
			v33 = (cx.fp as u64).wrapping_add(15372);
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			v35 = (cx.fp as u64).wrapping_add(15376);
			(((v35 as u64)) as *mut u32).write_unaligned(v25);
			v37 = (cx.fp as u64).wrapping_add(15384);
			(((v37 as u64)) as *mut i64).write_unaligned(v26);
			v39 = (cx.fp as u64).wrapping_add(15392);
			(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v41 = (cx.fp as u64).wrapping_add(15400);
			(((v41 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v43 = (cx.fp as u64).wrapping_add(15408);
			(((v43 as u64)) as *mut u64).write_unaligned(1u64);
			v45 = (cx.fp as u64).wrapping_add(15416);
			(((v45 as u64)) as *mut u64).write_unaligned(0u64);
			v47 = (cx.fp as u64).wrapping_add(17408);
			core::ptr::copy((v27 as u64) as *const u8, (v47 as u64) as *mut u8, 64);
			v49 = (cx.fp as u64).wrapping_add(9984);
			core::ptr::copy((v47 as u64) as *const u8, (v49 as u64) as *mut u8, 64);
			core::ptr::copy((v49 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
			v52 = (cx.fp as u64).wrapping_add(200);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			v54 = (cx.fp as u64).wrapping_add(208);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v56 = v53.wrapping_add(v55);
			v57 = (cx.fp as u64).wrapping_add(216);
			v58 = (((v57 as u64)) as *const u64).read_unaligned();
			v59 = (cx.fp as u64).wrapping_add(224);
			v60 = (((v59 as u64)) as *const u64).read_unaligned();
			v61 = v58.wrapping_add(v60);
			v62 = (cx.fp as u64).wrapping_add(192);
			v63 = (((v62 as u64)) as *const u64).read_unaligned();
			if ((v56 < v63)) {
				v68 = v56;
				break 'b5;
			} else {
				v68 = v63;
				break 'b5;
			}
		}
		'b8: {
			v69 = (cx.fp as u64).wrapping_add(232);
			v70 = (((v69 as u64)) as *const u64).read_unaligned();
			v72 = splat(if ((v70 < v68)) { u32::MAX } else { 0 });
			v73 = and_r(v4, v72);
			v74 = bic_r(v4, v72);
			v75 = (((base_on(&v73, (v69 as u64)) as u64)) as *const u64).read_unaligned();
			v76 = if any(&v74) { v68 } else { v75 };
			v77 = (cx.fp as u64).wrapping_add(240);
			v78 = (((v77 as u64)) as *const u64).read_unaligned();
			v79 = (v78 == v61);
			if v79 {
				v81 = (((v77 as u64)) as *const u64).read_unaligned();
				v82 = (v81 < v76);
				v85 = v82;
				break 'b8;
			} else {
				v85 = v79;
				break 'b8;
			}
		}
		'b11: {
			v86 = splat(if v85 { u32::MAX } else { 0 });
			v87 = and_r(v4, v86);
			v88 = any(&v87);
			if v88 {
				(((v23 as u64)) as *mut u32).write_unaligned(4u32);
				v91 = (cx.fp as u64).wrapping_add(7940);
				v92 = (cx.fp as u64).wrapping_add(168);
				v93 = (((v92 as u64)) as *const u32).read_unaligned();
				(((v91 as u64)) as *mut u32).write_unaligned(v93);
				v95 = (cx.fp as u64).wrapping_add(7944);
				v96 = (cx.fp as u64).wrapping_add(172);
				v97 = (((v96 as u64)) as *const u32).read_unaligned();
				(((v95 as u64)) as *mut u32).write_unaligned(v97);
				v99 = (cx.fp as u64).wrapping_add(7948);
				v100 = (((v24 as u64)) as *const u32).read_unaligned();
				(((v99 as u64)) as *mut u32).write_unaligned(v100.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
				v105 = (cx.fp as u64).wrapping_add(7984);
				v106 = (((v57 as u64)) as *const u64).read_unaligned();
				(((v105 as u64)) as *mut u64).write_unaligned(v106);
				v108 = (cx.fp as u64).wrapping_add(7992);
				v109 = (((v59 as u64)) as *const u64).read_unaligned();
				(((v108 as u64)) as *mut u64).write_unaligned(v109);
				v111 = (cx.fp as u64).wrapping_add(12800);
				core::ptr::copy((v23 as u64) as *const u8, (v111 as u64) as *mut u8, 64);
				v115 = v87;
				break 'b11;
			} else {
				v115 = v7;
				break 'b11;
			}
		}
		v116 = bic_r(v4, v115);
		v117 = any(&v116);
		if v117 {
			v119 = (((v77 as u64)) as *const u64).read_unaligned();
			if ((v119 == v56)) {
				(((v23 as u64)) as *mut u32).write_unaligned(2u32);
				v124 = (cx.fp as u64).wrapping_add(7940);
				v125 = (cx.fp as u64).wrapping_add(160);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				(((v124 as u64)) as *mut u32).write_unaligned(v126);
				v128 = (cx.fp as u64).wrapping_add(7944);
				v129 = (cx.fp as u64).wrapping_add(164);
				v130 = (((v129 as u64)) as *const u32).read_unaligned();
				(((v128 as u64)) as *mut u32).write_unaligned(v130);
				v132 = (cx.fp as u64).wrapping_add(7948);
				v133 = (cx.fp as u64).wrapping_add(80);
				v134 = (((v133 as u64)) as *const u32).read_unaligned();
				(((v132 as u64)) as *mut u32).write_unaligned(v134);
				v136 = (cx.fp as u64).wrapping_add(7984);
				v137 = (((v52 as u64)) as *const u64).read_unaligned();
				(((v136 as u64)) as *mut u64).write_unaligned(v137);
				v139 = (cx.fp as u64).wrapping_add(7992);
				v140 = (((v54 as u64)) as *const u64).read_unaligned();
				(((v139 as u64)) as *mut u64).write_unaligned(v140);
				v142 = (cx.fp as u64).wrapping_add(12800);
				core::ptr::copy((v23 as u64) as *const u8, (v142 as u64) as *mut u8, 64);
				return ;
			} else {
				if v117 {
					'b20: {
						v146 = (((v77 as u64)) as *const u64).read_unaligned();
						v147 = (((v69 as u64)) as *const u64).read_unaligned();
						v148 = (v146 == v147);
						if v148 {
							v151 = (((v69 as u64)) as *const u64).read_unaligned();
							v152 = (((v62 as u64)) as *const u64).read_unaligned();
							v154 = if any(&v116) { ((v151 < v152)) } else { v148 };
							v157 = v154;
							break 'b20;
						} else {
							v157 = v148;
							break 'b20;
						}
					}
					'b23: {
						v158 = splat(if v157 { u32::MAX } else { 0 });
						v159 = and_r(v116, v158);
						v160 = any(&v159);
						if v160 {
							(((v23 as u64)) as *mut u32).write_unaligned(3u32);
							v163 = (cx.fp as u64).wrapping_add(7940);
							v164 = (cx.fp as u64).wrapping_add(176);
							v165 = (((v164 as u64)) as *const u32).read_unaligned();
							(((v163 as u64)) as *mut u32).write_unaligned(v165);
							v167 = (cx.fp as u64).wrapping_add(7960);
							v168 = (cx.fp as u64).wrapping_add(24);
							v169 = (((v168 as u64)) as *const i64).read_unaligned();
							(((v167 as u64)) as *mut i64).write_unaligned(v169);
							v171 = (cx.fp as u64).wrapping_add(7968);
							v172 = (cx.fp as u64).wrapping_add(32);
							v173 = (((v172 as u64)) as *const i64).read_unaligned();
							(((v171 as u64)) as *mut i64).write_unaligned(v173);
							v175 = (cx.fp as u64).wrapping_add(7976);
							v176 = (cx.fp as u64).wrapping_add(184);
							v177 = (((v176 as u64)) as *const i64).read_unaligned();
							(((v175 as u64)) as *mut i64).write_unaligned(v177);
							v179 = (cx.fp as u64).wrapping_add(7984);
							v180 = (((v69 as u64)) as *const u64).read_unaligned();
							(((v179 as u64)) as *mut u64).write_unaligned(v180);
							v182 = (cx.fp as u64).wrapping_add(12800);
							core::ptr::copy((v23 as u64) as *const u8, (v182 as u64) as *mut u8, 64);
							v184 = orr_r(v115, v159);
							v187 = v184;
							break 'b23;
						} else {
							v187 = v115;
							break 'b23;
						}
					}
					v188 = bic_r(v116, v187);
					v189 = any(&v188);
					if v189 {
						(((v23 as u64)) as *mut u32).write_unaligned(1u32);
						v192 = (cx.fp as u64).wrapping_add(7940);
						v193 = (cx.fp as u64).wrapping_add(160);
						v194 = (((v193 as u64)) as *const u32).read_unaligned();
						(((v192 as u64)) as *mut u32).write_unaligned(v194);
						v196 = (cx.fp as u64).wrapping_add(7984);
						v197 = (((v62 as u64)) as *const u64).read_unaligned();
						(((v196 as u64)) as *mut u64).write_unaligned(v197);
						v199 = (cx.fp as u64).wrapping_add(12800);
						core::ptr::copy((v23 as u64) as *const u8, (v199 as u64) as *mut u8, 64);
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

/// `consolidate_enc_items_inner`, called.
pub(super) unsafe fn i2365470963841b7b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = id4a887b74b5039b5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `cache_is_key`, called.
pub(super) unsafe fn i23bbddd1d09a7882(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v34: R<2>;
	let mut v41: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v54: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v75: R<2>;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v16 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v18 = cne_r(v17, a2);
		v19 = v18;
		v20 = bic_r(v3, v19);
		v21 = add_r(a1, splat(4u32 as u32));
		v24 = ld_u32(base_on(&v20, 0u64.wrapping_add((a0 as u64))), ix_on(v20, v21), 1);
		v27 = orr_r(v18, cne_r(v24, splat(a3 as u32)));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			(v36, v37, v38, v39, v40) = (v29, splat(0u32 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v28);
			'l3: loop {
				'b9: {
					v41 = any(&v36);
					if v41 {
						v49 = clt_r(v37, splat(a3 as u32));
						v50 = and_r(v36, v49);
						v51 = any(&v50);
						if v51 {
							v54 = add64(v16, splat64(8u64 as u64));
							v58 = lda_u16(add64(v54, cat_w(mul_r(splat(2u32 as u32), v37), R([vdupq_n_u32(0); 2]))), v50);
							v60 = bsl_r(v50, v58, v38);
							v64 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v50, v37), 4);
							v66 = cne_r(v60, v64);
							v67 = and_r(v50, v66);
							v68 = bsl_r(v67, splat(if false { u32::MAX } else { 0 }), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v50, v69);
							v71 = any(&v70);
							if v71 {
								v75 = bsl_r(v70, add_r(v37, splat(1u32 as u32)), v37);
								(v36, v37, v38, v39, v40) = (v70, v75, v60, v68, v69);
								continue 'l3;
							} else {
								(v43, v44) = (v69, v68);
								break 'b9;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b9;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b9;
					}
				}
				v45 = bic_r(v29, v43);
				v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v44);
				v34 = v46;
				break 'b4;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v34;
}

/// `clif_rows_put`, called.
pub(super) unsafe fn i23dfe68ff4a6ff33(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v46: bool;
	let mut v56: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	'b5: {
		v3 = k;
		v12 = add_r(a1, splat(4u32 as u32));
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v12), 1);
		v16 = add_r(a1, splat(20u32 as u32));
		v19 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v16), 1);
		v21 = and_r(clt_r(a2, v15), splat(1));
		v28 = cne_r(and_r(and_r(v21, and_r(clt_r(splat(a3 as u32), v19), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v29 = and_r(v3, v28);
		v30 = bic_r(v3, v28);
		v31 = any(&v29);
		if v31 {
			'b6: {
				v33 = iaa7767e12afeefe0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a2, a3);
				v34 = bsl_r(v29, v33, splat(0u32 as u32));
				v35 = id3e485e8e09edaad(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a3);
				v39 = cne_r(and_r(ceq_r(v35, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v40 = and_r(v29, v39);
				v41 = bic_r(v29, v39);
				v42 = any(&v40);
				if v42 {
					v48 = lo::<2, 4>(a4);
					v49 = cat_w(v34, R([vdupq_n_u32(0); 2]));
					i7ac77141bffd6e73(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v40, a0, v49, cat_w(v48, R([vdupq_n_u32(0); 2])));
					v52 = bsl_r(v40, splat(1u32 as u32), splat(0u32 as u32));
					v55 = v52;
					break 'b6;
				} else {
					v55 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b12: {
				v56 = any(&v41);
				if v56 {
					i2bb844104b8b3e91(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v41, a0, cat_w(v34, R([vdupq_n_u32(0); 2])), a4);
					v60 = bsl_r(v41, splat(1u32 as u32), v55);
					v63 = v60;
					break 'b12;
				} else {
					v63 = v55;
					break 'b12;
				}
			}
			v64 = bsl_r(v29, v63, splat(0u32 as u32));
			v45 = v64;
			break 'b5;
		} else {
			v45 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b11: {
		v46 = any(&v30);
		if v46 {
			v68 = icb7e95ba78b789f0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v30, a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), 1u32);
			v69 = bsl_r(v30, splat(0u32 as u32), v45);
			v72 = v69;
			break 'b11;
		} else {
			v72 = v45;
			break 'b11;
		}
	}
	return v72;
}

/// `room_add`, called.
pub(super) unsafe fn i23f7e36de086fe06(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	v0 = k;
	v12 = (cx.fp as u64).wrapping_add(2560);
	core::ptr::write_bytes((v12 as u64) as *mut u8, 0, 16);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v15 = (cx.fp as u64).wrapping_add(2564);
	(((v15 as u64)) as *mut u32).write_unaligned(0u32);
	v17 = (cx.fp as u64).wrapping_add(2568);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (cx.fp as u64).wrapping_add(2572);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = i3251b7ab7f80987a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, 0u32, v12);
	v23 = ceq_r(v21, splat(4294967295u32 as u32));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add_r(v21, splat(24u32 as u32));
		v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v28), 1);
		(v34, v35) = (v25, splat(0u32 as u32));
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v38 = clt_r(v35, v31);
				v41 = and_r(v38, clt_r(v35, splat(8u32 as u32)));
				v42 = and_r(v34, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(a2, mul64(cat_w(v35, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v49 = add_r(v21, splat(32u32 as u32));
					v51 = add_r(v49, mul_r(splat(4u32 as u32), v35));
					v54 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v51), 1);
					v55 = lda_u32(v48, v42);
					sta_u32(v48, v42, add_r(v55, v54));
					v58 = bic_r(v42, v24);
					v59 = any(&v58);
					if v59 {
						v63 = bsl_r(v58, add_r(v35, splat(1u32 as u32)), v35);
						(v34, v35) = (v58, v63);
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

/// `consolidate_encwords_items_inner`, called.
pub(super) unsafe fn i24331e55fb464c7b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i598109d7e3167672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `own_alive`, called.
pub(super) unsafe fn i243469d0ca89aa6d(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v21: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v21 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = sub_r(a1, splat(v10 as u32));
			v16 = i4fcd2a7fdb73b3b8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v11, v15);
			v17 = v16;
			v18 = and_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				v23 = i51b24a23e1d5330a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v18, v11, v15);
				v25 = bsl_r(v18, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v23.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v16);
				v21 = v25;
				break 'b3;
			} else {
				v21 = v16;
				break 'b3;
			}
		}
	}
	return v21;
}

/// `clif_col_at`, called.
pub(super) unsafe fn i2438a872eb476190(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v68: R<2>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 2]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
			v29 = add64(shrv64(v25, and_r(lo::<2, 4>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<2, 4>(shrv64(v38, and_r(lo::<2, 4>(cat_w(v42, R([vdupq_n_u32(0); 2]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<2, 4>(v38)), v55);
			v63 = lda_u32(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = iafcad3172f383bf4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `wave_retract_scan_inner`, called.
pub(super) unsafe fn i24511adf41da690a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v40: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v147: u32;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v161: R<2>;
	let mut v157: u32;
	let mut v159: R<2>;
	let mut v153: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v169: u32;
	let mut v171: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v262: bool;
	let mut v177: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v264: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v279: bool;
	let mut v380: u64;
	let mut v381: u64;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v281: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v314: R<2>;
	let mut v315: R<4>;
	let mut v316: u32;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<4>;
	let mut v326: R<2>;
	let mut v327: R<4>;
	let mut v231: bool;
	let mut v334: bool;
	let mut v328: bool;
	let mut v233: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v377: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v253: R<2>;
	let mut v354: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v364: R<4>;
	let mut v367: R<2>;
	let mut v368: R<4>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v373: R<2>;
	v10 = k;
	v40 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v10, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v10, v109);
		v111 = bic_r(v10, v110);
		v112 = any(&v111);
		if v112 {
			v124 = cne_r(v92, splat(0u32 as u32));
			v125 = and_r(v111, v124);
			v126 = orr_r(v110, v125);
			v127 = bic_r(v111, v126);
			v128 = any(&v127);
			if v128 {
				'b17: {
					v132 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v127, v64, v132);
					v135 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v127, v64, v135);
					v138 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v140 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v142 = (((v136.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					if ((v140 == 4u32)) {
						'b18: {
							v147 = (((v136.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v148 = (v147 == 0u32);
							if v148 {
								v161 = splat(if v148 { u32::MAX } else { 0 });
								break 'b18;
							} else {
								v157 = (((v136.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								v159 = bsl_r(v127, splat(if ((v157 != 0u32)) { u32::MAX } else { 0 }), splat(if v148 { u32::MAX } else { 0 }));
								v161 = v159;
								break 'b18;
							}
						}
						v162 = v161;
						v163 = and_r(v127, v162);
						v164 = orr_r(v126, v163);
						v165 = bic_r(v127, v164);
						v166 = any(&v165);
						if v166 {
							v169 = (((v136.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v171 = (((v136.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
							(v174, v175, v176) = (v165, splat(0u32 as u32), splat(v40 as u32));
							'l24: loop {
								v177 = any(&v174);
								if v177 {
									v180 = clt_r(v175, splat(v142 as u32));
									v181 = and_r(v174, v180);
									v182 = any(&v181);
									if v182 {
										'b41: {
											v185 = mul_r(splat(8u32 as u32), v175);
											v188 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v185, splat(5u32 as u32))));
											v190 = add64(splat64(v136 as u64), cat_w(v188, R([vdupq_n_u32(0); 2])));
											v191 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v181, v188), 1);
											v194 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v185, splat(2u32 as u32))));
											v197 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v181, v194), 1);
											v198 = cne_r(v197, splat(0u32 as u32));
											v199 = (v169 == 1u32);
											if v199 {
												v203 = bsl_r(v181, ceq_r(v191, splat(1u32 as u32)), splat(if v199 { u32::MAX } else { 0 }));
												v206 = v203;
												break 'b41;
											} else {
												v206 = splat(if v199 { u32::MAX } else { 0 });
												break 'b41;
											}
										}
										'b51: {
											v207 = v206;
											v208 = and_r(v181, v207);
											v211 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v185, splat(4u32 as u32))));
											v214 = ld_u32(base_on(&v208, 0u64.wrapping_add((v136 as u64))), ix_on(v208, v211), 1);
											v217 = and_r(v206, ceq_r(v214, splat(v171 as u32)));
											v218 = and_r(v181, v217);
											v219 = bic_r(v181, v217);
											v220 = any(&v218);
											if v220 {
												v222 = v198;
												v223 = and_r(v218, v222);
												v224 = bic_r(v218, v222);
												v226 = bsl_r(v224, splat(5u32 as u32), bsl_r(v223, splat(2u32 as u32), v176));
												{ let i = words2(v188); stj_u32(v218, v226, |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v230 = v226;
												break 'b51;
											} else {
												v230 = v176;
												break 'b51;
											}
										}
										'b62: {
											v231 = any(&v219);
											if v231 {
												'b65: {
													v233 = (v169 == 2u32);
													if v233 {
														v240 = bsl_r(v219, ceq_r(v191, splat(3u32 as u32)), splat(if v233 { u32::MAX } else { 0 }));
														v243 = v240;
														break 'b65;
													} else {
														v243 = splat(if v233 { u32::MAX } else { 0 });
														break 'b65;
													}
												}
												v245 = and_r(v243, v198);
												v246 = and_r(v219, v245);
												v247 = any(&v246);
												if v247 {
													{ let i = words2(v188); stj_u32(v246, splat(6u32 as u32), |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b62;
												} else {
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										v236 = bic_r(v181, v164);
										v237 = any(&v236);
										if v237 {
											v253 = bsl_r(v236, add_r(v175, splat(1u32 as u32)), v175);
											(v174, v175, v176) = (v236, v253, v230);
											continue 'l24;
										} else {
											(v151, v152) = (v165, v164);
											break 'b17;
										}
									} else {
										(v151, v152) = (v165, v164);
										break 'b17;
									}
								} else {
									(v151, v152) = (v165, v164);
									break 'b17;
								}
							}
						} else {
							(v151, v152) = (v165, v164);
							break 'b17;
						}
					} else {
						(v151, v152) = (v127, v126);
						break 'b17;
					}
				}
				v153 = any(&v151);
				if v153 {
					(v258, v259, v260, v261) = (v151, splat(0u32 as u32), splat(v40 as u32), splat64(0u64 as u64));
					'l23: loop {
						'b31: {
							v262 = any(&v258);
							if v262 {
								v269 = clt_r(v259, splat(8u32 as u32));
								v270 = and_r(v258, v269);
								v271 = any(&v270);
								if v271 {
									(v276, v277, v278) = (v270, splat(0u32 as u32), splat(0u32 as u32));
									'l34: loop {
										'b44: {
											v279 = any(&v276);
											if v279 {
												v291 = clt_r(v277, splat(v142 as u32));
												v292 = and_r(v276, v291);
												v293 = any(&v292);
												if v293 {
													v296 = iae613db1e2872187(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v292, splat64(v133 as u64), splat64(v136 as u64), v277, v138, v140);
													v298 = ceq_r(v296, v259);
													v299 = and_r(v292, v298);
													v301 = bsl_r(v299, add_r(v278, splat(1u32 as u32)), v278);
													v302 = bic_r(v292, v152);
													v303 = any(&v302);
													if v303 {
														v307 = bsl_r(v302, add_r(v277, splat(1u32 as u32)), v277);
														(v276, v277, v278) = (v302, v307, v301);
														continue 'l34;
													} else {
														v281 = v301;
														break 'b44;
													}
												} else {
													v281 = v278;
													break 'b44;
												}
											} else {
												v281 = v278;
												break 'b44;
											}
										}
										'b53: {
											v282 = bic_r(v270, v152);
											v284 = ceq_r(v281, splat(0u32 as u32));
											v285 = and_r(v282, v284);
											v286 = bic_r(v282, v285);
											v287 = bic_r(v286, v152);
											v288 = any(&v287);
											if v288 {
												v310 = add_r(splat(2u32 as u32), v259);
												v314 = ld_u32((0u64.wrapping_add((v78 as u64))) as *const u8, ix_on(v287, v310), 4);
												v315 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v287, v64, v314);
												v316 = (words2(v281)[first(&v287) & 7] as u32);
												v317 = i1fe2eb6ff6999956(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v287, v315, v316);
												v319 = ceq_r(v317, splat(4294967295u32 as u32));
												v320 = and_r(v287, v319);
												v321 = bic_r(v287, v319);
												v323 = bsl_r(v321, v317, bsl_r(v320, splat(268435455u32 as u32), v260));
												(v330, v331, v332, v333) = (v287, splat(0u32 as u32), v323, v261);
												'l52: loop {
													v334 = any(&v330);
													if v334 {
														v337 = clt_r(v331, splat(v142 as u32));
														v338 = and_r(v330, v337);
														v339 = any(&v338);
														if v339 {
															'b72: {
																v342 = iae613db1e2872187(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v338, splat64(v133 as u64), splat64(v136 as u64), v331, v138, v140);
																v344 = cne_r(v342, v259);
																v345 = and_r(v338, v344);
																v346 = bic_r(v338, v345);
																v347 = bic_r(v346, v152);
																v348 = any(&v347);
																if v348 {
																	v354 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v331), splat(3u32 as u32))));
																	{ let i = words2(v354); stj_u32(v347, v332, |j| ((0u64.wrapping_add((v136 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v359 = cne_r(v332, splat(268435455u32 as u32));
																	v360 = and_r(v347, v359);
																	v362 = bsl_r(v360, add_r(v332, splat(1u32 as u32)), v332);
																	v364 = bsl_w(v360, add64(v333, splat64(1u64 as u64)), v333);
																	(v367, v368) = (v362, v364);
																	break 'b72;
																} else {
																	(v367, v368) = (v332, v333);
																	break 'b72;
																}
															}
															v369 = bic_r(v338, v152);
															v370 = any(&v369);
															if v370 {
																v373 = bsl_r(v369, add_r(v331, splat(1u32 as u32)), v331);
																(v330, v331, v332, v333) = (v369, v373, v367, v368);
																continue 'l52;
															} else {
																(v326, v327) = (v323, v368);
																break 'b53;
															}
														} else {
															(v326, v327) = (v323, v333);
															break 'b53;
														}
													} else {
														(v326, v327) = (v323, v333);
														break 'b53;
													}
												}
											} else {
												(v326, v327) = (v260, v261);
												break 'b53;
											}
										}
										v328 = any(&v282);
										if v328 {
											v377 = bsl_r(v282, add_r(v259, splat(1u32 as u32)), v259);
											(v258, v259, v260, v261) = (v282, v377, v326, v327);
											continue 'l23;
										} else {
											v264 = v327;
											break 'b31;
										}
									}
								} else {
									v264 = v261;
									break 'b31;
								}
							} else {
								v264 = v261;
								break 'b31;
							}
						}
						v265 = bic_r(v151, v152);
						v266 = any(&v265);
						if v266 {
							v380 = v136.wrapping_add(344u64);
							v381 = (((v380 as u64)) as *const u64).read_unaligned();
							(((v380 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v381 as u64), v264))[last(&v265)] as u64));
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
	}
}

/// `merge_enc_items_n`, called.
pub(super) unsafe fn i2465abf6bcad5bc7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<4>;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	v2 = k;
	v8 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v9 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
	v11 = fla((cx.fp as u64).wrapping_add(51712), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(51712), &v2, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
	v14 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v15 = a1.wrapping_add(4u64);
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v16);
	v18 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v19 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v20 = fla((cx.fp as u64).wrapping_add(22784), 64);
	if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v17, v19);
	v22 = fla((cx.fp as u64).wrapping_add(35328), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(35328), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
	v25 = (((v15 as u64)) as *const u32).read_unaligned();
	v26 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v25);
	v27 = fla((cx.fp as u64).wrapping_add(25088), 104);
	v29 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v30 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v29);
	v31 = fla((cx.fp as u64).wrapping_add(32256), 64);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v33 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v35 = lda_u32(add64(v33, splat64(4u64 as u64)), v2);
	v36 = fla((cx.fp as u64).wrapping_add(28416), 104);
	ida86d00ae91b14a1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v30 as u64), v8, v35);
	v38 = fla((cx.fp as u64).wrapping_add(57856), 104);
	cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(57856), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(28416), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v42 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v2);
	v46 = cne_r(v44, splat(0u32 as u32));
	v47 = bic_r(v2, v46);
	v48 = fla((cx.fp as u64).wrapping_add(25188), 104);
	v49 = ld_u32(((cx.fp as u64).wrapping_add(25188)) as *const u8, iota(0), 104);
	v50 = fla((cx.fp as u64).wrapping_add(25176), 104);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(25176)) as *const u8, iota(0), 104);
	return bsl_r(v47, mul_r(v49, v51), splat(0u32 as u32));
}

/// `row_is`, called.
pub(super) unsafe fn i2492f8a9173fcba0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v62: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v13 = (l64(a0)[first(&v3) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v25 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v27 = lda_u32(add64(v25, splat64(0u64 as u64)), v3);
			(v33, v34, v35, v36) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = clt_r(v34, v27);
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							v50 = ide31c47e9f07b5ab(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a1, a2, v34);
							v51 = ic0a31ccb4b6456ba(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a0, a3, v34);
							v53 = ne64(v50, v51);
							v54 = and_r(v46, v53);
							v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v35);
							v56 = orr_r(v36, v54);
							v57 = bic_r(v46, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36) = (v57, v62, v55, v56);
								continue 'l3;
							} else {
								(v39, v40) = (v56, v55);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v3, v39);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v40);
				v31 = v42;
				break 'b4;
			}
		} else {
			v29 = i76e6f8a07520c735(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, a2, a3);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `anti_rows_clear_items_n`, called.
pub(super) unsafe fn i2497cebae41db9e4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `delta_begin_runs`, called.
pub(super) unsafe fn i24c0686000203aaf(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v23: R<2>;
	let mut v38: u32;
	let mut v40: u32;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: bool;
	let mut v79: u64;
	let mut v85: u8;
	let mut v90: u64;
	let mut v95: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v102: u64;
	let mut v104: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v112: u64;
	let mut v115: u64;
	let mut v113: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: bool;
	let mut v146: bool;
	let mut v149: bool;
	let mut v153: u64;
	let mut v157: u64;
	let mut v167: u64;
	let mut v170: u64;
	let mut v172: u32;
	let mut v141: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v209: u32;
	let mut v205: u64;
	v23 = k;
	v38 = i07f9e1194247b0ac(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, a1);
	v40 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v38);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v50 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v52, v53) = (0u32, v50);
	'l1: loop {
		'b4: {
			v57 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v52)) as u64)));
			v58 = (v52 < v40);
			if v58 {
				v79 = v53;
				break 'b4;
			} else {
				v79 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v57 as u64)) as *mut u64).write_unaligned(v79);
			if v58 {
				'b10: {
					v85 = (((a0.wrapping_add(((376u32.wrapping_add(v52) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v85 as u32)) == 1u32)) {
						v95 = 8u32;
						break 'b10;
					} else {
						v95 = 4u32;
						break 'b10;
					}
				}
				v96 = (v95 as u64);
				v102 = v53.wrapping_add(v96.wrapping_mul(((v38 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v90 = v102;
				break 'b9;
			} else {
				v90 = v53;
				break 'b9;
			}
		}
		'b15: {
			v91 = any(&v23);
			if v91 {
				v104 = v52.wrapping_add(1u32);
				if v91 {
					if ((v104 < 16u32)) {
						(v52, v53) = (v104, v90);
						continue 'l1;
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
		'b21: {
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v90);
			v62 = (v38 as u64);
			v63 = 4u64.wrapping_mul(v62);
			v67 = v90.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v67);
			v73 = v67.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v74 = 2u64.wrapping_mul(v62);
			if ((16u64 < v74)) {
				v112 = 16u64;
				'l20: loop {
					v113 = v112.wrapping_mul(2u64);
					if v91 {
						if ((v113 < v74)) {
							v112 = v113;
							continue 'l20;
						} else {
							v115 = v113;
							break 'b21;
						}
					} else {
						v115 = v113;
						break 'b21;
					}
				}
			} else {
				v115 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v73);
		v118 = 4u64.wrapping_mul(v115);
		v122 = v73.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v122);
		v128 = v122.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v137, v138) = (0u32, v128);
		'l24: loop {
			'b29: {
				v139 = (v137 < v40);
				if v139 {
					v146 = i358e1b068912476f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, v137);
					v149 = v146;
					break 'b29;
				} else {
					v149 = v139;
					break 'b29;
				}
			}
			'b32: {
				v153 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v137)) as u64)));
				if v149 {
					v157 = v138;
					break 'b32;
				} else {
					v157 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v153 as u64)) as *mut u64).write_unaligned(v157);
				if v149 {
					v167 = v138.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v170 = v167;
					break 'b35;
				} else {
					v170 = v138;
					break 'b35;
				}
			}
			'b40: {
				if v91 {
					v172 = v137.wrapping_add(1u32);
					if v91 {
						if ((v172 < 16u32)) {
							(v137, v138) = (v172, v170);
							continue 'l24;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				} else {
					break 'b40;
				}
			}
			v141 = a0.wrapping_add(632u64);
			(((v141 as u64)) as *mut u32).write_unaligned(((v115.wrapping_sub(1u64) as u32)));
			v180 = 0u32;
			'l43: loop {
				'b48: {
					v182 = 776u32.wrapping_add(16u32.wrapping_mul(v180));
					(((a0.wrapping_add(((v182 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v182.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v91 {
						v209 = v180.wrapping_add(1u32);
						if v91 {
							if ((v209 < 16u32)) {
								v180 = v209;
								continue 'l43;
							} else {
								break 'b48;
							}
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				v205 = a0.wrapping_add(320u64);
				(((v205 as u64)) as *mut u64).write_unaligned(v170.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `clif_rel_group_row`, called.
pub(super) unsafe fn i24d849eb74a6d362(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 2]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 2]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i2d9f23d9decfe8ea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `sk_label_slot`, called.
pub(super) unsafe fn i25043b7f8aa4ed06(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v42: R<2>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<2, 4>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64))), splat64(0u64 as u64));
			v28 = ld_u64((0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v19, v20), 16);
			v29 = ne64(v28, splat64((-1i64 as i64) as u64));
			v30 = v29;
			v31 = and_r(v19, v30);
			v32 = ld_u64(base_on(&v31, 0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)), ix_on(v31, v20), 16);
			v35 = and_r(v29, ne64(v32, a1));
			v36 = and_r(v19, v35);
			v37 = any(&v36);
			if v37 {
				v42 = bsl_r(v36, and_r(add_r(v20, splat(1u32 as u32)), splat(v13 as u32)), v20);
				(v19, v20) = (v36, v42);
				continue 'l1;
			} else {
				return v20;
			}
		} else {
			return v20;
		}
	}
}

/// `enc_sizes`, called.
pub(super) unsafe fn i25199d2c72e20229(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v9: R<2>;
	let mut v26: u32;
	let mut v27: i64;
	let mut v29: i64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v37: i64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v50: u64;
	let mut v54: i64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: bool;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: i64;
	let mut v94: bool;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v103: i64;
	let mut v104: bool;
	let mut v108: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v113: u64;
	let mut v114: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u32;
	let mut v146: u64;
	let mut v147: u64;
	let mut v151: u64;
	let mut v152: bool;
	let mut v154: u64;
	let mut v164: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v162: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v178: u64;
	let mut v170: u64;
	let mut v171: u32;
	let mut v176: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u64;
	let mut v190: u64;
	let mut v191: u64;
	let mut v196: u64;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: u64;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: u64;
	let mut v243: u64;
	let mut v245: u64;
	let mut v246: u64;
	let mut v248: u64;
	'b3: {
		v9 = k;
		v26 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0 as u64)) as *const i64).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v30 = a0.wrapping_add(40u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v39 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(3072);
		core::ptr::copy((a0 as u64) as *const u8, (v40 as u64) as *mut u8, 88);
		v42 = (cx.fp as u64).wrapping_add(3160);
		v43 = (v26 == 0u32);
		if v43 {
			v48 = v43;
			break 'b3;
		} else {
			v46 = (v27 == v29);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		(((v42 as u64)) as *mut u8).write_unaligned((v48 as u8));
		v50 = v40.wrapping_add(96u64);
		if v43 {
			v54 = (0i64 as i64);
			break 'b6;
		} else {
			v54 = v27;
			break 'b6;
		}
	}
	v55 = (cx.fp as u64).wrapping_add(24064);
	(((v55 as u64)) as *mut u32).write_unaligned(0u32);
	v57 = (cx.fp as u64).wrapping_add(24068);
	(((v57 as u64)) as *mut u32).write_unaligned(0u32);
	v59 = (cx.fp as u64).wrapping_add(24072);
	(((v59 as u64)) as *mut u32).write_unaligned(0u32);
	v61 = (cx.fp as u64).wrapping_add(24076);
	(((v61 as u64)) as *mut u32).write_unaligned(0u32);
	v63 = (cx.fp as u64).wrapping_add(24080);
	(((v63 as u64)) as *mut u32).write_unaligned(v26);
	v65 = (cx.fp as u64).wrapping_add(24088);
	(((v65 as u64)) as *mut i64).write_unaligned(v54);
	v67 = (cx.fp as u64).wrapping_add(24096);
	(((v67 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v69 = (cx.fp as u64).wrapping_add(24104);
	(((v69 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v71 = (cx.fp as u64).wrapping_add(24112);
	(((v71 as u64)) as *mut u64).write_unaligned(1u64);
	v73 = (cx.fp as u64).wrapping_add(24120);
	(((v73 as u64)) as *mut u64).write_unaligned(0u64);
	v75 = (cx.fp as u64).wrapping_add(26112);
	core::ptr::copy((v55 as u64) as *const u8, (v75 as u64) as *mut u8, 64);
	v77 = (cx.fp as u64).wrapping_add(11008);
	core::ptr::copy((v75 as u64) as *const u8, (v77 as u64) as *mut u8, 64);
	core::ptr::copy((v77 as u64) as *const u8, (v50 as u64) as *mut u8, 64);
	v80 = ((((v42 as u64)) as *const u8).read_unaligned() != 0);
	if v80 {
		v82 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v40 as u64) as *const u8, (v82 as u64) as *mut u8, 248);
		return ;
	} else {
		'b11: {
			v85 = (cx.fp as u64).wrapping_add(13312);
			v86 = a0.wrapping_add(56u64);
			v87 = (cx.fp as u64).wrapping_add(13824);
			i433aaa06eb3201be(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v9, v86, v30);
			v89 = (cx.fp as u64).wrapping_add(25088);
			core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 16);
			core::ptr::copy((v87 as u64) as *const u8, (v85 as u64) as *mut u8, 16);
			v92 = (v31 as i64);
			v94 = (v92.wrapping_shr((63i64 as i64) as u32) == v33);
			v95 = (cx.fp as u64).wrapping_add(3304);
			v96 = (!0u64);
			(((v95 as u64)) as *mut u64).write_unaligned(v96);
			v98 = (cx.fp as u64).wrapping_add(3248);
			(((v98 as u64)) as *mut u32).write_unaligned(64u32);
			v100 = (cx.fp as u64).wrapping_add(3256);
			(((v100 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v102 = (cx.fp as u64).wrapping_add(13320);
			v103 = (((v102 as u64)) as *const i64).read_unaligned();
			v104 = (v103 == (0i64 as i64));
			if v104 {
				v108 = v94;
				break 'b11;
			} else {
				v108 = v104;
				break 'b11;
			}
		}
		'b14: {
			v109 = splat(if v108 { u32::MAX } else { 0 });
			v110 = and_r(v9, v109);
			v111 = any(&v110);
			if v111 {
				v113 = (((v85 as u64)) as *const u64).read_unaligned();
				v114 = (v113.leading_zeros() as u64);
				(((v98 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v114 as u32))));
				v118 = (v26 as u64);
				v119 = (((v98 as u64)) as *const u32).read_unaligned();
				(((v95 as u64)) as *mut u64).write_unaligned(v118.wrapping_mul(((v119 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
				(((v100 as u64)) as *mut i64).write_unaligned(v92);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b17: {
			v129 = (cx.fp as u64).wrapping_add(3232);
			v130 = (v29 as u64);
			v131 = (v27 as u64);
			v133 = (v130.wrapping_sub(v131).leading_zeros() as u64);
			(((v129 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v133 as u32))));
			v137 = (cx.fp as u64).wrapping_add(3264);
			v138 = (v26 as u64);
			v139 = (((v129 as u64)) as *const u32).read_unaligned();
			(((v137 as u64)) as *mut u64).write_unaligned(v138.wrapping_mul(((v139 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v146 = (cx.fp as u64).wrapping_add(3236);
			v147 = (v138.leading_zeros() as u64);
			(((v146 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v147 as u32))));
			v151 = (cx.fp as u64).wrapping_add(3272);
			v152 = (v35 > a1);
			if v152 {
				v154 = v96.checked_div(4u64).unwrap_or(0);
				v164 = v154;
				break 'b17;
			} else {
				v156 = (v35 as u64);
				v157 = (((v129 as u64)) as *const u32).read_unaligned();
				v162 = v156.wrapping_mul(((v157 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v164 = v162;
				break 'b17;
			}
		}
		'b20: {
			(((v151 as u64)) as *mut u64).write_unaligned(v164);
			v166 = (cx.fp as u64).wrapping_add(3280);
			if v152 {
				v168 = v96.checked_div(4u64).unwrap_or(0);
				v178 = v168;
				break 'b20;
			} else {
				v170 = (v35 as u64);
				v171 = (((v146 as u64)) as *const u32).read_unaligned();
				v176 = v170.wrapping_mul(((v171 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v178 = v176;
				break 'b20;
			}
		}
		'b23: {
			(((v166 as u64)) as *mut u64).write_unaligned(v178);
			v182 = v26.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v183 = (cx.fp as u64).wrapping_add(3240);
			v186 = ((((v37 as u64)).wrapping_sub(v131)).leading_zeros() as u64);
			(((v183 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v186 as u32))));
			v190 = (cx.fp as u64).wrapping_add(3244);
			v191 = (v39.leading_zeros() as u64);
			(((v190 as u64)) as *mut u32).write_unaligned(7u32.wrapping_add(64u32.wrapping_sub(((v191 as u32)))));
			v196 = (cx.fp as u64).wrapping_add(3288);
			(((v196 as u64)) as *mut u64).write_unaligned(v39.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
			v200 = (cx.fp as u64).wrapping_add(3296);
			v201 = (v182 as u64);
			v202 = (((v183 as u64)) as *const u32).read_unaligned();
			v207 = v201.wrapping_mul(((v202 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v208 = (((v190 as u64)) as *const u32).read_unaligned();
			(((v200 as u64)) as *mut u64).write_unaligned(v207.wrapping_add(v201.wrapping_mul(((v208 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64)));
			v216 = (((v137 as u64)) as *const u64).read_unaligned();
			v217 = (((v151 as u64)) as *const u64).read_unaligned();
			v218 = (((v166 as u64)) as *const u64).read_unaligned();
			if ((v217.wrapping_add(v218) < v216)) {
				v222 = (((v151 as u64)) as *const u64).read_unaligned();
				v223 = (((v166 as u64)) as *const u64).read_unaligned();
				v224 = v222.wrapping_add(v223);
				v227 = v224;
				break 'b23;
			} else {
				v227 = v216;
				break 'b23;
			}
		}
		v228 = (((v95 as u64)) as *const u64).read_unaligned();
		v230 = splat(if ((v228 < v227)) { u32::MAX } else { 0 });
		v231 = and_r(v9, v230);
		v232 = bic_r(v9, v230);
		v233 = (((base_on(&v231, (v95 as u64)) as u64)) as *const u64).read_unaligned();
		v234 = if any(&v232) { v227 } else { v233 };
		v235 = (((v196 as u64)) as *const u64).read_unaligned();
		v236 = (((v200 as u64)) as *const u64).read_unaligned();
		v239 = splat(if ((v235.wrapping_add(v236) < v234)) { u32::MAX } else { 0 });
		v240 = and_r(v9, v239);
		v241 = bic_r(v9, v239);
		v242 = (((base_on(&v240, (v196 as u64)) as u64)) as *const u64).read_unaligned();
		v243 = (((base_on(&v240, (v200 as u64)) as u64)) as *const u64).read_unaligned();
		v245 = if any(&v241) { v234 } else { v242.wrapping_add(v243) };
		v246 = (cx.fp as u64).wrapping_add(3312);
		(((v246 as u64)) as *mut u64).write_unaligned(v245);
		v248 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v40 as u64) as *const u8, (v248 as u64) as *mut u8, 248);
		return ;
	}
}

/// `due_to_merge`, called.
pub(super) unsafe fn i2520c06c4767f292(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<4>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v2, splat(a1 as u32), splat(a2 as u32), v6, splat(1u32 as u32));
			'l3: loop {
				v27 = any(&v22);
				if v27 {
					v30 = cne_r(v23, splat(4294967295u32 as u32));
					v31 = and_r(v22, v30);
					v32 = any(&v31);
					if v32 {
						v35 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, v23);
						v37 = lda_u32(add64(v35, splat64(360u64 as u64)), v31);
						v39 = lda_u32(add64(v35, splat64(364u64 as u64)), v31);
						v40 = add_r(v37, v39);
						v43 = cle_r(v24, R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-1)))));
						v44 = and_r(v31, v43);
						v45 = orr_r(v25, v44);
						v46 = bic_r(v31, v45);
						v47 = any(&v46);
						if v47 {
							'b13: {
								v51 = bsl_r(v46, add_r(v24, v40), v24);
								v53 = bsl_r(v46, add_r(v26, splat(1u32 as u32)), v26);
								v54 = fla((cx.fp as u64).wrapping_add(7424), 80);
								v55 = (l64(a0)[first(&v46) & 7] as u64);
								v57 = eq64(a0, splat64(v55 as u64));
								v58 = bic_r(v46, v57);
								v59 = any(&v58);
								if v59 {
									i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a0, v23);
									v63 = fla((cx.fp as u64).wrapping_add(19456), 80);
									cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(19456), &v46, 80);
									break 'b13;
								} else {
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, v55, v23);
									v67 = fla((cx.fp as u64).wrapping_add(19456), 80);
									cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(19456), &v46, 80);
									break 'b13;
								}
							}
							v71 = ld_u32(((cx.fp as u64).wrapping_add(7424).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v72 = bsl_r(v46, v71, v23);
							(v22, v23, v24, v25, v26) = (v46, v72, v51, v45, v53);
							continue 'l3;
						} else {
							(v22, v23, v24, v25, v26) = (v46, v23, v24, v45, v26);
							continue 'l3;
						}
					} else {
						v20 = v26;
						break 'b4;
					}
				} else {
					v20 = v26;
					break 'b4;
				}
			}
		} else {
			v18 = i2277a855a451a488(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `consolidate_places_items`'s chunk of every lane.
pub(super) unsafe fn i252dc6bb4ca96e8d(cx: Cx) {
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
	ibdb39f194ca3080c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_of`, called.
pub(super) unsafe fn i258e3e056a67b312(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v3: R<2>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v55: R<4>;
	'b3: {
		v3 = k;
		v12 = fla((cx.fp as u64).wrapping_add(6912), 240);
		{ let i = words2(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
		v14 = fla((cx.fp as u64).wrapping_add(6920), 240);
		{ let i = words2(iota(0)); stj_u64(v3, add64(a1, splat64(((((623u32 & ((!63u32)))) as u64)) as u64)), |j| (((cx.fp as u64).wrapping_add(6920)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
		v20 = fla((cx.fp as u64).wrapping_add(6928), 240);
		v22 = lda_u64(add64(a1, splat64(336u64 as u64)), v3);
		{ let i = words2(iota(0)); stj_u32(v3, (lo::<2, 4>(v22)), |j| (((cx.fp as u64).wrapping_add(6928)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
		v25 = fla((cx.fp as u64).wrapping_add(6932), 240);
		v27 = lda_u32(add64(a0, splat64(204u64 as u64)), v3);
		v28 = fla((cx.fp as u64).wrapping_add(14592), 64);
		v29 = (l64(a1)[first(&v3) & 7] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			i3891942290728e77(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, v27);
			v36 = fla((cx.fp as u64).wrapping_add(27648), 64);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(27648), &v3, 64);
			break 'b3;
		} else {
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, v29, v27);
			v40 = fla((cx.fp as u64).wrapping_add(27648), 64);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(27648), &v3, 64);
			break 'b3;
		}
	}
	v44 = ld_u32(((cx.fp as u64).wrapping_add(14592).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words2(iota(0)); stj_u32(v3, v44, |j| (((cx.fp as u64).wrapping_add(6932)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v46 = fla((cx.fp as u64).wrapping_add(6936), 240);
	v48 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v50 = lda_u32(add64(v48, splat64(12u64 as u64)), v3);
	{ let i = words2(iota(0)); stj_u8(v3, and_r(cne_r(v50, splat(0u32 as u32)), splat(1)), |j| (((cx.fp as u64).wrapping_add(6936)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(6912).wrapping_add(32u64), iota(0), 240), l64(a0), &v3, 208);
	v55 = fla((cx.fp as u64).wrapping_add(16896), 240);
	cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(6912), &v3, 240);
	return ;
}

/// `wv_owner`, called.
pub(super) unsafe fn i2598ec7b571f82f5(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `probe_none`, called.
pub(super) unsafe fn i25e0703306cc5d00(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v3: R<2>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 352);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 352), l64(a0), &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6192), 352);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6196), 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6200), 352);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6188), 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6204), 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6208), 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6212), 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6216), 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6220), 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6224), 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 352);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6064), 352);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6184), 352);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6152), 352);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6160), 352);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6168), 352);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6176), 352);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(17408), 352);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(5888), &v3, 352);
	return ;
}

