//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_count_items`'s chunk of every lane.
pub(super) unsafe fn i42d00c23481524ad(cx: Cx) {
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
	ib64efea7a4884015(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_ranges`, called.
pub(super) unsafe fn i42f5ae97e92b205c(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v3: R<2>;
	let mut v14: i64;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: i64;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: bool;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<4>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v135: u32;
	v3 = k;
	v14 = 0i64;
	v20 = fla((cx.fp as u64).wrapping_add(3584), 280);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 280), l64(a2), &v3, 280);
	(v23, v24, v25, v26) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v23);
			if v27 {
				v38 = add64(v20, splat64(12u64 as u64));
				v40 = mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v41 = add64(v38, v40);
				v42 = lda_u32(v41, v23);
				v44 = cge_r(v24, v42);
				v45 = and_r(v23, v44);
				v46 = any(&v45);
				if v46 {
					v49 = lda_u32(v41, v45);
					v52 = lda_u32(add64(add64(v20, splat64(24u64 as u64)), v40), v45);
					v55 = bsl_r(v45, add_r(v26, mul_r(v49, v52)), v26);
					v56 = lda_u32(v41, v45);
					v58 = bsl_r(v45, sub_r(v24, v56), v24);
					v60 = bsl_r(v45, add_r(v25, splat(1u32 as u32)), v25);
					(v23, v24, v25, v26) = (v45, v58, v60, v55);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v29 = add64(v20, splat64(24u64 as u64));
		v31 = mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v32 = add64(v29, v31);
		v33 = lda_u32(v32, v3);
		v35 = add_r(v26, mul_r(v24, v33));
		v36 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(v63, v64, v65, v66, v67, v68) = (v3, 0u32, splat64((9223372036854775807i64 as i64) as u64), splat64(v14 as u64), splat64(v36 as u64), splat64(v14 as u64));
		'l7: loop {
			'b12: {
				v69 = any(&v63);
				if v69 {
					v96 = lda_u32(v32, v63);
					v98 = clt_r(splat(v64 as u32), v96);
					v99 = and_r(v63, v98);
					v100 = any(&v99);
					if v100 {
						v103 = lda_u64(a1, v99);
						v104 = add64(a1, splat64(16u64 as u64));
						v105 = lda_u32(v104, v99);
						v107 = mul_r(splat(16u32 as u32), add_r(v35, splat(v64 as u32)));
						v111 = lda_u64(add64(v103, cat_w(add_r(v105, v107), R([vdupq_n_u32(0); 2]))), v99);
						v112 = lda_u64(a1, v99);
						v113 = lda_u32(v104, v99);
						v118 = lda_u64(add64(v112, cat_w(add_r(add_r(v113, v107), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v99);
						v120 = lt64s(v111, v65);
						v121 = and_r(v99, v120);
						v122 = bic_r(v99, v120);
						v124 = bsl_w(v122, v65, bsl_w(v121, v111, v66));
						v125 = bsl_w(v99, v124, v65);
						v127 = lt64s(v67, v118);
						v128 = and_r(v99, v127);
						v129 = bic_r(v99, v127);
						v131 = bsl_w(v129, v67, bsl_w(v128, v118, v68));
						v132 = bsl_w(v99, v131, v67);
						if v100 {
							v135 = v64.wrapping_add(1u32);
							(v63, v64, v65, v66, v67, v68) = (v99, v135, v125, v124, v132, v131);
							continue 'l7;
						} else {
							(v71, v72) = (v125, v132);
							break 'b12;
						}
					} else {
						(v71, v72) = (v65, v67);
						break 'b12;
					}
				} else {
					(v71, v72) = (v65, v67);
					break 'b12;
				}
			}
			v74 = lda_u32(add64(v20, v31), v3);
			v75 = add_r(v74, splat(120u32 as u32));
			v78 = cat_w(and_r(v75, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v81 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v75), 1);
			v85 = lo::<2, 4>(add64(v78, mul64(sx64(v81), splat64((8i64 as i64) as u64))));
			v87 = add_r(v85, mul_r(splat(16u32 as u32), v24));
			{ let i = words2(v87); stj_u64(v3, v71, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v91 = add_r(v87, splat(8u32 as u32));
			{ let i = words2(v91); stj_u64(v3, v72, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	}
}

/// `consolidate_enckeys_inner`, called.
pub(super) unsafe fn i430f9142ef1ac9f8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u64;
	let mut v140: u64;
	let mut v142: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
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
			v107 = (cx.fp as u64).wrapping_add(19968);
			v108 = (cx.fp as u64).wrapping_add(26624);
			i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, true);
			v110 = (cx.fp as u64).wrapping_add(75776);
			core::ptr::copy((v110 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
			core::ptr::copy((v108 as u64) as *const u8, (v107 as u64) as *mut u8, 208);
			v114 = (((v108.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v115 = (cx.fp as u64).wrapping_add(33280);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v117);
			v119 = (cx.fp as u64).wrapping_add(35328);
			i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v118, v114);
			v121 = (cx.fp as u64).wrapping_add(59392);
			core::ptr::copy((v121 as u64) as *const u8, (v119 as u64) as *mut u8, 64);
			core::ptr::copy((v119 as u64) as *const u8, (v115 as u64) as *mut u8, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = (cx.fp as u64).wrapping_add(37632);
			v128 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = (cx.fp as u64).wrapping_add(56320);
			core::ptr::copy((v115 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
			v132 = (((v130 as u64)) as *const u64).read_unaligned();
			v134 = (((v132.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v135 = (cx.fp as u64).wrapping_add(40960);
			if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v129, v107, v134);
			v137 = (cx.fp as u64).wrapping_add(81920);
			core::ptr::copy((v137 as u64) as *const u8, (v135 as u64) as *mut u8, 104);
			core::ptr::copy((v135 as u64) as *const u8, (v126 as u64) as *mut u8, 104);
			v140 = (cx.fp as u64).wrapping_add(44288);
			ifad3c780efe13f73(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v115, v125, v126);
			v142 = (cx.fp as u64).wrapping_add(87552);
			core::ptr::copy((v142 as u64) as *const u8, (v140 as u64) as *mut u8, 352);
			i8f6b04e52607f799(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `rr_next`, called.
pub(super) unsafe fn i4322b7bb48d3ef54(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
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
	v11 = i8afac8cd5ada5826(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i8afac8cd5ada5826(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `runs_get`, called.
pub(super) unsafe fn i43a07b67cb6eb116(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `consolidate_passes_items_n`, called.
pub(super) unsafe fn i43dc4832938a4b7d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v10 = (cx.fp as u64).wrapping_add(14080);
		i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
		v12 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v15 = (((v10.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v18, v15);
		v21 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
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

/// `wave_head_write_inner`, called.
pub(super) unsafe fn i44453087e45142ba(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v43: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v105: R<2>;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v133: R<2>;
	let mut v129: u32;
	let mut v131: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v134: R<2>;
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
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u64;
	let mut v155: u32;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: u32;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: u32;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u64;
	let mut v215: u64;
	let mut v219: u32;
	let mut v221: R<2>;
	let mut v223: u32;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v276: R<2>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v299: R<2>;
	let mut v300: u32;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v301: bool;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v442: u32;
	let mut v446: R<2>;
	let mut v449: R<2>;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v348: R<2>;
	let mut v349: R<4>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v459: R<4>;
	let mut v460: R<2>;
	let mut v314: R<4>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v364: R<2>;
	let mut v365: u32;
	let mut v358: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: bool;
	let mut v320: u32;
	let mut v323: R<4>;
	let mut v366: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v469: u32;
	let mut v470: u64;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v481: R<2>;
	let mut v487: R<2>;
	let mut v493: R<2>;
	let mut v499: R<2>;
	let mut v501: R<4>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v507: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v333: R<4>;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v403: R<2>;
	let mut v404: u32;
	let mut v511: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v530: R<4>;
	let mut v532: R<4>;
	let mut v533: R<2>;
	let mut v536: R<2>;
	let mut v508: R<2>;
	let mut v509: bool;
	let mut v390: R<4>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v368: R<2>;
	let mut v370: u32;
	let mut v372: R<4>;
	let mut v377: R<4>;
	let mut v378: i32;
	let mut v382: R<2>;
	let mut v405: bool;
	let mut v401: R<2>;
	let mut v541: R<2>;
	let mut v543: R<4>;
	let mut v548: R<2>;
	let mut v554: R<2>;
	let mut v571: R<2>;
	let mut v575: R<2>;
	let mut v576: R<4>;
	let mut v579: R<2>;
	let mut v580: u32;
	let mut v396: u32;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v559: u32;
	let mut v560: u64;
	let mut v561: R<4>;
	let mut v563: R<2>;
	let mut v581: bool;
	let mut v425: R<4>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v407: R<2>;
	let mut v410: R<4>;
	let mut v569: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: bool;
	let mut v431: u32;
	let mut v594: R<4>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v600: u32;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v622: R<2>;
	let mut v624: R<4>;
	let mut v629: R<4>;
	let mut v630: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v636: u32;
	let mut v637: u64;
	let mut v638: R<4>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v653: u32;
	let mut v654: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v658: u32;
	v13 = k;
	v43 = 0u32;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (cx.fp as u64).wrapping_add(7936);
	v78 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v80 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v83 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v87 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v75) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v105 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(8u32) as u32), a28);
			v110 = (((v101.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v105, splat(v110 as u32));
			v112 = v111;
			v113 = bic_r(v13, v112);
			v114 = any(&v113);
			if v114 {
				'b8: {
					v117 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v118 = (v117 != 0u32);
					if v118 {
						v133 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v129 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v131 = bsl_r(v113, splat(if ((v129 != 0u32)) { u32::MAX } else { 0 }), splat(if v118 { u32::MAX } else { 0 }));
						v133 = v131;
						break 'b8;
					}
				}
				v134 = bsl_r(v113, v133, v111);
				v121 = v134;
				break 'b7;
			} else {
				v121 = v111;
				break 'b7;
			}
		}
		v122 = v121;
		v123 = and_r(v13, v122);
		v124 = bic_r(v13, v123);
		v125 = any(&v124);
		if v125 {
			v137 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v137);
			v140 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v140);
			v143 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v143);
			v146 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v146);
			v149 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v149);
			v152 = (((v91.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v153 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v152);
			v154 = v150.wrapping_add(324u64);
			v155 = (((v154 as u64)) as *const u32).read_unaligned();
			v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v155 as u32), v105), splat(3u32 as u32))));
			v162 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v124, v159), 1);
			v165 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v166 = and_r(v124, v165);
			v167 = orr_r(v123, v166);
			v168 = bic_r(v124, v167);
			v169 = any(&v168);
			if v169 {
				v172 = (((v94 as u64)) as *const u32).read_unaligned();
				v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v175 = i941a209dd616bf32(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, v138, v147, v150, v105, v172);
				v176 = i67eda304513c985d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, v138, v147, v150, v105, v172, v174);
				v177 = cne_r(v176, splat(4294967295u32 as u32));
				v179 = and_r(v177, cne_r(v176, splat(4294967294u32 as u32)));
				v181 = and_r(v179, cne_r(v176, splat(4294967293u32 as u32)));
				v185 = ceq_r(and_r(v181, cne_r(v176, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
				v186 = and_r(v168, v185);
				v187 = orr_r(v167, v186);
				v188 = bic_r(v168, v187);
				v189 = any(&v188);
				if v189 {
					'b19: {
						v192 = (((v154 as u64)) as *const u32).read_unaligned();
						v196 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v192 as u32), v105), splat(0u32 as u32))));
						v199 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v188, v196), 1);
						v200 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v138, v199, v172);
						v201 = and_r(v162, splat(268435455u32 as u32));
						v202 = add_r(v200, splat(8u32 as u32));
						v205 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v188, v202), 1);
						v206 = (cx.fp as u64).wrapping_add(23552);
						v207 = v91.wrapping_add(56u64);
						v208 = (((v207 as u64)) as *const u32).read_unaligned();
						v209 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, v208);
						v210 = v91.wrapping_add(60u64);
						v211 = (((v210 as u64)) as *const u32).read_unaligned();
						v212 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, v211);
						v213 = (cx.fp as u64).wrapping_add(25088);
						if43f96b001c56725(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v91, v209, v212, 5u32, v174, 2u32);
						v215 = (cx.fp as u64).wrapping_add(35840);
						core::ptr::copy((v215 as u64) as *const u8, (v213 as u64) as *mut u8, 48);
						core::ptr::copy((v213 as u64) as *const u8, (v206 as u64) as *mut u8, 48);
						v219 = (((v213.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v221 = add_r(splat(v174.wrapping_mul(8u32) as u32), v176);
						v223 = (((v147.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v226 = add_r(add_r(splat(v223 as u32), mul_r(splat(128u32 as u32), v221)), splat(8u32 as u32));
						v229 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v188, v226), 1);
						v230 = cne_r(v229, splat(0u32 as u32));
						v231 = ib233f4b411fd8461(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v138, v147, v150, v105, v172);
						v233 = cne_r(v231, splat(4294967295u32 as u32));
						v234 = and_r(v188, v233);
						v235 = any(&v234);
						if v235 {
							v238 = i34f27c2933206d72(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v234, v77, v138, v141, v144, v147, v206, v150, v153, v105, v172, v174);
							v240 = ceq_r(v238, splat(4294967295u32 as u32));
							v241 = and_r(v234, v240);
							v242 = orr_r(v187, v241);
							v243 = bic_r(v234, v242);
							v244 = any(&v243);
							if v244 {
								'b25: {
									v251 = mul_r(splat(4u32 as u32), v238);
									v254 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v251, splat(2u32 as u32))));
									v257 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v243, v254), 1);
									v258 = cat_w(v257, R([vdupq_n_u32(0); 2]));
									v261 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v251, splat(1u32 as u32))));
									v264 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v243, v261), 1);
									v267 = add64(v258, sx64(v264));
									v268 = cne_r(v201, splat(268435455u32 as u32));
									v271 = and_r(v268, cne_r(v201, splat(268435454u32 as u32)));
									v272 = and_r(v243, v271);
									v273 = any(&v272);
									if v273 {
										v276 = add_r(splat(5u32 as u32), v176);
										v280 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v272, v276), 4);
										v281 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v272, v77, v280);
										(v299, v300) = (v272, 0u32);
										'l24: loop {
											'b36: {
												v301 = any(&v299);
												if v301 {
													v309 = clt_r(splat(v300 as u32), v205);
													v310 = and_r(v299, v309);
													v311 = any(&v310);
													if v311 {
														v314 = i1babdaa3cd0f5dd4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v310, v77, v138, v141, v144, v147, v206, v150, v105, v200, v300);
														i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v310, v281, v201, splat(v300 as u32), v314);
														v316 = bic_r(v310, v242);
														v317 = any(&v316);
														if v317 {
															v320 = v300.wrapping_add(1u32);
															(v299, v300) = (v316, v320);
															continue 'l24;
														} else {
															break 'b36;
														}
													} else {
														break 'b36;
													}
												} else {
													break 'b36;
												}
											}
											'b48: {
												v303 = bic_r(v272, v242);
												v304 = v230;
												v305 = and_r(v303, v304);
												v306 = any(&v305);
												if v306 {
													v323 = ib41d1731411f391a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v305, v77, v138, v147, v206, v150, v105);
													i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v305, v281, v201, v205, v323);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v328 = eq64(v258, splat64((0i64 as i64) as u64));
											v329 = bic_r(v303, v328);
											v331 = bsl_r(v329, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v333 = lda_u64(add64(v281, splat64(600u64 as u64)), v303);
											v338 = add64(v281, add64(v333, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 2]))));
											v339 = v331;
											sta_u32(v338, v303, v339);
											i0e316599d7cb4fef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v303, v281, v201, v339);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v286 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v251, splat(3u32 as u32))));
								v289 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v243, v286), 1);
								v290 = eq64(v258, v267);
								v293 = orr_r(v290, ceq_r(v289, splat(268435455u32 as u32)));
								v294 = and_r(v243, v293);
								v295 = orr_r(v242, v294);
								v296 = bic_r(v243, v295);
								v297 = any(&v296);
								if v297 {
									'b45: {
										v343 = i3d5c83a57c753650(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v296, v138, v147, v150, v105, v172);
										v344 = add_r(splat(5u32 as u32), v343);
										v348 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v296, v344), 4);
										v349 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v296, v77, v348);
										v351 = lt64s(splat64((0i64 as i64) as u64), v258);
										v352 = and_r(v296, v351);
										v353 = any(&v352);
										if v353 {
											(v364, v365) = (v352, 0u32);
											'l44: loop {
												'b58: {
													v366 = any(&v364);
													if v366 {
														v385 = clt_r(splat(v365 as u32), v205);
														v386 = and_r(v364, v385);
														v387 = any(&v386);
														if v387 {
															v390 = i1babdaa3cd0f5dd4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v386, v77, v138, v141, v144, v147, v206, v150, v105, v200, v365);
															i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v386, v349, v289, splat(v365 as u32), v390);
															v392 = bic_r(v386, v295);
															v393 = any(&v392);
															if v393 {
																v396 = v365.wrapping_add(1u32);
																(v364, v365) = (v392, v396);
																continue 'l44;
															} else {
																break 'b58;
															}
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												}
												v368 = bic_r(v352, v295);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v368, v349, v289, v205, v258);
												v370 = ((-1i64 as i32) as u32);
												v372 = lda_u64(add64(v349, splat64(600u64 as u64)), v368);
												v377 = add64(v349, add64(v372, cat_w(mul_r(splat(4u32 as u32), v289), R([vdupq_n_u32(0); 2]))));
												v378 = (v370 as i32);
												sta_u32(v377, v368, splat(v378 as u32));
												i0e316599d7cb4fef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v368, v349, v289, splat(v378 as u32));
												v382 = bsl_r(v368, add_r(v289, splat(1u32 as u32)), v289);
												v358 = v382;
												break 'b45;
											}
										} else {
											v358 = v289;
											break 'b45;
										}
									}
									'b60: {
										v360 = lt64s(splat64((0i64 as i64) as u64), v267);
										v361 = and_r(v296, v360);
										v362 = any(&v361);
										if v362 {
											(v403, v404) = (v361, 0u32);
											'l59: loop {
												'b73: {
													v405 = any(&v403);
													if v405 {
														v420 = clt_r(splat(v404 as u32), v205);
														v421 = and_r(v403, v420);
														v422 = any(&v421);
														if v422 {
															v425 = i1babdaa3cd0f5dd4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v421, v77, v138, v141, v144, v147, v206, v150, v105, v200, v404);
															i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v421, v349, v358, splat(v404 as u32), v425);
															v427 = bic_r(v421, v295);
															v428 = any(&v427);
															if v428 {
																v431 = v404.wrapping_add(1u32);
																(v403, v404) = (v427, v431);
																continue 'l59;
															} else {
																break 'b73;
															}
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												v407 = bic_r(v361, v295);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v407, v349, v358, v205, v267);
												v410 = lda_u64(add64(v349, splat64(600u64 as u64)), v407);
												sta_u32(add64(v349, add64(v410, cat_w(mul_r(splat(4u32 as u32), v358), R([vdupq_n_u32(0); 2])))), v407, splat((1i64 as i32) as u32));
												i0e316599d7cb4fef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v407, v349, v358, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v401 = orr_r(v295, v296);
									v247 = v401;
									break 'b19;
								} else {
									v247 = v295;
									break 'b19;
								}
							} else {
								v247 = v242;
								break 'b19;
							}
						} else {
							v247 = v187;
							break 'b19;
						}
					}
					v248 = bic_r(v188, v247);
					v249 = any(&v248);
					if v249 {
						v435 = ceq_r(v201, splat(268435455u32 as u32));
						v436 = and_r(v248, v435);
						v437 = orr_r(v247, v436);
						v438 = bic_r(v248, v437);
						v439 = any(&v438);
						if v439 {
							'b39: {
								v442 = (((v154 as u64)) as *const u32).read_unaligned();
								v446 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v442 as u32), v105), splat(2u32 as u32))));
								v449 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v438, v446), 1);
								v451 = v449;
								v453 = and_r(v230, splat(if ((v219 != 0u32)) { u32::MAX } else { 0 }));
								v454 = v453;
								v455 = and_r(v438, v454);
								v456 = any(&v455);
								if v456 {
									v459 = fla((cx.fp as u64).wrapping_add(27392), 128);
									v460 = i395a4dd9f6129762(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v455, v77, v138, v141, v144, v147, v206, v150, v105, v200, v459);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v463 = v451;
								v465 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v463.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v466 = and_r(v438, v465);
								v467 = any(&v466);
								if v467 {
									'b61: {
										v469 = (((v207 as u64)) as *const u32).read_unaligned();
										v470 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v466, v77, v469);
										v471 = i23e1e47ddea64531(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v466, v77, v138, v141, v144, v147, v206, v150, v105, v200, v175);
										v472 = mul_r(splat(8u32 as u32), v201);
										v475 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v472, splat(0u32 as u32))));
										{ let i = words2(v475); stj_u32(v466, v175, |j| ((0u64.wrapping_add((v470 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v481 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v472, splat(1u32 as u32))));
										{ let i = words2(v481); stj_u32(v466, v471, |j| ((0u64.wrapping_add((v470 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v487 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v472, splat(2u32 as u32))));
										{ let i = words2(v487); stj_u32(v466, splat(0u32 as u32), |j| ((0u64.wrapping_add((v470 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v493 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v472, splat(3u32 as u32))));
										{ let i = words2(v493); stj_u32(v466, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v470 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v499 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v472, splat(4u32 as u32))));
										v501 = add64(splat64(v470 as u64), cat_w(v499, R([vdupq_n_u32(0); 2])));
										v502 = and_r(v466, v454);
										v503 = bic_r(v466, v454);
										v504 = any(&v502);
										if v504 {
											v511 = mul_r(splat(8u32 as u32), v175);
											v514 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v511, splat(2u32 as u32))));
											v517 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v502, v514), 1);
											v520 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v511, splat(1u32 as u32))));
											v523 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v502, v520), 1);
											v524 = sub_r(v523, splat(1u32 as u32));
											v525 = fla((cx.fp as u64).wrapping_add(32768), 176);
											cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v77 as u64); 8], &v502, 176);
											v527 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v502, v525, v517, v471);
											v528 = fla((cx.fp as u64).wrapping_add(39168), 80);
											ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v502, v525, v527);
											v530 = fla((cx.fp as u64).wrapping_add(51200), 80);
											cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v502, 80);
											v532 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v502, v528, v471, v524);
											v533 = lo::<2, 4>(v532);
											v536 = v533;
											break 'b61;
										} else {
											v536 = splat(v43 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words2(v499); stj_u32(v466, bsl_r(v503, splat(0u32 as u32), v536), |j| ((0u64.wrapping_add((v470 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v541 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v472, splat(5u32 as u32))));
										v543 = add64(splat64(v470 as u64), cat_w(v541, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v541); stj_u32(v466, bsl_r(v503, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v470 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v548 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v472, splat(6u32 as u32))));
										{ let i = words2(v548); stj_u32(v466, splat(0u32 as u32), |j| ((0u64.wrapping_add((v470 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v554 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v472, splat(7u32 as u32))));
										{ let i = words2(v554); stj_u32(v466, splat(0u32 as u32), |j| ((0u64.wrapping_add((v470 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v504 {
											v559 = (((v210 as u64)) as *const u32).read_unaligned();
											v560 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v502, v77, v559);
											v561 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v563 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i44456f17606eb3ff(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v502, v77, v147, v206, v560, v176, v561, v205, splat(if false { u32::MAX } else { 0 }), orr_r(v563, add_r(v201, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v569 = orr_r(v437, v466);
									v507 = v569;
									break 'b55;
								} else {
									v507 = v437;
									break 'b55;
								}
							}
							v508 = bic_r(v438, v507);
							v509 = any(&v508);
							if v509 {
								v571 = add_r(splat(5u32 as u32), v176);
								v575 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v508, v571), 4);
								v576 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v508, v77, v575);
								(v579, v580) = (v508, 0u32);
								'l70: loop {
									'b81: {
										v581 = any(&v579);
										if v581 {
											v589 = clt_r(splat(v580 as u32), v205);
											v590 = and_r(v579, v589);
											v591 = any(&v590);
											if v591 {
												v594 = i1babdaa3cd0f5dd4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v77, v138, v141, v144, v147, v206, v150, v105, v200, v580);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v576, v201, splat(v580 as u32), v594);
												v596 = bic_r(v590, v507);
												v597 = any(&v596);
												if v597 {
													v600 = v580.wrapping_add(1u32);
													(v579, v580) = (v596, v600);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v583 = v230;
										v584 = and_r(v508, v583);
										v585 = bic_r(v508, v583);
										v586 = any(&v584);
										if v586 {
											v603 = i00df6bb6faeba488(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v138, v147, v150, v105, v172, v174);
											v604 = ifcace68da846f6b3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v77, v138, v141, v144, v147, v206, v150, v153, v105, v200, v603, v172, v174);
											v607 = v604;
											break 'b86;
										} else {
											v607 = splat(v43 as u32);
											break 'b86;
										}
									}
									'b89: {
										v608 = bsl_r(v585, splat(4294967295u32 as u32), v607);
										if v586 {
											v613 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v608), splat(2u32 as u32))));
											v616 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v584, v613), 1);
											i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v576, v201, v205, cat_w(sub_r(splat(4294967295u32 as u32), v616), R([vdupq_n_u32(0); 2])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v622 = v463;
										v624 = lda_u64(add64(v576, splat64(600u64 as u64)), v508);
										v629 = add64(v576, add64(v624, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 2]))));
										v630 = v622;
										sta_u32(v629, v508, v630);
										i0e316599d7cb4fef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v508, v576, v201, v630);
										v633 = and_r(v508, v454);
										v634 = any(&v633);
										if v634 {
											v636 = (((v210 as u64)) as *const u32).read_unaligned();
											v637 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v633, v77, v636);
											v638 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v639 = i23e1e47ddea64531(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v633, v77, v138, v141, v144, v147, v206, v150, v105, v200, v175);
											v640 = cne_r(v639, splat(4294967295u32 as u32));
											v641 = R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i44456f17606eb3ff(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v633, v77, v147, v206, v637, v176, v638, v205, v640, orr_r(v641, add_r(v201, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v649 = and_r(v453, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v463.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v650 = and_r(v508, v649);
									v651 = any(&v650);
									if v651 {
										v653 = (((v210 as u64)) as *const u32).read_unaligned();
										v654 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, v77, v653);
										v655 = (((v207 as u64)) as *const u32).read_unaligned();
										v656 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, v77, v655);
										v658 = (((v656.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i308ce5df755b6d04(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, splat64(v654 as u64), splat(v658 as u32), v176, v576, v201);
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
	}
}

/// `wv_map_set`, called.
pub(super) unsafe fn i44456f17606eb3ff(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>) {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v59: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: u32;
	v2 = k;
	v14 = 0u32;
	v16 = R([vdupq_n_u32(0); 2]);
	v22 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v24 = (((v22.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
	v25 = v24.wrapping_sub(1u32);
	v26 = i4a3c20478ad36ed3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a4, a5, a6);
	v27 = and_r(v26, splat(v25 as u32));
	if ((0u32 <= v25)) {
		(v30, v31, v32, v33, v34, v35) = (v2, v27, splat(v14 as u32), v16, splat(v14 as u32), 0u32);
		'l3: loop {
			'b8: {
				v36 = a3.wrapping_add(328u64);
				v37 = mul_r(splat(4u32 as u32), v31);
				v39 = add64(splat64(v36 as u64), cat_w(v37, R([vdupq_n_u32(0); 2])));
				v40 = a7;
				v41 = and_r(v30, v40);
				v42 = bic_r(v30, v40);
				v43 = any(&v41);
				if v43 {
					'b9: {
						v47 = { let a = at(0u64.wrapping_add((v36 as u64)), v37, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
						v48 = bsl_r(v41, v47, v32);
						v51 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
						v52 = v51;
						v53 = and_r(v41, v52);
						v54 = any(&v53);
						if v54 {
							v61 = if6e9d55fc926835c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v53, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v48, a5, a6);
							v62 = bsl_r(v53, v61, v51);
							v65 = v62;
							break 'b9;
						} else {
							v65 = v51;
							break 'b9;
						}
					}
					v66 = v65;
					v67 = and_r(v41, v66);
					v68 = any(&v67);
					if v68 {
						{ let a = at(0u64.wrapping_add((v36 as u64)), v37, 1); let xs = words2(a8); let ys = [0; 8]; let b = bits(&v67); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						v71 = orr_r(v33, v67);
						(v57, v58) = (v71, v48);
						break 'b8;
					} else {
						(v57, v58) = (v33, v48);
						break 'b8;
					}
				} else {
					(v57, v58) = (v33, v32);
					break 'b8;
				}
			}
			'b14: {
				v59 = any(&v42);
				if v59 {
					v74 = { let a = at(0u64.wrapping_add((v36 as u64)), v37, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(a8); let b = bits(&v42); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					v75 = bsl_r(v42, v74, v34);
					v77 = ceq_r(v75, splat(4294967295u32 as u32));
					v78 = and_r(v42, v77);
					v79 = bic_r(v42, v78);
					v80 = bic_r(v79, v57);
					v82 = ceq_r(v75, splat(0u32 as u32));
					v83 = and_r(v80, v82);
					v84 = orr_r(v57, v83);
					(v87, v88, v89) = (v78, v84, v75);
					break 'b14;
				} else {
					(v87, v88, v89) = (v16, v57, v34);
					break 'b14;
				}
			}
			v90 = bic_r(v30, v87);
			v91 = bic_r(v90, v88);
			v94 = bsl_r(v91, and_r(add_r(v31, splat(1u32 as u32)), splat(v25 as u32)), v31);
			v95 = bic_r(v30, v88);
			v96 = any(&v95);
			if v96 {
				v98 = v35.wrapping_add(1u32);
				if v96 {
					if ((v98 <= v25)) {
						(v30, v31, v32, v33, v34, v35) = (v95, v94, v58, v88, v89, v98);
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

/// `order_fences_items_inner`, called.
pub(super) unsafe fn i44531e8cef01c4b1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v143 = i7b0cd0a13376dcbe(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `semi_change_header`'s chunk of every lane.
pub(super) unsafe fn i446fd3ddc72c1dd5(cx: Cx) {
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
	i7268c33231b50335(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_find`, called.
pub(super) unsafe fn i447d6b5b332a85e6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v16 = 0u32;
		v18 = R([vdupq_n_u32(0); 2]);
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = iad55abd564f45ab4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v16 as u32), v18, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = i3416272b65039dde(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v46, a0, a1, a2, a3, a4, a5, a6, splat(a8 as u32), splat(a9 as u32), splat(a10 as u32), sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v18, splat(v16 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `keys_of`, called.
pub(super) unsafe fn i449e386843d53b48(cx: Cx, k: R<2>, a0: R<4>) {
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v36: R<2>;
	let mut v50: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v74: R<2>;
	let mut v130: R<2>;
	let mut v131: u32;
	let mut v79: bool;
	let mut v132: bool;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v169: R<2>;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v81: R<2>;
	let mut v121: u32;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v172: bool;
	let mut v106: R<2>;
	let mut v109: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v159: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v118: u32;
	let mut v166: u32;
	let mut v183: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v174: R<4>;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v230: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v223: u32;
	let mut v252: R<4>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v234: R<4>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v243: R<4>;
	let mut v261: R<4>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v283: u32;
	v4 = k;
	v8 = 0u32;
	v20 = fla((cx.fp as u64).wrapping_add(6656), 216);
	{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v22 = add64(a0, splat64(184u64 as u64));
	v23 = lda_u64(v22, v4);
	v25 = lda_u32(add64(v23, splat64(0u64 as u64)), v4);
	v26 = lda_u64(v22, v4);
	v28 = lda_u32(add64(v26, splat64(24u64 as u64)), v4);
	(v30, v31, v32, v33) = (v4, 0u32, splat(v8 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v30);
			if v34 {
				v45 = clt_r(splat(v31 as u32), v28);
				v46 = and_r(v30, v45);
				v47 = any(&v46);
				if v47 {
					'b12: {
						v50 = lda_u64(v22, v46);
						v55 = lda_u32(add64(v50, splat64(((64u32.wrapping_add(v31.wrapping_mul(16u32)) as u64)) as u64)), v46);
						v56 = bsl_r(v46, v55, v32);
						v58 = cne_r(v56, splat(8u32 as u32));
						v59 = and_r(v46, v58);
						v60 = bic_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							v64 = lda_u64(v22, v60);
							v65 = add64(v20, splat64(56u64 as u64));
							v66 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
							v70 = id410e024776ced3a(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v60, v64, v31, add64(v65, mul64(cat_w(v66, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))));
							v71 = ceq_r(v70, v25);
							(v76, v77, v78) = (v60, 0u32, v71);
							'l11: loop {
								'b24: {
									v79 = any(&v76);
									if v79 {
										v101 = and_r(clt_r(splat(v77 as u32), v70), v78);
										v102 = and_r(v76, v101);
										v103 = any(&v102);
										if v103 {
											v106 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
											v109 = add64(v65, mul64(cat_w(v106, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
											v113 = lda_u32(add64(v109, splat64((((v77 as u64)).wrapping_mul(4u64)) as u64)), v102);
											v115 = bsl_r(v102, ceq_r(v113, splat(v77 as u32)), v78);
											if v103 {
												v118 = v77.wrapping_add(1u32);
												(v76, v77, v78) = (v102, v118, v115);
												continue 'l11;
											} else {
												v81 = v115;
												break 'b24;
											}
										} else {
											v81 = v78;
											break 'b24;
										}
									} else {
										v81 = v78;
										break 'b24;
									}
								}
								v83 = bsl_r(v60, orr_r(v33, v81), v33);
								v84 = add64(v20, splat64(36u64 as u64));
								v85 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								sta_u32(add64(v84, mul64(cat_w(v85, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v60, splat(8u32 as u32));
								v90 = add64(v20, splat64(16u64 as u64));
								v91 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								{ let i = words2(iota(0)); stj_u32(v60, add_r(v91, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v90, mul64(cat_w(v91, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v60, v70);
								v74 = v83;
								break 'b12;
							}
						} else {
							v74 = v33;
							break 'b12;
						}
					}
					if v47 {
						v121 = v31.wrapping_add(1u32);
						(v30, v31, v32, v33) = (v46, v121, v56, v74);
						continue 'l1;
					} else {
						v36 = v74;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		'b14: {
			v37 = cle_r(v25, splat(8u32 as u32));
			v40 = and_r(v37, ceq_r(v36, R([vdupq_n_u32(0); 2])));
			v41 = and_r(v4, v40);
			v42 = any(&v41);
			if v42 {
				(v130, v131) = (v41, 0u32);
				'l13: loop {
					'b27: {
						v132 = any(&v130);
						if v132 {
							v150 = clt_r(splat(v131 as u32), v25);
							v151 = and_r(v130, v150);
							v152 = any(&v151);
							if v152 {
								v155 = add64(v20, splat64(56u64 as u64));
								v156 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								v159 = add64(v155, mul64(cat_w(v156, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
								sta_u32(add64(v159, splat64((((v131 as u64)).wrapping_mul(4u64)) as u64)), v151, splat(v131 as u32));
								if v152 {
									v166 = v131.wrapping_add(1u32);
									(v130, v131) = (v151, v166);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v134 = add64(v20, splat64(36u64 as u64));
					v135 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
					sta_u32(add64(v134, mul64(cat_w(v135, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v41, splat(8u32 as u32));
					v140 = add64(v20, splat64(16u64 as u64));
					v141 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
					{ let i = words2(iota(0)); stj_u32(v41, add_r(v141, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v140, mul64(cat_w(v141, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v41, v25);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v126 = fla((cx.fp as u64).wrapping_add(6660), 216);
		v127 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
		{ let i = words2(iota(0)); stj_u32(v4, v127, |j| (((cx.fp as u64).wrapping_add(6660)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		(v169, v170, v171) = (v4, 0u32, splat(v8 as u32));
		'l21: loop {
			'b36: {
				v172 = any(&v169);
				if v172 {
					v178 = clt_r(splat(v170 as u32), v28);
					v179 = and_r(v169, v178);
					v180 = any(&v179);
					if v180 {
						'b40: {
							v183 = lda_u64(v22, v179);
							v188 = lda_u32(add64(v183, splat64(((64u32.wrapping_add(v170.wrapping_mul(16u32)) as u64)) as u64)), v179);
							v189 = bsl_r(v179, v188, v171);
							v192 = ceq_r(and_r(v189, splat(1u32 as u32)), splat(0u32 as u32));
							v193 = and_r(v179, v192);
							v194 = bic_r(v179, v193);
							v195 = any(&v194);
							if v195 {
								v198 = add64(v20, splat64(36u64 as u64));
								v199 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								sta_u32(add64(v198, mul64(cat_w(v199, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v194, v189);
								v204 = add64(v20, splat64(16u64 as u64));
								v205 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								v208 = add64(v204, mul64(cat_w(v205, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								v209 = lda_u64(v22, v194);
								v210 = add64(v20, splat64(56u64 as u64));
								v211 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								v215 = id410e024776ced3a(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v194, v209, v170, add64(v210, mul64(cat_w(v211, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))));
								sta_u32(v208, v194, v215);
								v217 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								{ let i = words2(iota(0)); stj_u32(v194, add_r(v217, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v180 {
							v223 = v170.wrapping_add(1u32);
							(v169, v170, v171) = (v179, v223, v189);
							continue 'l21;
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v174 = fla((cx.fp as u64).wrapping_add(6668), 216);
			{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			(v226, v227, v228, v229) = (v4, 0u32, splat(v8 as u32), splat(v8 as u32));
			'l39: loop {
				'b47: {
					v230 = any(&v226);
					if v230 {
						v247 = clt_r(splat(v227 as u32), v28);
						v248 = and_r(v226, v247);
						v249 = any(&v248);
						if v249 {
							'b50: {
								v252 = lda_u64(v22, v248);
								v254 = lda_u32(add64(v252, splat64(12u64 as u64)), v248);
								v255 = cne_r(v254, splat(0u32 as u32));
								v256 = v255;
								v257 = and_r(v248, v256);
								v258 = any(&v257);
								if v258 {
									v261 = lda_u64(v22, v257);
									v266 = lda_u32(add64(v261, splat64(((64u32.wrapping_add(v227.wrapping_mul(16u32)) as u64)) as u64)), v257);
									v267 = bsl_r(v257, v266, v228);
									v269 = bsl_r(v257, ceq_r(v267, splat(32u32 as u32)), v255);
									(v272, v273) = (v269, v267);
									break 'b50;
								} else {
									(v272, v273) = (v255, v228);
									break 'b50;
								}
							}
							v274 = v272;
							v275 = and_r(v248, v274);
							v276 = bic_r(v248, v274);
							v278 = bsl_r(v276, splat(0u32 as u32), bsl_r(v275, splat(1u32 as u32), v229));
							v279 = ld_u32(((cx.fp as u64).wrapping_add(6668)) as *const u8, iota(0), 216);
							{ let i = words2(iota(0)); stj_u32(v248, add_r(v279, v278), |j| (((cx.fp as u64).wrapping_add(6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v249 {
								v283 = v227.wrapping_add(1u32);
								(v226, v227, v228, v229) = (v248, v283, v273, v278);
								continue 'l39;
							} else {
								break 'b47;
							}
						} else {
							break 'b47;
						}
					} else {
						break 'b47;
					}
				}
				v232 = fla((cx.fp as u64).wrapping_add(6664), 216);
				v233 = ld_u32(((cx.fp as u64).wrapping_add(6668)) as *const u8, iota(0), 216);
				v234 = lda_u64(v22, v4);
				v236 = lda_u32(add64(v234, splat64(12u64 as u64)), v4);
				v238 = ceq_r(v236, splat(3u32 as u32));
				v239 = bic_r(v4, v238);
				{ let i = words2(iota(0)); stj_u32(v4, add_r(v233, bsl_r(v239, splat(0u32 as u32), v25)), |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				v243 = fla((cx.fp as u64).wrapping_add(15360), 216);
				cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(6656), &v4, 216);
				return ;
			}
		}
	}
}

/// `ord_a1`, called.
pub(super) unsafe fn i44d933b103d23696(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v18: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v41: u64;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, 64u64, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(splat64(v14 as u64), cat_w(v11, R([vdupq_n_u32(0); 2])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v41 = v14.wrapping_mul(16u64);
						(v13, v14, v15) = (v33, v41, v38);
						continue 'l1;
					} else {
						v18 = v38;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		v21 = ceq_r(and_r(v18, splat(1)), splat(0u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v21);
		v25 = lda_u32(add64(a0, splat64(132u64 as u64)), v22);
		v27 = lda_u32(add64(a0, splat64(120u64 as u64)), v23);
		return bsl_r(v23, v27, v25);
	}
}

/// `k0_pass_docs_items_n`, called.
#[inline]
pub(super) unsafe fn i44fec3dbcf7f9029(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<2>;
	let mut v4: u64;
	let mut v6: u64;
	let mut v8: u64;
	v1 = k;
	v4 = (((a2 as u64)) as *const u64).read_unaligned();
	v6 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v1, a0, ((v4 as u32)));
	v8 = (((v6.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	return ((v8 as u32));
}

/// `seq_b`, called.
pub(super) unsafe fn i452dd629577f90f2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	v0 = k;
	v25 = (((a0 as u64)) as *const u64).read_unaligned();
	v27 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v33 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v35 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v37 = ceq_r(a2, splat(0u32 as u32));
	v38 = bic_r(v0, v37);
	v39 = bsl_r(v38, splat(4u32 as u32), splat(3u32 as u32));
	v47 = add_r(add_r(splat(v29 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v27 as u32), a1), splat(v31 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v50 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v0, v47), 1);
	v51 = add_r(v50, a2);
	v57 = add_r(splat(v33 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v35 as u32)), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words2(iota(0)); stj_u32(v0, v39, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, v51, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `wv_doc`, called.
pub(super) unsafe fn i459eabcde7a20d86(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64) {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a2);
	v17 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32))));
	v20 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v20)));
	v25 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32))));
	v28 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v25), 1);
	v31 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32))));
	v34 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v31), 1);
	v36 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v34)));
	v39 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32))));
	v42 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v39), 1);
	v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32))));
	v48 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v45), 1);
	v51 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32))));
	v54 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v51), 1);
	v56 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words2(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i0ba56d3dad366b63(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `wave_head_clear`'s chunk of every lane.
pub(super) unsafe fn i45d1eb268f3d4dde(cx: Cx) {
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
	i56781efe01db6e67(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `xctx`, called.
pub(super) unsafe fn i45db29a17947f994(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64) {
	let mut v2: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	v2 = k;
	v22 = lda_u64(a0, v2);
	v24 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	v28 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	v29 = sub_r(v28, splat(1u32 as u32));
	v31 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	v32 = lda_u32(a1, v2);
	v34 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v35 = add_r(v34, splat(112u32 as u32));
	v38 = cat_w(and_r(v35, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v41 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v35), 1);
	v45 = lo::<2, 4>(add64(v38, mul64(sx64(v41), splat64((8i64 as i64) as u64))));
	v46 = fla((cx.fp as u64).wrapping_add(18688), 280);
	v47 = add64(v46, splat64(40u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(18688).wrapping_add(40u64), iota(0), 280), l64(add64(a1, splat64(232u64 as u64))), &v2, 240);
	v50 = fla((cx.fp as u64).wrapping_add(27648), 280);
	cpy(at((cx.fp as u64).wrapping_add(27648).wrapping_add(40u64), iota(0), 280), at((cx.fp as u64).wrapping_add(18688).wrapping_add(40u64), iota(0), 280), &v2, 240);
	{ let i = words2(iota(0)); stj_u64(v2, v22, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v2, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v24, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v29, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v31, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v32, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v45, |j| (((cx.fp as u64).wrapping_add(27648).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	return ;
}

/// `house_header_items_inner`, called.
pub(super) unsafe fn i45efd5672a1964a9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_next_step`, called.
pub(super) unsafe fn i46060cb410154b81(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: i64;
	let mut v15: bool;
	let mut v17: u32;
	let mut v29: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = false;
		v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v29 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8704), 352);
			v22 = fla((cx.fp as u64).wrapping_add(19968), 352);
			i34559f6e67c6d4d0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, a0, v17, 0u32, a1, 1u32, a2);
			v24 = fla((cx.fp as u64).wrapping_add(62464), 352);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(62464), &v1, 352);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(19968), &v1, 352);
			v27 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
			(v31, v32, v33, v34, v35, v36, v37, v38) = (v1, v27, splat64(v10 as u64), splat64(v10 as u64), splat(if v15 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v39 = any(&v31);
				if v39 {
					v42 = cne_r(v32, splat(4294967295u32 as u32));
					v43 = and_r(v31, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v47 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), splat(v17 as u32), v32);
							v48 = fla((cx.fp as u64).wrapping_add(39168), 80);
							ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), v47);
							v50 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v52 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(2u32 as u32));
							v53 = bsl_w(v43, v52, v33);
							v54 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), splat(v17 as u32), v32);
							ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), v54);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v57 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(3u32 as u32));
							v58 = bsl_w(v43, v57, v34);
							v59 = ceq_r(a3, R([vdupq_n_u32(0); 2]));
							v60 = v59;
							v61 = and_r(v43, v60);
							v62 = any(&v61);
							if v62 {
								v65 = lt64s(a4, v53);
								v66 = eq64(a4, v53);
								v70 = bsl_r(v61, orr_r(v65, and_r(v66, lt64s(a5, v58))), v35);
								v72 = bsl_r(v61, ceq_r(v70, R([vdupq_n_u32(0); 2])), v59);
								(v75, v76) = (v72, v70);
								break 'b11;
							} else {
								(v75, v76) = (v59, v35);
								break 'b11;
							}
						}
						'b16: {
							v77 = v75;
							v78 = and_r(v43, v77);
							v79 = bic_r(v43, v78);
							v80 = any(&v79);
							if v80 {
								'b17: {
									v82 = ceq_r(v36, splat(4294967295u32 as u32));
									v83 = v82;
									v84 = bic_r(v79, v83);
									v85 = any(&v84);
									if v85 {
										v92 = lt64s(v53, v37);
										v93 = eq64(v53, v37);
										v97 = bsl_r(v84, orr_r(v92, and_r(v93, lt64s(v58, v38))), v82);
										v100 = v97;
										break 'b17;
									} else {
										v100 = v82;
										break 'b17;
									}
								}
								v101 = v100;
								v102 = and_r(v79, v101);
								v103 = bsl_r(v102, v32, v36);
								v104 = bsl_w(v102, v53, v37);
								v105 = bsl_w(v102, v58, v38);
								(v88, v89, v90) = (v103, v104, v105);
								break 'b16;
							} else {
								(v88, v89, v90) = (v36, v37, v38);
								break 'b16;
							}
						}
						if v44 {
							v107 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v43, v21);
							(v31, v32, v33, v34, v35, v36, v37, v38) = (v43, v107, v53, v58, v76, v88, v89, v90);
							continue 'l4;
						} else {
							v29 = v88;
							break 'b3;
						}
					} else {
						v29 = v36;
						break 'b3;
					}
				} else {
					v29 = v36;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `consolidate_digests_items`'s chunk of every lane.
pub(super) unsafe fn i46516e927a4d75c3(cx: Cx) {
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
	id84ae6168d2b9386(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `state_has`, called.
pub(super) unsafe fn i466d9fb439c8bace(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(13568), 352);
	v7 = fla((cx.fp as u64).wrapping_add(24832), 352);
	i8dc085f0095551ac(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, a0, a1, a2, a3);
	v9 = fla((cx.fp as u64).wrapping_add(66048), 352);
	cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(66048), &v0, 352);
	cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(24832), &v0, 352);
	v12 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, v6);
	return cne_r(v12, splat(4294967295u32 as u32));
}

/// `merge_digests_inner`, called.
pub(super) unsafe fn i4684246facf78e11(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u64;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = (cx.fp as u64).wrapping_add(20992);
			v123 = (cx.fp as u64).wrapping_add(27648);
			i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v53, v67, v70, false);
			v125 = (cx.fp as u64).wrapping_add(65536);
			core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
			core::ptr::copy((v123 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
			v129 = (((v123.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v130 = (cx.fp as u64).wrapping_add(34304);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v53, v132);
			v134 = (cx.fp as u64).wrapping_add(36352);
			i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v133, v129);
			v136 = (cx.fp as u64).wrapping_add(49152);
			core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
			core::ptr::copy((v134 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v53, v139);
			v141 = (cx.fp as u64).wrapping_add(38656);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v53, v143);
			v145 = (cx.fp as u64).wrapping_add(46080);
			core::ptr::copy((v130 as u64) as *const u8, (v145 as u64) as *mut u8, 64);
			v147 = (((v145 as u64)) as *const u64).read_unaligned();
			v149 = (((v147.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = (cx.fp as u64).wrapping_add(41984);
			if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v144, v122, v149);
			v152 = (cx.fp as u64).wrapping_add(71680);
			core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 104);
			core::ptr::copy((v150 as u64) as *const u8, (v141 as u64) as *mut u8, 104);
			ifbeceb19bb586855(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v122, v130, v141, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `house_hash_items_n`, called.
pub(super) unsafe fn i4708ef3adaf0928f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `wv_known_mask`, called.
pub(super) unsafe fn i475298e41aafff84(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v54: u32;
	v0 = k;
	v4 = 0u32;
	v10 = false;
	(v12, v13, v14, v15, v16, v17) = (v0, 0u32, splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v18 = any(&v12);
			if v18 {
				v22 = add_r(a1, splat(8u32 as u32));
				v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v12, v22), 1);
				v26 = bsl_r(v12, v25, v14);
				v28 = clt_r(splat(v13 as u32), v26);
				v29 = and_r(v12, v28);
				v30 = any(&v29);
				if v30 {
					v37 = bsl_r(v29, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v13))) as u32)), v15);
					v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v37), 1);
					v41 = ceq_r(v40, splat(2u32 as u32));
					v43 = orr_r(v41, ceq_r(v40, splat(4u32 as u32)));
					v46 = bsl_r(v29, orr_r(v43, ceq_r(v40, splat(5u32 as u32))), v16);
					v47 = v46;
					v48 = and_r(v29, v47);
					v51 = bsl_r(v48, orr_r(v17, splat(1u32.wrapping_shl(v13 as u32) as u32)), v17);
					if v30 {
						v54 = v13.wrapping_add(1u32);
						(v12, v13, v14, v15, v16, v17) = (v29, v54, v26, v37, v46, v51);
						continue 'l1;
					} else {
						v20 = v51;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

