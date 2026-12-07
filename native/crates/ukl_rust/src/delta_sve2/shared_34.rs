//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `clif_f17_end_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6f01a10c82623b2d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ic6af428f2e570382(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = iea2e03edecfe1bb4(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i5ce141f3b63f194c(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6f11c02db765ad86(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i5b7ad6d9cc2dd407(cx, fp.wrapping_add(3072), v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6f623b3de7173914(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) {
	let mut v3: R<2>;
	let mut v13: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 2])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 2]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<2, 4>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<2, 4>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 2]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<2, 4>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<2, 4>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `text_ok`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6fb4d31a5a2241c1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v8 = 0u32;
	v9 = false;
	v10 = fla((fp as u64).wrapping_add(768), 4);
	v12 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v2);
	{ let p = ((fp as u64).wrapping_add(768)) as *mut u32; let v: R<2> = v12; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((fp as u64).wrapping_add(1024), 4);
				v25 = i7efbe6f0d0209fed(cx, fp.wrapping_add(2048), v15, a0, v10, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `sk_label_slot`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6fe3182c734a8471(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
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
	v15 = iab5a03801773a859(cx, fp.wrapping_add(2560), v1, 0u64, 0u32, a1);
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

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6fe365b513766df3(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v139: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ia215259217eebe44(cx, fp.wrapping_add(20480), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v8, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v107 = (((v71.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v114 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v115 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v103, v53, v114);
						v117 = (((v115.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v118 = 320u32.wrapping_add(v117);
						v120 = (((v115.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v122 = v118.wrapping_sub(v120).checked_div(4u32).unwrap_or(0);
						v125 = v122;
						break 'b12;
					} else {
						v125 = 0u32;
						break 'b12;
					}
				}
				v127 = clt_r(v94, splat(v125 as u32));
				v128 = and_r(v103, v127);
				v129 = any(&v128);
				if v129 {
					v131 = v68.wrapping_add(8u64);
					v132 = (((v131 as u64)) as *const u32).read_unaligned();
					v133 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v128, v53, v132);
					v134 = (((v131 as u64)) as *const u32).read_unaligned();
					v135 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v128, v53, v134);
					v137 = (((v135.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), v94));
					stg_u32_o((0u64.wrapping_add((v133 as u64))) as *mut u8, v139, 1, v128, splat(0u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i700e165011d598ae(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v59: u32;
	let mut v34: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v50: u32;
	let mut v51: u32;
	let mut v53: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(47616);
		i8700638f15d95730(cx, fp.wrapping_add(27648), v2, a0, a1, a2, false, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = if4d177b29973b08b(cx, fp.wrapping_add(27648), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(21248);
		v21 = (fp as u64).wrapping_add(30720);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(27648), v2, v19, v16, v20.wrapping_sub(v21));
		v24 = (((v17 as u64)) as *const u32).read_unaligned();
		v25 = if4d177b29973b08b(cx, fp.wrapping_add(27648), v2, a0, v24);
		v26 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v28 = (((v26 as u64)) as *const u64).read_unaligned();
		v30 = (((v28.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v30 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			v34 = (fp as u64).wrapping_add(27648);
			core::ptr::copy((v11 as u64) as *const u8, (v34 as u64) as *mut u8, 216);
			v36 = (fp as u64).wrapping_add(27832);
			v37 = (((v36 as u64)) as *const u64).read_unaligned();
			v39 = (((v37.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v40 = v39.wrapping_add(8u32);
			v41 = (fp as u64).wrapping_add(25600);
			v42 = (fp as u64).wrapping_add(37376);
			ibfb62eabf996964c(cx, fp.wrapping_add(27648), v2, v11, v41.wrapping_sub(v42));
			v45 = (((v41 as u64)) as *const u32).read_unaligned();
			v46 = (fp as u64).wrapping_add(26368);
			ibfb62eabf996964c(cx, fp.wrapping_add(27648), v2, v11, v46.wrapping_sub(v42));
			v50 = (((v46.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v51 = v45.wrapping_add(v50);
			core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
			v53 = (((v26 as u64)) as *const u64).read_unaligned();
			v55 = (((v53.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v56 = v51.wrapping_mul(v55);
			if ((v40 > v56)) {
				v59 = v40;
				break 'b3;
			} else {
				v59 = v56;
				break 'b3;
			}
		}
	}
	return v59;
}

/// `po_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i701a9df1205df285(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v21: bool;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v78: R<2>;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v82: bool;
	let mut v76: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v90: R<4>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v106: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: i64;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v117: u32;
	let mut v144: bool;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v193: bool;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v261: u64;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v208: u64;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v219: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v184: u32;
	let mut v231: bool;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v258: u32;
	let mut v239: R<4>;
	let mut v262: u64;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v255: u32;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v21 = false;
		v27 = (l64(a0)[first(&v4) & 7] as u64);
		v29 = eq64(a0, splat64(v27 as u64));
		v30 = bic_r(v4, v29);
		v31 = (l64(a1)[first(&v4) & 7] as u64);
		v33 = eq64(a1, splat64(v31 as u64));
		v34 = bic_r(v4, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			'b7: {
				v38 = add64(a1, splat64(48u64 as u64));
				v39 = lda_u32(v38, v4);
				v40 = cne_r(v39, splat(0u32 as u32));
				v41 = v40;
				v42 = and_r(v4, v41);
				v43 = add64(a1, splat64(16u64 as u64));
				v44 = lda_u64(v43, v42);
				v45 = add64(a1, splat64(56u64 as u64));
				v46 = lda_u32(v45, v42);
				v51 = lda_u8_o(add64(v44, cat_w(add_r(add_r(v46, splat(1704u32 as u32)), splat(1536u32 as u32)), R([vdupq_n_u32(0); 2]))), v42);
				v55 = and_r(v40, cne_r(v51, splat(255u32 as u32)));
				v56 = and_r(v4, v55);
				v57 = bic_r(v4, v55);
				v58 = any(&v56);
				if v58 {
					v64 = lda_u32(v45, v56);
					v65 = add_r(v64, splat(1704u32 as u32));
					v66 = lda_u64(v43, v56);
					v70 = lda_u8_o(add64(v66, cat_w(add_r(v65, splat(1536u32 as u32)), R([vdupq_n_u32(0); 2]))), v56);
					v71 = v70;
					(v78, v79, v80, v81) = (v56, 0u32, splat(if v21 { u32::MAX } else { 0 }), v9);
					'l6: loop {
						v82 = any(&v78);
						if v82 {
							v85 = clt_r(splat(v79 as u32), v71);
							v86 = and_r(v78, v85);
							v87 = any(&v86);
							if v87 {
								v90 = lda_u64(v43, v86);
								v95 = lda_u8(add64(v90, cat_w(add_r(add_r(v65, splat(1544u32 as u32)), splat(v79 as u32)), R([vdupq_n_u32(0); 2]))), v86);
								v97 = ceq_r(v95, splat(1u32 as u32));
								v98 = v97;
								v99 = and_r(v86, v98);
								v100 = lda_u64(v43, v99);
								v101 = add_r(v65, splat(1560u32 as u32));
								v106 = lda_u64(add64(v100, cat_w(add_r(v101, splat(8u32.wrapping_mul(v79) as u32)), R([vdupq_n_u32(0); 2]))), v99);
								v109 = and_r(v97, eq64(v106, a2));
								v110 = and_r(v86, v109);
								v111 = bsl_r(v110, splat(if true { u32::MAX } else { 0 }), v80);
								v112 = orr_r(v81, v110);
								v113 = bic_r(v86, v112);
								v114 = any(&v113);
								if v114 {
									v117 = v79.wrapping_add(1u32);
									(v78, v79, v80, v81) = (v113, v117, v111, v112);
									continue 'l6;
								} else {
									(v74, v75) = (v111, v112);
									break 'b7;
								}
							} else {
								(v74, v75) = (v80, v81);
								break 'b7;
							}
						} else {
							(v74, v75) = (v80, v81);
							break 'b7;
						}
					}
				} else {
					(v74, v75) = (splat(if v21 { u32::MAX } else { 0 }), v9);
					break 'b7;
				}
			}
			'b16: {
				v76 = any(&v57);
				if v76 {
					v120 = lda_u32(v38, v57);
					v122 = cne_r(v120, splat(0u32 as u32));
					v123 = and_r(v57, v122);
					v124 = any(&v123);
					if v124 {
						v132 = add64(a1, splat64(24u64 as u64));
						v133 = lda_u64(v132, v123);
						v134 = add64(a1, splat64(32u64 as u64));
						v135 = lda_u64(v134, v123);
						v136 = ((-1i64 as i32) as i64);
						v137 = i4ba25c24337d7200(cx, fp.wrapping_add(11264), v123, a0, v133, v135, splat64(v136 as u64), splat64(v136 as u64));
						(v140, v141, v142, v143) = (v123, 0u32, v74, v75);
						'l19: loop {
							v144 = any(&v140);
							if v144 {
								v147 = clt_r(splat(v141 as u32), v137);
								v148 = and_r(v140, v147);
								v149 = any(&v148);
								if v149 {
									'b34: {
										v152 = lda_u64(v132, v148);
										v153 = lda_u64(v134, v148);
										v155 = idda77bdee1b5f6f7(cx, fp.wrapping_add(11264), v148, a0, v152, v153, splat64(v136 as u64), splat64(v136 as u64), splat64(((v141 as i64)) as u64));
										v156 = cne_r(v155, splat(4294967295u32 as u32));
										v157 = v156;
										v158 = and_r(v148, v157);
										v159 = any(&v158);
										if v159 {
											v162 = lda_u64(v132, v158);
											v163 = cat_w(v155, R([vdupq_n_u32(0); 2]));
											v164 = fla((fp as u64).wrapping_add(10240), 4);
											v261 = (fp as u64).wrapping_add(10240);
											v165 = i9910cc37220dda8a(cx, fp.wrapping_add(11264), v158, a0, v162, v163, v261);
											v167 = bsl_r(v158, ceq_r(v165, splat(1u32 as u32)), v156);
											v170 = v167;
											break 'b34;
										} else {
											v170 = v156;
											break 'b34;
										}
									}
									v171 = v170;
									v172 = and_r(v148, v171);
									v173 = fla((fp as u64).wrapping_add(10240), 4);
									v174 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v177 = and_r(v170, eq64(v174, a2));
									v178 = and_r(v148, v177);
									v179 = bsl_r(v178, splat(if true { u32::MAX } else { 0 }), v142);
									v180 = orr_r(v143, v178);
									v181 = bic_r(v148, v180);
									v182 = any(&v181);
									if v182 {
										v184 = v141.wrapping_add(1u32);
										(v140, v141, v142, v143) = (v181, v184, v179, v180);
										continue 'l19;
									} else {
										(v127, v128) = (v180, v179);
										break 'b16;
									}
								} else {
									(v127, v128) = (v143, v142);
									break 'b16;
								}
							} else {
								(v127, v128) = (v143, v142);
								break 'b16;
							}
						}
					} else {
						(v127, v128) = (v75, v74);
						break 'b16;
					}
				} else {
					(v127, v128) = (v75, v74);
					break 'b16;
				}
			}
			v129 = bic_r(v4, v127);
			v130 = any(&v129);
			if v130 {
				(v189, v190, v191, v192) = (v129, 0u32, v127, v128);
				'l24: loop {
					'b33: {
						v193 = any(&v189);
						if v193 {
							v201 = lda_u32(add64(a1, splat64(52u64 as u64)), v189);
							v203 = clt_r(splat(v190 as u32), v201);
							v204 = and_r(v189, v203);
							v205 = any(&v204);
							if v205 {
								'b40: {
									v208 = (v190 as u64);
									v212 = eq64(and_r(shr64(a3, (v208 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v213 = and_r(v204, v212);
									v214 = bic_r(v204, v213);
									v215 = bic_r(v214, v191);
									v216 = any(&v215);
									if v216 {
										v219 = id1ed4f08e78b8e17(cx, fp.wrapping_add(11264), v215, a0, a1, splat(v190 as u32));
										(v227, v228, v229, v230) = (v215, 0u32, v192, v191);
										'l39: loop {
											v231 = any(&v227);
											if v231 {
												v234 = clt_r(splat(v228 as u32), v219);
												v235 = and_r(v227, v234);
												v236 = any(&v235);
												if v236 {
													v239 = fla((fp as u64).wrapping_add(10240), 4);
													v262 = (fp as u64).wrapping_add(10240);
													v240 = i385836b3575fb2e9(cx, fp.wrapping_add(11264), v235, a0, a1, splat(v190 as u32), v228, v262);
													v241 = ceq_r(v240, splat(1u32 as u32));
													v242 = v241;
													v243 = and_r(v235, v242);
													v244 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v247 = and_r(v241, eq64(v244, a2));
													v248 = and_r(v235, v247);
													v249 = bsl_r(v248, splat(if true { u32::MAX } else { 0 }), v229);
													v250 = orr_r(v230, v248);
													v251 = bic_r(v235, v250);
													v252 = any(&v251);
													if v252 {
														v255 = v228.wrapping_add(1u32);
														(v227, v228, v229, v230) = (v251, v255, v249, v250);
														continue 'l39;
													} else {
														(v222, v223) = (v250, v249);
														break 'b40;
													}
												} else {
													(v222, v223) = (v230, v229);
													break 'b40;
												}
											} else {
												(v222, v223) = (v230, v229);
												break 'b40;
											}
										}
									} else {
										(v222, v223) = (v191, v192);
										break 'b40;
									}
								}
								v224 = bic_r(v204, v222);
								v225 = any(&v224);
								if v225 {
									v258 = v190.wrapping_add(1u32);
									(v189, v190, v191, v192) = (v224, v258, v222, v223);
									continue 'l24;
								} else {
									(v195, v196) = (v222, v223);
									break 'b33;
								}
							} else {
								(v195, v196) = (v191, v192);
								break 'b33;
							}
						} else {
							(v195, v196) = (v191, v192);
							break 'b33;
						}
					}
					v197 = bic_r(v129, v195);
					v198 = bsl_r(v197, splat(if false { u32::MAX } else { 0 }), v196);
					v62 = v198;
					break 'b5;
				}
			} else {
				v62 = v128;
				break 'b5;
			}
		} else {
			v60 = i1c1e737d6d507f8d(cx, fp.wrapping_add(0), v4, v27, v31, a2, a3);
			v62 = v60;
			break 'b5;
		}
	}
	return v62;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i703ee6bae5c9edb1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i4a194983233733fb(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i7177a2259cb5de31(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i7de1d06725e63b42(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `sk_count_in`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i70547ed526248f01(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v239: R<4>;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v86: R<2>;
	let mut v87: u64;
	let mut v88: R<4>;
	let mut v83: R<4>;
	let mut v89: bool;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v139: R<4>;
	let mut v145: R<2>;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v142: R<4>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v117: u64;
	let mut v149: bool;
	let mut v143: bool;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v236: R<2>;
	let mut v161: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v168: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v197: R<4>;
	let mut v192: R<4>;
	let mut v180: u64;
	let mut v198: bool;
	let mut v193: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v223: u64;
	'b5: {
		v4 = k;
		v239 = fla((fp as u64).wrapping_add(0), 4);
		v240 = (fp as u64).wrapping_add(0);
		v241 = a4.wrapping_sub(v240);
		v242 = add64(v239, splat64(v241 as u64));
		v15 = fla((fp as u64).wrapping_add(1280), 24);
		stj_u64(v4, a0, |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 24)) as *mut u8);
		v17 = fla((fp as u64).wrapping_add(1288), 24);
		stj_u32(v4, a1, |j| (((fp as u64).wrapping_add(1288)).wrapping_add(j as u64 * 24)) as *mut u8);
		v19 = fla((fp as u64).wrapping_add(1292), 24);
		stj_u32(v4, a2, |j| (((fp as u64).wrapping_add(1292)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(1296), 24);
		stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1296)).wrapping_add(j as u64 * 24)) as *mut u8);
		v23 = i27fd87be1b1503fc(cx, fp.wrapping_add(4608), v4, v15);
		v26 = cne_r(v23, splat(1u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = i27fd87be1b1503fc(cx, fp.wrapping_add(4608), v28, v15);
				v32 = v31;
				v33 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v28, v15);
				if v29 {
					v38 = 0u32;
					'l6: loop {
						v39 = i27fd87be1b1503fc(cx, fp.wrapping_add(4608), v28, v15);
						if v29 {
							v44 = v38.wrapping_add(1u32);
							if v29 {
								if ((v44 < 256u32)) {
									v38 = v44;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v29 {
					v52 = 0u32;
					'l14: loop {
						v53 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v28, v15);
						if v29 {
							v66 = v52.wrapping_add(1u32);
							if v29 {
								if ((v66 < 256u32)) {
									v52 = v66;
									continue 'l14;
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
				} else {
					break 'b15;
				}
			}
			v55 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v28, v15);
			v56 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v28, v58);
			v60 = orr_r(v27, v59);
			v61 = bic_r(v28, v60);
			v62 = any(&v61);
			if v62 {
				'b29: {
					v75 = ceq_r(v32, splat(0u32 as u32));
					v76 = and_r(v61, v75);
					v77 = bic_r(v61, v75);
					v78 = any(&v76);
					if v78 {
						(v86, v87, v88) = (v76, 0u64, splat64(0u64 as u64));
						'l28: loop {
							v89 = any(&v86);
							if v89 {
								v91 = lt64(splat64(v87 as u64), v55);
								v92 = v91;
								v93 = and_r(v86, v92);
								v94 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
								v96 = and_r(v91, v94);
								v97 = and_r(v86, v96);
								v98 = any(&v97);
								if v98 {
									v101 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v97, v15);
									v103 = shr64(v101, (1u64 as u32) % 64);
									v107 = eor_r(v103, sub64(R([vdupq_n_u32(0); 4]), and_r(v101, splat64(1u64 as u64))));
									v108 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v97, v15);
									v110 = eq64(v107, a3);
									v111 = and_r(v97, v110);
									v112 = bsl_w(v111, v108, v88);
									v113 = bic_r(v97, v60);
									v114 = any(&v113);
									if v114 {
										v117 = v87.wrapping_add(1u64);
										(v86, v87, v88) = (v113, v117, v112);
										continue 'l28;
									} else {
										v83 = v112;
										break 'b29;
									}
								} else {
									v83 = v88;
									break 'b29;
								}
							} else {
								v83 = v88;
								break 'b29;
							}
						}
					} else {
						v83 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b38: {
					v84 = any(&v77);
					if v84 {
						'b42: {
							v121 = ceq_r(v32, splat(1u32 as u32));
							v122 = and_r(v77, v121);
							v123 = bic_r(v77, v121);
							v124 = any(&v122);
							if v124 {
								v132 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v122, v15);
								v134 = shr64(v132, (1u64 as u32) % 64);
								v139 = eor_r(v134, sub64(R([vdupq_n_u32(0); 4]), and_r(v132, splat64(1u64 as u64))));
								(v145, v146, v147, v148) = (v122, 0u64, splat64((0i64 as i64) as u64), v83);
								'l41: loop {
									v149 = any(&v145);
									if v149 {
										v151 = lt64(splat64(v146 as u64), v55);
										v152 = v151;
										v153 = and_r(v145, v152);
										v154 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
										v156 = and_r(v151, v154);
										v157 = and_r(v145, v156);
										v158 = any(&v157);
										if v158 {
											v161 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v157, v15);
											v165 = bsl_w(v157, add64(v147, v161), v147);
											v166 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v157, v15);
											v168 = v139;
											v173 = eq64(add64(v168, v165), a3);
											v174 = and_r(v157, v173);
											v175 = bsl_w(v174, v166, v148);
											v176 = bic_r(v157, v60);
											v177 = any(&v176);
											if v177 {
												v180 = v146.wrapping_add(1u64);
												(v145, v146, v147, v148) = (v176, v180, v165, v175);
												continue 'l41;
											} else {
												v142 = v175;
												break 'b42;
											}
										} else {
											v142 = v148;
											break 'b42;
										}
									} else {
										v142 = v148;
										break 'b42;
									}
								}
							} else {
								v142 = v83;
								break 'b42;
							}
						}
						v143 = any(&v123);
						if v143 {
							'b58: {
								v184 = ceq_r(v32, splat(2u32 as u32));
								v185 = and_r(v123, v184);
								v186 = bic_r(v123, v184);
								v187 = any(&v185);
								if v187 {
									(v195, v196, v197) = (v185, 0u64, v142);
									'l57: loop {
										v198 = any(&v195);
										if v198 {
											v200 = lt64(splat64(v196 as u64), v55);
											v201 = v200;
											v202 = and_r(v195, v201);
											v203 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
											v205 = and_r(v200, v203);
											v206 = and_r(v195, v205);
											v207 = any(&v206);
											if v207 {
												v210 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v206, v15);
												v211 = v210;
												v212 = i5740f8d3392670c0(cx, fp.wrapping_add(4608), v206, v15);
												v216 = eq64(v211, a3);
												v217 = and_r(v206, v216);
												v218 = bsl_w(v217, v212, v197);
												v219 = bic_r(v206, v60);
												v220 = any(&v219);
												if v220 {
													v223 = v196.wrapping_add(1u64);
													(v195, v196, v197) = (v219, v223, v218);
													continue 'l57;
												} else {
													v192 = v218;
													break 'b58;
												}
											} else {
												v192 = v197;
												break 'b58;
											}
										} else {
											v192 = v197;
											break 'b58;
										}
									}
								} else {
									v192 = v142;
									break 'b58;
								}
							}
							v193 = orr_r(v60, v186);
							(v127, v128) = (v193, v192);
							break 'b38;
						} else {
							(v127, v128) = (v60, v142);
							break 'b38;
						}
					} else {
						(v127, v128) = (v60, v83);
						break 'b38;
					}
				}
				v129 = bic_r(v61, v127);
				v130 = any(&v129);
				if v130 {
					v226 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
					v228 = ceq_r(v226, R([vdupq_n_u32(0); 2]));
					v229 = and_r(v129, v228);
					v230 = orr_r(v127, v229);
					v231 = bic_r(v129, v230);
					v232 = any(&v231);
					if v232 {
						{ let v: R<4> = v128; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v241 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v231, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v241 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v241 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v231, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v241 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v236 = bsl_r(v231, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v36 = v236;
						break 'b5;
					} else {
						v36 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v36 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v36;
}

/// `merge_encwords`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7057e8b1e63d001a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic9cca73f961ec27e(cx, fp.wrapping_add(8192), v1, splat64(v5 as u64), v64, v65);
	return;
}

/// `ch_step_arg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i709b728ef50000b3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: i64;
	let mut v56: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a1)[first(&v1) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = add64(a0, splat64(180u64 as u64));
				v26 = lda_u32(v25, v1);
				v27 = i92a77de643c91a0a(cx, fp.wrapping_add(17408), v1, a0, v26, a4, splat(2u32 as u32));
				v28 = lda_u32(v25, v1);
				v29 = i92a77de643c91a0a(cx, fp.wrapping_add(17408), v1, a0, v28, a4, splat(3u32 as u32));
				v30 = lda_u32(v25, v1);
				v31 = i92a77de643c91a0a(cx, fp.wrapping_add(9728), v1, a0, v30, a4, splat(4u32 as u32));
				v33 = lda_u32_o(add64(a1, splat64(440u64 as u64)), v1);
				v35 = eq64(v31, cat_w(v33, R([vdupq_n_u32(0); 2])));
				v36 = v35;
				v37 = and_r(v1, v36);
				v38 = any(&v37);
				if v38 {
					v44 = add_r(a5, splat(1u32 as u32));
					v45 = i4ba25c24337d7200(cx, fp.wrapping_add(9728), v37, a0, a2, a3, v27, v29);
					v47 = bsl_r(v37, ceq_r(v44, v45), v35);
					v50 = v47;
					break 'b6;
				} else {
					v50 = v35;
					break 'b6;
				}
			}
			v51 = v50;
			v52 = bic_r(v1, v51);
			v53 = ((-1i64 as i32) as i64);
			v56 = idda77bdee1b5f6f7(cx, fp.wrapping_add(9728), v1, a0, a2, a3, v27, v29, bsl_w(v52, cat_w(a5, R([vdupq_n_u32(0); 2])), splat64(v53 as u64)));
			v42 = v56;
			break 'b5;
		} else {
			v40 = i89f2604dc218e1c2(cx, fp.wrapping_add(0), v1, v14, v18, a2, a3, a4, a5);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `merge_enc_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i70e5f4a51f444d7f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i1a235d2689cb6276(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_run_walk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i70f17f8c2f650de0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: bool, a5: R<4>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v207: u64;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v143: R<2>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	'b5: {
		v3 = k;
		v24 = (l64(a0)[first(&v3) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v3, v26);
		v28 = (l64(a5)[first(&v3) & 7] as u64);
		v30 = eq64(a5, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			v35 = add64(a0, splat64(200u64 as u64));
			v36 = fla((fp as u64).wrapping_add(13824), 56);
			cpy(at((fp as u64).wrapping_add(13824), iota(0), 56), l64(v35), &v3, 56);
			v38 = fla((fp as u64).wrapping_add(13876), 56);
			v39 = ld_u32(((fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
			v40 = ceq_r(v39, splat(2u32 as u32));
			v41 = v40;
			v42 = and_r(v3, v41);
			v43 = fla((fp as u64).wrapping_add(13868), 56);
			v44 = ld_u32(((fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
			v46 = and_r(v40, ceq_r(v44, splat(1u32 as u32)));
			v47 = v46;
			v48 = and_r(v3, v47);
			v49 = fla((fp as u64).wrapping_add(13864), 56);
			v50 = ld_u32(((fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
			v53 = and_r(v46, cne_r(v50, splat(0u32 as u32)));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				v62 = fla((fp as u64).wrapping_add(10752), 4);
				v207 = (fp as u64).wrapping_add(10752);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v55, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v64 = iea2858d4675cbc93(cx, fp.wrapping_add(13824), v55, a0, a1, a2, a3, v207);
				v66 = ceq_r(v64, splat(4294967295u32 as u32));
				v67 = and_r(v55, v66);
				v68 = orr_r(v54, v67);
				v69 = bic_r(v55, v68);
				v70 = any(&v69);
				if v70 {
					v74 = lda_u64(add64(a0, splat64(216u64 as u64)), v69);
					v75 = fla((fp as u64).wrapping_add(19456), 56);
					cpy(at((fp as u64).wrapping_add(19456), iota(0), 56), l64(v35), &v69, 56);
					v77 = ld_u64(((fp as u64).wrapping_add(19456)) as *const u8, iota(0), 56);
					v78 = fla((fp as u64).wrapping_add(19488), 56);
					v79 = ld_u32(((fp as u64).wrapping_add(19488)) as *const u8, iota(0), 56);
					v84 = lda_u32_o(add64(v77, mul64(cat_w(add_r(v79, a3), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v69);
					v85 = if7c502eb9662b5bd(cx, fp.wrapping_add(22016), v69, a0, v84);
					v87 = lda_u32(add64(v85, splat64(344u64 as u64)), v69);
					v88 = sub_r(v87, splat(1u32 as u32));
					v89 = i8f34ca7bb06c4b77(cx, fp.wrapping_add(13824), v69, a0);
					v92 = lda_u32_o(add64(v74, cat_w(v64, R([vdupq_n_u32(0); 2]))), v69);
					(v95, v96, v97, v98, v99) = (v69, v92, v68, a7, a7);
					'l8: loop {
						'b13: {
							v100 = any(&v95);
							if v100 {
								v109 = cne_r(v96, splat(0u32 as u32));
								v110 = and_r(v95, v109);
								v111 = any(&v110);
								if v111 {
									'b18: {
										v114 = sub_r(v96, splat(1u32 as u32));
										v115 = i62da3362fd181df8(cx, fp.wrapping_add(13824), v110, a0, a1, a2, v85, v114);
										v116 = v115;
										v117 = and_r(v110, v116);
										v118 = any(&v117);
										if v118 {
											v122 = ne64(v89, splat64(0u64 as u64));
											v123 = and_r(v117, v122);
											v124 = any(&v123);
											if v124 {
												{ let mut b = bits(&v123); if b != 0 { let a = l64(add64(v89, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
												break 'b18;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									}
									'b23: {
										v128 = lda_u64(add64(v85, splat64(600u64 as u64)), v110);
										v129 = mul_r(splat(4u32 as u32), v114);
										v134 = lda_u32(add64(v85, add64(v128, cat_w(v129, R([vdupq_n_u32(0); 2])))), v110);
										v136 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v134.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
										v137 = and_r(v110, v136);
										v138 = bic_r(v110, v137);
										v139 = bic_r(v138, v97);
										v140 = any(&v139);
										if v140 {
											'b24: {
												cpy(at((fp as u64).wrapping_add(13824), iota(0), 56), l64(v35), &v139, 56);
												v147 = ld_u32(((fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
												v148 = ceq_r(v147, splat(4u32 as u32));
												v149 = v148;
												v150 = and_r(v139, v149);
												v151 = ld_u32(((fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
												v153 = and_r(v148, ceq_r(v151, splat(1u32 as u32)));
												v154 = v153;
												v155 = and_r(v139, v154);
												v156 = any(&v155);
												if v156 {
													v165 = i76a67fe81132699f(cx, fp.wrapping_add(13824), v155, v85, v114, v88);
													v167 = lda_u32(add64(a0, splat64(248u64 as u64)), v155);
													v170 = bsl_r(v155, lt64s(cat_w(v167, R([vdupq_n_u32(0); 2])), v165), v153);
													v173 = v170;
													break 'b24;
												} else {
													v173 = v153;
													break 'b24;
												}
											}
											v174 = v173;
											v175 = and_r(v139, v174);
											v176 = orr_r(v137, v175);
											v177 = bic_r(v139, v176);
											v178 = bic_r(v177, v97);
											v179 = any(&v178);
											if v179 {
												v181 = i23e4b4b6f6ba5680(cx, fp.wrapping_add(13824), v178, a0, a1, a2, v85, v114);
												v183 = ceq_r(v181, R([vdupq_n_u32(0); 2]));
												v184 = and_r(v178, v183);
												v185 = orr_r(v176, v184);
												v186 = bic_r(v178, v185);
												v187 = bic_r(v186, v97);
												v188 = any(&v187);
												if v188 {
													v192 = ib3e50f19ae67a6cd(cx, fp.wrapping_add(13824), v187, a0, a1, a2, orr_r(v114, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a5, a6, v98);
													v193 = bsl_r(v187, v192, v98);
													if a4 {
														v196 = bsl_r(v187, v192, v99);
														v197 = orr_r(v97, v187);
														(v159, v160, v161) = (v197, v193, v196);
														break 'b23;
													} else {
														(v159, v160, v161) = (v97, v193, v99);
														break 'b23;
													}
												} else {
													(v159, v160, v161) = (v97, v98, v99);
													break 'b23;
												}
											} else {
												(v159, v160, v161) = (v97, v98, v99);
												break 'b23;
											}
										} else {
											(v159, v160, v161) = (v97, v98, v99);
											break 'b23;
										}
									}
									v162 = bic_r(v110, v159);
									v163 = any(&v162);
									if v163 {
										v200 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v204 = lda_u32(add64(v74, cat_w(add_r(v200, v129), R([vdupq_n_u32(0); 2]))), v162);
										(v95, v96, v97, v98, v99) = (v162, v204, v159, v160, v161);
										continue 'l8;
									} else {
										(v102, v103, v104) = (v159, v160, v161);
										break 'b13;
									}
								} else {
									(v102, v103, v104) = (v97, v98, v99);
									break 'b13;
								}
							} else {
								(v102, v103, v104) = (v97, v98, v99);
								break 'b13;
							}
						}
						v105 = bic_r(v69, v102);
						v106 = bsl_r(v105, v103, v104);
						v60 = v106;
						break 'b5;
					}
				} else {
					v60 = a7;
					break 'b5;
				}
			} else {
				v60 = a7;
				break 'b5;
			}
		} else {
			v58 = ie9154a349c601d90(cx, fp.wrapping_add(0), v3, v24, a1, a2, a3, a4, v28, a6, a7);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i71022c63cae7c2f9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v12: R<2>;
	v0 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v9 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1));
	v12 = ldg_u32_o((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v9), 1);
	return cat_w(v12, R([vdupq_n_u32(0); 2]));
}

/// `fx_wants`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i710cc2bcdc05281a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 2]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `own_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i714707c691121604(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64) {
	let mut v3: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	'b3: {
		v3 = k;
		v22 = add64(a1, splat64(((((623u32 & ((!63u32)))) as u64)) as u64));
		v24 = lda_u64_o(add64(a1, splat64(336u64 as u64)), v3);
		v25 = lo::<2, 4>(v24);
		v27 = lda_u32(add64(a0, splat64(212u64 as u64)), v3);
		v28 = fla((fp as u64).wrapping_add(15104), 64);
		v29 = (l64(a1)[first(&v3) & 7] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			v35 = (fp as u64).wrapping_add(15104);
			v36 = (fp as u64).wrapping_add(28672);
			i2d25a532137096d0(cx, fp.wrapping_add(25600), v3, a1, v27, v35.wrapping_sub(v36));
			break 'b3;
		} else {
			v40 = (fp as u64).wrapping_add(15104);
			v41 = (fp as u64).wrapping_add(28672);
			id1eaa9e3d22215b1(cx, fp.wrapping_add(25600), v3, v29, v27, v40.wrapping_sub(v41));
			break 'b3;
		}
	}
	v46 = ld_u32(((fp as u64).wrapping_add(15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
	v48 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v50 = lda_u32_o(add64(v48, splat64(12u64 as u64)), v3);
	v52 = cne_r(v50, splat(0u32 as u32));
	v53 = bic_r(v3, v52);
	v54 = bsl_r(v53, splat(0u32 as u32), splat(1u32 as u32));
	v55 = fla((fp as u64).wrapping_add(7168), 248);
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), l64(a0), &v3, 216);
	v58 = fla((fp as u64).wrapping_add(17408), 248);
	v59 = add64(splat64(a2 as u64), v58);
	cpy(at((fp as u64).wrapping_add(17408).wrapping_add((a2 as u64)).wrapping_add(32u64), iota(0), 248), l64(a0), &v3, 216);
	stj_u64(v3, a1, |j| (((fp as u64).wrapping_add(17408).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u64(v3, v22, |j| (((fp as u64).wrapping_add(17408).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, v25, |j| (((fp as u64).wrapping_add(17408).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, v46, |j| (((fp as u64).wrapping_add(17408).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, v54, |j| (((fp as u64).wrapping_add(17408).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	return ;
}

/// `wv_rhead`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i71476f34a20194de(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a2);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(200u64);
				v44 = (fp as u64).wrapping_add(10752);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 56);
				v46 = (fp as u64).wrapping_add(10792);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (fp as u64).wrapping_add(10796);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = i73e2860c1ebdaed7(cx, fp.wrapping_add(10752), v40, v17, a2, a3, a4);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `ix_entry`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i715303effd803260(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	v2 = k;
	v10 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(112u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((a0.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	return add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32)));
}

/// `enc_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i716f98494583c2f2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> bool {
	let mut v2: R<2>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: u32;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		i2f1fbdff4a0ad4cb(cx, fp.wrapping_add(8704), v2, a0, v88, 0u32, 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		i2f1fbdff4a0ad4cb(cx, fp.wrapping_add(8704), v2, a0, v90, 0u32, 0u32, 8u32);
		if ((v33 == 0u32)) {
			v102 = true;
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i15fbdcbcec1d78e1(cx, fp.wrapping_add(8704), v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			if ((v99 == 4294967295u32)) {
				v102 = false;
				break 'b3;
			} else {
				i2f1fbdff4a0ad4cb(cx, fp.wrapping_add(8704), v2, a0, v88, v99, v95, 8u32);
				i49f98886da33fffa(cx, fp.wrapping_add(8704), v2, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v102 = true;
					break 'b3;
				} else {
					i2f1fbdff4a0ad4cb(cx, fp.wrapping_add(8704), v2, a0, v90, v99.wrapping_add(8u32.wrapping_mul(v95)), v96, 8u32);
					i49f98886da33fffa(cx, fp.wrapping_add(8704), v2, a1, a2, v96, 1u32, a4, a5, a6, a7);
					v102 = true;
					break 'b3;
				}
			}
		}
	}
	return v102;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7177a2259cb5de31(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = i9b18d0e95bd12272(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v32 = icb81523e1dbb6364(cx, fp.wrapping_add(4608), v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<2, 4>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i54b6954780745820(cx, fp.wrapping_add(2560), v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<2, 4>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = ie44dc3f2fcd228db(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `merge_stats_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i717fd47930bbaac6(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i26a121045562512f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ix_entry`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i71ed6b5a8fea791d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v10 = lda_u32_o(add64(a1, splat64(20u64 as u64)), v2);
	v11 = add_r(v10, splat(112u32 as u32));
	v14 = cat_w(and_r(v11, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v17 = lda_u32_o(add64(a0, cat_w(v11, R([vdupq_n_u32(0); 2]))), v2);
	v21 = lo::<2, 4>(add64(v14, mul64(sx64(v17), splat64((8i64 as i64) as u64))));
	return add_r(v21, mul_r(a2, splat(120u32 as u32)));
}

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i71ff370ef13bb363(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v12: u32;
	v0 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v12 = (((v7.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	return ((v12 as i64));
}

/// `wv_xknown`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7228b061c7cf7f06(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v23 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a3)));
		v24 = add_r(a2, splat(v23 as u32));
		v26 = add64(splat64(v18 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
		v27 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v1, v24), 1);
		v29 = ceq_r(v27, splat(1u32 as u32));
		v30 = and_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = i7e343c3df2e4a18e(cx, fp.wrapping_add(10752), v30, a0, a1, a3);
			v34 = (v33 != 4294967295u32);
			(v37, v38) = (v30, v34);
			break 'b3;
		} else {
			(v37, v38) = (v6, v12);
			break 'b3;
		}
	}
	'b8: {
		v39 = bic_r(v1, v37);
		v40 = any(&v39);
		if v40 {
			v42 = ceq_r(v27, splat(2u32 as u32));
			v43 = v42;
			v44 = and_r(v39, v43);
			v45 = add_r(v24, splat(4u32 as u32));
			v48 = ldg_u32_o(base_on(&v44, 0u64.wrapping_add((v18 as u64))), ix_on(v44, v45), 1);
			v52 = and_r(v42, ceq_r(and_r(v48, splat(255u32 as u32)), splat(v20 as u32)));
			v53 = and_r(v39, v52);
			v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), splat(if v38 { u32::MAX } else { 0 }));
			v55 = orr_r(v37, v53);
			v56 = bic_r(v39, v55);
			v57 = any(&v56);
			if v57 {
				v62 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v56, v24), 1);
				v63 = ceq_r(v62, splat(2u32 as u32));
				v65 = orr_r(v63, ceq_r(v62, splat(4u32 as u32)));
				v68 = bsl_r(v56, orr_r(v65, ceq_r(v62, splat(5u32 as u32))), v54);
				v60 = v68;
				break 'b8;
			} else {
				v60 = v54;
				break 'b8;
			}
		} else {
			v60 = splat(if v38 { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v60;
}

/// `plan_order_patterns_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i72609fcb72fc3cd0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i729c76c183c5c717(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v30: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0) & 7] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = ic6af428f2e570382(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = if02a015896fbeb88(cx, fp.wrapping_add(0), v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i72a17fc8346eb6ff(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i60ba3fc807ae9ae6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `replace_rows_clear`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i7343e3f599bcc450(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i6fe365b513766df3(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `drop_parts_clear_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i738cd30ea452ae95(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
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
		v13 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = if4d177b29973b08b(cx, fp.wrapping_add(8704), v4, a0, v19);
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

/// `wv_settled`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i73bedda5070fa7e9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u32, a4: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v91: R<2>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v24 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v31 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v37 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v31.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v81 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v75);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 2]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `replace_rows_replace_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i73c27cfb77d7f301(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v6: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v118: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(39424);
	i9c8e94a77e689ade(cx, fp.wrapping_add(22528), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(8704), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = ia215259217eebe44(cx, fp.wrapping_add(22528), v6, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i6506bd37c82c5674(cx, fp.wrapping_add(22528), v6, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v49) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = (fp as u64).wrapping_add(20992);
			core::ptr::copy((v69 as u64) as *const u8, (v121 as u64) as *mut u8, 32);
			v124 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = if4d177b29973b08b(cx, fp.wrapping_add(22528), v6, v51, v124);
			v126 = (fp as u64).wrapping_add(21000);
			v127 = (((v126 as u64)) as *const u64).read_unaligned();
			v129 = v125.wrapping_add(((v127 as u64)));
			v131 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v132 = if4d177b29973b08b(cx, fp.wrapping_add(22528), v6, v51, v131);
			i52274362f9b23efb(cx, fp.wrapping_add(22528), v6, v51, v121, v129, v132, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `probe_none`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i73c68bd2e8344ab9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v2: R<2>;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	v2 = k;
	v30 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
	v32 = (fp as u64).wrapping_add(17920);
	v33 = a2.wrapping_add(v32);
	v34 = v33.wrapping_add(0u64);
	v35 = v30.wrapping_add(0u64);
	core::ptr::copy((v35 as u64) as *const u8, (v34 as u64) as *mut u8, 176);
	(((v33.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v33.wrapping_add(264u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v33.wrapping_add(272u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v33.wrapping_add(280u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v33.wrapping_add(288u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v33.wrapping_add(296u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v33.wrapping_add(300u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v33.wrapping_add(304u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v33.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v33.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v33.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v33.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(2u32);
	(((v33.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v33.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v33.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v33.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v33.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v33.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v33.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v33.wrapping_add(360u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	return ;
}

/// `src_item`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i73d684404063d61a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64, a4: u64) {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v48: bool;
	let mut v55: u32;
	let mut v57: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v79: R<2>;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v63: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v70: u32;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: R<2>;
	let mut v88: u32;
	v2 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v18 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v21 = (fp as u64).wrapping_add(7680);
	v22 = (fp as u64).wrapping_add(27648);
	v23 = v21.wrapping_sub(v22);
	ic3c611bb678d94ac(cx, fp.wrapping_add(18944), v2, a0, v18, v23);
	v25 = v21.wrapping_add(16u64);
	v26 = (((v25 as u64)) as *const u64).read_unaligned();
	v27 = v21.wrapping_add(44u64);
	v28 = (((v27 as u64)) as *const u32).read_unaligned();
	v29 = v21.wrapping_add(48u64);
	v30 = (((v29 as u64)) as *const u32).read_unaligned();
	v31 = v21.wrapping_add(52u64);
	v32 = (((v31 as u64)) as *const u32).read_unaligned();
	(v34, v35, v36, v37, v38, v39, v40) = (v30, v28, a1, 0u32, v26, v14, v32);
	'l1: loop {
		'b9: {
			'b4: {
				v41 = v34.wrapping_sub(v35);
				v42 = i5b2b9be2d0159a11(cx, fp.wrapping_add(18944), v2, v21);
				v43 = v41.wrapping_add(v42);
				if ((v36 < v43)) {
					break 'b4;
				} else {
					if ((v37.wrapping_add(1u32) == v20)) {
						break 'b4;
					} else {
						v55 = v36.wrapping_sub(v43);
						ic3c611bb678d94ac(cx, fp.wrapping_add(18944), v2, a0, v40, v23);
						v57 = (((v25 as u64)) as *const u64).read_unaligned();
						v58 = (((v27 as u64)) as *const u32).read_unaligned();
						v59 = (((v29 as u64)) as *const u32).read_unaligned();
						v60 = (((v31 as u64)) as *const u32).read_unaligned();
						(v79, v80, v81, v82, v83, v84) = (v39, v59, v58, v55, v57, v60);
						break 'b9;
					}
				}
			}
			'b10: {
				(((a3 as u64)) as *mut u8).write_unaligned((((v36 >= v41)) as u8));
				v48 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
				if v48 {
					v63 = (((v38.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v66 = idcd86c68e451f1d9(cx, fp.wrapping_add(20480), v2, v38, 0u32, v63.wrapping_add(v36).wrapping_sub(v41), 1u32, 0u64);
					v68 = (((v66 as i64)) as u32);
					v72 = v68;
					break 'b10;
				} else {
					v70 = v35.wrapping_add(v36);
					v72 = v70;
					break 'b10;
				}
			}
			(((a2 as u64)) as *mut u32).write_unaligned(v72);
			v74 = (fp as u64).wrapping_add(16384);
			v75 = a4.wrapping_add(v74);
			core::ptr::copy((v21 as u64) as *const u8, (v75 as u64) as *mut u8, 80);
			v77 = orr_r(v39, v2);
			(v79, v80, v81, v82, v83, v84) = (v77, v34, v35, v36, v38, v40);
			break 'b9;
		}
		v85 = bic_r(v2, v79);
		v86 = any(&v85);
		if v86 {
			v88 = v37.wrapping_add(1u32);
			if v86 {
				(v34, v35, v36, v37, v38, v39, v40) = (v80, v81, v82, v88, v83, v79, v84);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rl_head`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i73e2860c1ebdaed7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	'b6: {
		'b3: {
			v0 = k;
			v13 = 0u32;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v35 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v38 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v35), 1);
						v30 = v38;
						break 'b6;
					} else {
						'b11: {
							v41 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
							v42 = and_r(v0, v41);
							v43 = bic_r(v0, v41);
							v44 = any(&v42);
							if v44 {
								v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
								v52 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v49), 1);
								v55 = v52;
								break 'b11;
							} else {
								v55 = splat(v13 as u32);
								break 'b11;
							}
						}
						v56 = any(&v43);
						if v56 {
							v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
							v64 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v43, v61), 1);
							v65 = bsl_r(v43, v64, v55);
							v30 = v65;
							break 'b6;
						} else {
							v30 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v19 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
		v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v19), 1);
		v30 = v22;
		break 'b6;
	}
	return v30;
}

