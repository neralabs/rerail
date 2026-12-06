//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wave_gate_pick_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if0dd9b970d1ba7f3(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u64;
	let mut v114: u64;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(24576), v7);
	v56 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ia215259217eebe44(cx, fp.wrapping_add(24576), v7, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i6506bd37c82c5674(cx, fp.wrapping_add(24576), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v7, v100);
			v102 = bic_r(v7, v101);
			v103 = any(&v102);
			if v103 {
				v105 = (fp as u64).wrapping_add(19968);
				v107 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v108 = if4d177b29973b08b(cx, fp.wrapping_add(24576), v102, v53, v107);
				v110 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v111 = (((v70 as u64)) as *const u32).read_unaligned();
				v112 = (fp as u64).wrapping_add(21760);
				i2eaf1d84988a9335(cx, fp.wrapping_add(24576), v102, v67, v108, 0u64, 2u32, v110, v111, 0u64);
				v114 = (fp as u64).wrapping_add(28160);
				core::ptr::copy((v114 as u64) as *const u8, (v112 as u64) as *mut u8, 56);
				core::ptr::copy((v112 as u64) as *const u8, (v105 as u64) as *mut u8, 56);
				v117 = i36f0026d67cac834(cx, fp.wrapping_add(24576), v102, v105, v93);
				v119 = ceq_r(v117, R([vdupq_n_u32(0); 2]));
				v120 = and_r(v102, v119);
				v121 = orr_r(v101, v120);
				v122 = bic_r(v102, v121);
				v123 = any(&v122);
				if v123 {
					v127 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v128 = if4d177b29973b08b(cx, fp.wrapping_add(24576), v122, v53, v127);
					v130 = { let b = bits(&v122); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v128.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v130));
					stg_u32_o((0u64.wrapping_add((v128 as u64))) as *mut u8, v132, 1, v122, v93);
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

/// `clif_f16_columns`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if0de564133859031(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v12: u32;
	v0 = k;
	v12 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v12;
}

/// `ch_binds_var`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if0e0c674e276088f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b5: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = (l64(a0)[first(&v2) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a1)[first(&v2) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b8: {
				v29 = add64(a0, splat64(180u64 as u64));
				v30 = lda_u32(v29, v2);
				v31 = if4d246773a9775bb(cx, fp.wrapping_add(9728), v2, a0, v30, a4, splat(4u32 as u32));
				v33 = lda_u32(add64(a1, splat64(428u64 as u64)), v2);
				v36 = eq64(v31, cat_w(v33, R([vdupq_n_u32(0); 2])));
				v37 = and_r(v2, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v44 = lda_u32(v29, v37);
						v45 = if4d246773a9775bb(cx, fp.wrapping_add(17408), v37, a0, v44, a4, splat(2u32 as u32));
						v46 = lda_u32(v29, v37);
						v47 = if4d246773a9775bb(cx, fp.wrapping_add(17408), v37, a0, v46, a4, splat(3u32 as u32));
						v49 = ib2f098119afef5fc(cx, fp.wrapping_add(9728), v37, a0, a2, a3, v45, v47, splat64((((-1i64 as i32) as i64)) as u64));
						v50 = cne_r(v49, splat(4294967295u32 as u32));
						v51 = v50;
						v52 = and_r(v37, v51);
						v53 = any(&v52);
						if v53 {
							v61 = cat_w(v49, R([vdupq_n_u32(0); 2]));
							v62 = fla((fp as u64).wrapping_add(8448), 8);
							v63 = i39c9e147f5a02d33(cx, fp.wrapping_add(9728), v52, a0, a2, v61, v62);
							v65 = bsl_r(v52, ceq_r(v63, splat(1u32 as u32)), v50);
							v68 = v65;
							break 'b9;
						} else {
							v68 = v50;
							break 'b9;
						}
					}
					v69 = v68;
					v70 = and_r(v37, v69);
					v71 = fla((fp as u64).wrapping_add(8448), 8);
					v72 = ld64n((fp as u64).wrapping_add(8448) as u64);
					v74 = and_r(v68, eq64(v72, a5));
					(v56, v57) = (v37, v74);
					break 'b8;
				} else {
					(v56, v57) = (v9, splat(if v17 { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v58 = bic_r(v2, v56);
			v59 = any(&v58);
			if v59 {
				'b14: {
					v77 = lda_u32(add64(a1, splat64(416u64 as u64)), v58);
					v79 = eq64(v31, cat_w(v77, R([vdupq_n_u32(0); 2])));
					v80 = v79;
					v81 = and_r(v58, v80);
					v82 = any(&v81);
					if v82 {
						v85 = i06b1bf946b8171f1(cx, fp.wrapping_add(9728), v81, a0, a1, a2, a3, a4, a5);
						v86 = bsl_r(v81, v85, v79);
						v89 = v86;
						break 'b14;
					} else {
						v89 = v79;
						break 'b14;
					}
				}
				v90 = bsl_r(v58, v89, v57);
				v42 = v90;
				break 'b5;
			} else {
				v42 = v57;
				break 'b5;
			}
		} else {
			v40 = i8a3072b8ccaf8ff1(cx, fp.wrapping_add(0), v2, v18, v22, a2, a3, a4, a5);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `state_owner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if0e31c0fafe93cca(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v20: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, splat(a1 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((fp as u64).wrapping_add(8960), 80);
					ibac819690b708a79(cx, fp.wrapping_add(12288), v25, a0, v12);
					v31 = fla((fp as u64).wrapping_add(20992), 80);
					cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(a2, v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(a2, v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if109092ab923e012(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `wave_map_write_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if128d91448b7fe06(cx: Cx) {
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
	i428a495150553654(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_head_settle_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if13a9d9c96967182(cx: Cx) {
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
	i0ce7ca5a9b517b5a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_run_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if1ae033fc4ef98da(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: bool;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v45: R<2>;
	let mut v36: R<4>;
	let mut v95: u64;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v68: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v69: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v14 = a0.wrapping_add(208u64);
		v15 = (fp as u64).wrapping_add(11776);
		core::ptr::copy((v14 as u64) as *const u8, (v15 as u64) as *mut u8, 56);
		v17 = (fp as u64).wrapping_add(11828);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = (v18 == 2u32);
		if v19 {
			v21 = (fp as u64).wrapping_add(11820);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			v23 = (v22 == 1u32);
			v26 = v23;
			break 'b3;
		} else {
			v26 = v19;
			break 'b3;
		}
	}
	'b6: {
		if v26 {
			v28 = (fp as u64).wrapping_add(11816);
			v29 = (((v28 as u64)) as *const u32).read_unaligned();
			v30 = (v29 != 0u32);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v26;
			break 'b6;
		}
	}
	'b9: {
		if v33 {
			v45 = splat(0u32 as u32);
			break 'b9;
		} else {
			v36 = fla((fp as u64).wrapping_add(9728), 4);
			v95 = (fp as u64).wrapping_add(9728);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v38 = i1605d4e8a5f18f26(cx, fp.wrapping_add(11776), v0, splat64(a0 as u64), a1, a2, v95);
			v40 = ceq_r(v38, splat(4294967295u32 as u32));
			v41 = and_r(v0, v40);
			v42 = bic_r(v0, v41);
			v43 = any(&v42);
			if v43 {
				v47 = (fp as u64).wrapping_add(17408);
				core::ptr::copy((v14 as u64) as *const u8, (v47 as u64) as *mut u8, 56);
				v49 = (((v47 as u64)) as *const u64).read_unaligned();
				v50 = (fp as u64).wrapping_add(17440);
				v51 = (((v50 as u64)) as *const u32).read_unaligned();
				v52 = add_r(splat(v51 as u32), a2);
				v56 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v49 as u64))) as *const u32, v52.0[r], v42.0[r])));
				v57 = i936ffcc34030fcc5(cx, fp.wrapping_add(19968), v42, a0, v56);
				v60 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v42, v38), 1);
				(v63, v64, v65) = (v42, v60, splat(0u32 as u32));
				'l12: loop {
					'b17: {
						v66 = any(&v63);
						if v66 {
							v72 = cne_r(v64, splat(0u32 as u32));
							v73 = and_r(v63, v72);
							v74 = any(&v73);
							if v74 {
								v77 = sub_r(v64, splat(1u32 as u32));
								v78 = ib5b5d36acfc5bdb3(cx, fp.wrapping_add(11776), v73, splat64(a0 as u64), a1, v57, v77);
								v79 = v78;
								v80 = and_r(v73, v79);
								v82 = bsl_r(v80, add_r(v65, splat(1u32 as u32)), v65);
								v83 = bic_r(v73, v41);
								v84 = any(&v83);
								if v84 {
									v87 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r))));
									v89 = add_r(v87, mul_r(splat(4u32 as u32), v77));
									v92 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v83, v89), 1);
									(v63, v64, v65) = (v83, v92, v82);
									continue 'l12;
								} else {
									v68 = v82;
									break 'b17;
								}
							} else {
								v68 = v65;
								break 'b17;
							}
						} else {
							v68 = v65;
							break 'b17;
						}
					}
					v69 = bsl_r(v42, v68, splat(0u32 as u32));
					v45 = v69;
					break 'b9;
				}
			} else {
				v45 = splat(0u32 as u32);
				break 'b9;
			}
		}
	}
	return v45;
}

/// `rel_create`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if1b2c376d28c7f00(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v58: u32;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v94: R<2>;
	let mut v98: R<2>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i12229ade444f0843(cx, fp.wrapping_add(3072), v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words2(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
										continue 'l9;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v45 = add_r(v26, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v45, 1, v30, splat(a4 as u32));
				v49 = add_r(v26, splat(208u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v49, 1, v30, splat(4294967295u32 as u32));
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				stg_u16_o((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)) as *mut u8, v26, 1, v30, splat(((v77 as u16)) as u32));
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 2])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v80, 1, v30, splat(v86 as u32));
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i099898f9d795cf92(cx, fp.wrapping_add(3072), v30, a6);
			if9281a23165069a3(cx, fp.wrapping_add(3072), v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			if9281a23165069a3(cx, fp.wrapping_add(3072), v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `wave_seed_open_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if1bbfedeb7b74db4(cx: Cx) {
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
	i35a31863dfb868b1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_ranges_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if1cc543de585ecdd(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v123: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(83968), v6);
	v56 = (fp as u64).wrapping_add(100864);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ia215259217eebe44(cx, fp.wrapping_add(83968), v6, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i6506bd37c82c5674(cx, fp.wrapping_add(83968), v6, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = fla((fp as u64).wrapping_add(19968), 216);
					v106 = fla((fp as u64).wrapping_add(26880), 216);
					ia1e38f2d97e30a90(cx, fp.wrapping_add(83968), v102, v53, v67, v70, false);
					v108 = fla((fp as u64).wrapping_add(103936), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(103936), &v102, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v102, 216);
					v112 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = fla((fp as u64).wrapping_add(33792), 64);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = if4d177b29973b08b(cx, fp.wrapping_add(83968), v102, v53, v115);
					v117 = fla((fp as u64).wrapping_add(35840), 64);
					i22d96c7c8f2830dc(cx, fp.wrapping_add(83968), v102, v116, v112);
					v119 = fla((fp as u64).wrapping_add(87040), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87040), &v102, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v102, 64);
					v123 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = (((v114 as u64)) as *const u32).read_unaligned();
					v125 = if4d177b29973b08b(cx, fp.wrapping_add(83968), v102, v53, v124);
					v126 = fla((fp as u64).wrapping_add(38144), 104);
					v128 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v129 = if4d177b29973b08b(cx, fp.wrapping_add(83968), v102, v53, v128);
					v130 = fla((fp as u64).wrapping_add(83968), 64);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v102, 64);
					v132 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
					v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v102);
					v135 = fla((fp as u64).wrapping_add(41472), 104);
					i144163cf7ba8b1da(cx, fp.wrapping_add(83968), v102, splat64(v129 as u64), v105, v134);
					v137 = fla((fp as u64).wrapping_add(110080), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110080), &v102, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v102, 104);
					v141 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v143 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v144 = fla((fp as u64).wrapping_add(83968), 216);
					cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(19968), &v102, 216);
					v146 = fla((fp as u64).wrapping_add(84152), 216);
					v147 = ld_u64(((fp as u64).wrapping_add(84152)) as *const u8, iota(0), 216);
					v149 = lda_u32_o(add64(v147, splat64(0u64 as u64)), v102);
					v152 = clt_r(v93, add_r(v149, splat(8u32 as u32)));
					v153 = and_r(v102, v152);
					v154 = any(&v153);
					if v154 {
						v157 = fla((fp as u64).wrapping_add(44800), 288);
						i57f76f35e258c716(cx, fp.wrapping_add(83968), v153, v105, splat64(v125 as u64));
						v159 = fla((fp as u64).wrapping_add(109056), 288);
						cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(109056), &v153, 288);
						ia54decfb36219b26(cx, fp.wrapping_add(83968), v153, splat64(v125 as u64), v126, v157, v93);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v164 = fla((fp as u64).wrapping_add(54016), 216);
				i9a10bee460ee146e(cx, fp.wrapping_add(83968), v102, v105);
				v166 = fla((fp as u64).wrapping_add(99840), 216);
				cpyb((fp as u64).wrapping_add(54016), (fp as u64).wrapping_add(99840), &v102, 216);
				v168 = ld_u32(((fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
				v169 = fla((fp as u64).wrapping_add(60928), 216);
				i9a10bee460ee146e(cx, fp.wrapping_add(83968), v102, v105);
				cpyb((fp as u64).wrapping_add(60928), (fp as u64).wrapping_add(99840), &v102, 216);
				v173 = ld_u32(((fp as u64).wrapping_add(60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v174 = add_r(v168, v173);
				cpyb((fp as u64).wrapping_add(83968), (fp as u64).wrapping_add(33792), &v102, 64);
				v176 = ld_u64(((fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
				v178 = lda_u32_o(add64(v176, splat64(4u64 as u64)), v102);
				v181 = clt_r(v93, mul_r(v174, v178));
				v182 = and_r(v102, v181);
				v183 = any(&v182);
				if v183 {
					v185 = fla((fp as u64).wrapping_add(67840), 480);
					ib58a75888912f26c(cx, fp.wrapping_add(83968), v182, v105, splat64(v125 as u64));
					v187 = fla((fp as u64).wrapping_add(121344), 480);
					cpyb((fp as u64).wrapping_add(67840), (fp as u64).wrapping_add(121344), &v182, 480);
					v190 = lda_u32_o(add64(v123, splat64(36u64 as u64)), v182);
					v192 = cne_r(v190, splat(0u32 as u32));
					v193 = bic_r(v182, v192);
					i584f97788e0d7a8d(cx, fp.wrapping_add(83968), v182, splat64(v125 as u64), v126, v185, bsl_r(v193, v141, v143), v93);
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

/// `po_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if21e4d7f3bec6a58(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v18: bool;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v105: u64;
	let mut v27: R<4>;
	let mut v106: u64;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v58: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v49: R<2>;
	let mut v88: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v102: u32;
	v2 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v19 = add64(a1, splat64(60u64 as u64));
	v20 = lda_u32(v19, v2);
	v21 = add_r(v20, splat(48u32 as u32));
	v22 = lda_u64(a1, v2);
	v23 = add64(a1, splat64(72u64 as u64));
	v24 = lda_u64(a1, v2);
	v25 = i2aa59f795989e6e0(cx, fp.wrapping_add(13824), v2, a0, v24, v23, a2);
	v26 = fla((fp as u64).wrapping_add(11520), 4);
	v105 = (fp as u64).wrapping_add(11520);
	v27 = fla((fp as u64).wrapping_add(11776), 4);
	v106 = (fp as u64).wrapping_add(11776);
	i4854460fa09e09e2(cx, fp.wrapping_add(13824), v2, a0, v22, v23, v25, v105, v106);
	v29 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
	v30 = lo::<2, 4>(v29);
	v31 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
	v32 = lo::<2, 4>(v31);
	v33 = lda_u64(a1, v2);
	v34 = lda_u32(v19, v2);
	v38 = lda_u32_o(add64(v33, cat_w(add_r(v34, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
	(v40, v41, v42, v43, v44) = (v2, 0u32, v21, splat(if v18 { u32::MAX } else { 0 }), v12);
	'l1: loop {
		'b6: {
			v45 = any(&v40);
			if v45 {
				v53 = clt_r(splat(v41 as u32), v38);
				v54 = and_r(v40, v53);
				v55 = any(&v54);
				if v55 {
					'b9: {
						v58 = lda_u64(a1, v54);
						v62 = lda_u32(add64(v58, cat_w(add_r(v42, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v54);
						v63 = ceq_r(v62, v30);
						v64 = v63;
						v65 = and_r(v54, v64);
						v66 = lda_u64(a1, v65);
						v70 = lda_u32(add64(v66, cat_w(add_r(v42, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v65);
						v73 = and_r(v63, ceq_r(v70, v32));
						v74 = and_r(v54, v73);
						v75 = lda_u64(a1, v74);
						v79 = lda_u32(add64(v75, cat_w(add_r(v42, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
						v82 = bsl_r(v74, cne_r(and_r(v79, splat(268435456u32 as u32)), splat(0u32 as u32)), v43);
						v83 = orr_r(v44, v74);
						v84 = bic_r(v54, v83);
						v85 = any(&v84);
						if v85 {
							v88 = lda_u64(a1, v84);
							v92 = lda_u32(add64(v88, cat_w(add_r(v42, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v84);
							v97 = bsl_r(v84, add_r(v42, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v92)))), v42);
							v100 = v97;
							break 'b9;
						} else {
							v100 = v42;
							break 'b9;
						}
					}
					if v85 {
						v102 = v41.wrapping_add(1u32);
						(v40, v41, v42, v43, v44) = (v84, v102, v100, v82, v83);
						continue 'l1;
					} else {
						(v47, v48) = (v83, v82);
						break 'b6;
					}
				} else {
					(v47, v48) = (v44, v43);
					break 'b6;
				}
			} else {
				(v47, v48) = (v44, v43);
				break 'b6;
			}
		}
		v49 = bic_r(v2, v47);
		return bsl_r(v49, splat(if false { u32::MAX } else { 0 }), v48);
	}
}

/// `wv_xown`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if272445b03b0fd9d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	'b3: {
		v0 = k;
		v14 = add64(a0, splat64(184u64 as u64));
		v15 = lda_u64(v14, v0);
		v16 = add64(a0, splat64(176u64 as u64));
		v17 = lda_u64(v16, v0);
		v21 = lda_u32_o(add64(v17, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
		v22 = i7baeab61bf5819cd(cx, fp.wrapping_add(10240), v0, v15, v21);
		v23 = ceq_r(v22, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = bic_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v28 = lda_u64(v16, v25);
			v32 = lda_u32_o(add64(v28, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v25);
			v36 = bsl_r(v25, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v23);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v23;
			break 'b3;
		}
	}
	'b6: {
		v40 = v39;
		v41 = bic_r(v0, v40);
		v42 = lda_u64(v16, v41);
		v46 = lda_u32_o(add64(v42, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v41);
		v49 = orr_r(v39, cne_r(and_r(v46, splat(536870912u32 as u32)), splat(0u32 as u32)));
		v50 = v49;
		v51 = bic_r(v0, v50);
		v52 = any(&v51);
		if v52 {
			v54 = lda_u64(v14, v51);
			v56 = ibee7ab0da3a1ba7b(cx, fp.wrapping_add(10240), v51, v54, add64(a0, splat64(208u64 as u64)), v22);
			v58 = bsl_r(v51, cne_r(v56, splat(4294967295u32 as u32)), v49);
			v61 = v58;
			break 'b6;
		} else {
			v61 = v49;
			break 'b6;
		}
	}
	return v61;
}

/// `consolidate_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if27eae6315aaaf24(cx: Cx) {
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
	ie501bd169ad73c98(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_pv_head_term`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if29ad6fc437391f0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: i64;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	'b5: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		sta_u64(a4, v2, splat64((0i64 as i64) as u64));
		v23 = add64(a2, splat64(28u64 as u64));
		v24 = lda_u32(v23, v2);
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(a2, v27);
			v32 = lda_u64(add64(a2, splat64(8u64 as u64)), v27);
			v33 = ((-1i64 as i32) as i64);
			v35 = ib2f098119afef5fc(cx, fp.wrapping_add(10240), v27, a0, v30, v32, splat64(v33 as u64), splat64(v33 as u64), splat64(((a3 as i64)) as u64));
			v37 = ceq_r(v35, splat(4294967295u32 as u32));
			v38 = bic_r(v27, v37);
			v39 = any(&v38);
			if v39 {
				v47 = lda_u64(a2, v38);
				v49 = i39c9e147f5a02d33(cx, fp.wrapping_add(10240), v38, a0, v47, cat_w(v35, R([vdupq_n_u32(0); 2])), a4);
				v50 = bsl_r(v38, v49, splat(0u32 as u32));
				(v42, v43) = (v27, v50);
				break 'b5;
			} else {
				(v42, v43) = (v27, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v42, v43) = (v10, splat(v14 as u32));
			break 'b5;
		}
	}
	'b10: {
		v44 = bic_r(v2, v42);
		v45 = any(&v44);
		if v45 {
			'b11: {
				v53 = lda_u32(v23, v44);
				v55 = ceq_r(v53, splat(1u32 as u32));
				v56 = and_r(v44, v55);
				v57 = any(&v56);
				if v57 {
					v63 = lda_u32(add64(a2, splat64(32u64 as u64)), v56);
					v64 = ife5bc35905c883b8(cx, fp.wrapping_add(10240), v56, a1, v63, splat(a3 as u32));
					sta_u64(a4, v56, v64);
					v66 = bsl_r(v56, splat(1u32 as u32), v43);
					v67 = orr_r(v42, v56);
					(v70, v71) = (v67, v66);
					break 'b11;
				} else {
					(v70, v71) = (v42, v43);
					break 'b11;
				}
			}
			v72 = bic_r(v44, v70);
			v73 = any(&v72);
			if v73 {
				'b16: {
					v75 = add64(a2, splat64(32u64 as u64));
					v76 = lda_u32(v75, v72);
					v80 = lda_u32_o(add64(a1, cat_w(add_r(v76, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v72);
					v82 = clt_r(splat(a3 as u32), v80);
					v83 = and_r(v72, v82);
					v84 = any(&v83);
					if v84 {
						v87 = lda_u32(v75, v83);
						v88 = add_r(v87, splat(40u32 as u32));
						v93 = lda_u64_o(add64(a1, cat_w(add_r(v88, splat(8u32.wrapping_mul(a3) as u32)), R([vdupq_n_u32(0); 2]))), v83);
						sta_u64(a4, v83, v93);
						v95 = bsl_r(v83, splat(1u32 as u32), v71);
						v96 = orr_r(v70, v83);
						(v99, v100) = (v96, v95);
						break 'b16;
					} else {
						(v99, v100) = (v70, v71);
						break 'b16;
					}
				}
				v101 = bic_r(v72, v99);
				v102 = any(&v101);
				if v102 {
					'b21: {
						v104 = lda_u32(v75, v101);
						v108 = lda_u32_o(add64(a1, cat_w(add_r(v104, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v101);
						v110 = ceq_r(v108, splat(1u32 as u32));
						v111 = and_r(v101, v110);
						v112 = any(&v111);
						if v112 {
							sta_u64(a4, v111, splat64((1i64 as i64) as u64));
							v116 = bsl_r(v111, splat(5u32 as u32), v100);
							v117 = orr_r(v99, v111);
							(v120, v121) = (v117, v116);
							break 'b21;
						} else {
							(v120, v121) = (v99, v100);
							break 'b21;
						}
					}
					v122 = bic_r(v101, v120);
					v123 = any(&v122);
					if v123 {
						'b26: {
							v125 = lda_u64(a2, v122);
							v127 = lda_u64(add64(a2, splat64(8u64 as u64)), v122);
							v128 = lda_u32(v75, v122);
							v132 = lda_u32_o(add64(a1, cat_w(add_r(v128, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v122);
							v134 = sx64(v132);
							v136 = ib2f098119afef5fc(cx, fp.wrapping_add(10240), v122, a0, v125, v127, v134, splat64((((-1i64 as i32) as i64)) as u64), splat64((0i64 as i64) as u64));
							v138 = ceq_r(v136, splat(4294967295u32 as u32));
							v139 = bic_r(v122, v138);
							v140 = any(&v139);
							if v140 {
								v143 = lda_u64(a2, v139);
								v145 = i39c9e147f5a02d33(cx, fp.wrapping_add(10240), v139, a0, v143, cat_w(v136, R([vdupq_n_u32(0); 2])), a4);
								v146 = bsl_r(v139, v145, splat(0u32 as u32));
								v149 = v146;
								break 'b26;
							} else {
								v149 = splat(0u32 as u32);
								break 'b26;
							}
						}
						v150 = bsl_r(v122, v149, v121);
						v60 = v150;
						break 'b10;
					} else {
						v60 = v121;
						break 'b10;
					}
				} else {
					v60 = v100;
					break 'b10;
				}
			} else {
				v60 = v71;
				break 'b10;
			}
		} else {
			v60 = v43;
			break 'b10;
		}
	}
	return v60;
}

/// `consolidate_xpasses_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if29ec26d3701193d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v77: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		ie53d3025947d15ff(cx, fp.wrapping_add(39936), v3, a0, a1, a2, true);
		v15 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v3, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(39936), v3, v23, v19);
		v26 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v30 = (((v24.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v3, a0, v31);
		v33 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v46 < v44)) {
					v53 = v44;
					break 'b6;
				} else {
					v53 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v54 = (fp as u64).wrapping_add(25600);
				ibe55576298da7a80(cx, fp.wrapping_add(39936), v3, v12);
				v56 = (fp as u64).wrapping_add(55808);
				core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54 as u64)) as *const u32).read_unaligned();
				v59 = (fp as u64).wrapping_add(32512);
				ibe55576298da7a80(cx, fp.wrapping_add(39936), v3, v12);
				core::ptr::copy((v56 as u64) as *const u8, (v59 as u64) as *mut u8, 216);
				v63 = (((v59.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v64 = v58.wrapping_add(v63);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v66 = (((v33 as u64)) as *const u64).read_unaligned();
				v68 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v69 = v64.wrapping_mul(v68);
				v71 = (((v30.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v71 < v69)) {
					v76 = v69;
					break 'b9;
				} else {
					v76 = 0u32;
					break 'b9;
				}
			}
			v77 = v53.wrapping_add(v76);
			v49 = v77;
			break 'b3;
		}
	}
	return v49;
}

/// `ch_fn_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if2dd32e702b0fdfa(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v0, 0u32, splat(v10 as u32), v4);
			'l3: loop {
				'b7: {
					v31 = 1232u32.wrapping_add(16u32.wrapping_mul(v27));
					v35 = lda_u32(add64(a0, splat64(((v31.wrapping_add(0u32) as u64)) as u64)), v26);
					v36 = cne_r(v35, splat(0u32 as u32));
					v39 = and_r(v36, eq64(cat_w(v35, R([vdupq_n_u32(0); 2])), a1));
					v40 = v39;
					v41 = and_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, splat64(((v31.wrapping_add(4u32) as u64)) as u64)), v41);
						v54 = bsl_r(v41, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), a2), v39);
						v57 = v54;
						break 'b7;
					} else {
						v57 = v39;
						break 'b7;
					}
				}
				'b12: {
					v58 = v57;
					v59 = and_r(v26, v58);
					v60 = bsl_r(v59, splat(v27 as u32), v28);
					v61 = orr_r(v29, v59);
					v62 = bic_r(v26, v61);
					v63 = any(&v62);
					if v63 {
						v65 = v27.wrapping_add(1u32);
						if v63 {
							if ((v65 < 83u32)) {
								(v26, v27, v28, v29) = (v62, v65, v60, v61);
								continue 'l3;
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
				v44 = bic_r(v0, v61);
				v45 = bsl_r(v44, splat(4294967295u32 as u32), v60);
				v24 = v45;
				break 'b4;
			}
		} else {
			v22 = ifee890db530ee15d(cx, fp.wrapping_add(0), v0, v15, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `wv_step`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if309c8e2ef9f6961(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v39: bool;
	let mut v42: bool;
	let mut v25: u32;
	let mut v26: u32;
	let mut v37: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: bool;
	let mut v46: u32;
	let mut v49: bool;
	let mut v52: bool;
	let mut v55: bool;
	'b3: {
		v2 = k;
		v12 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = v17.wrapping_add(48u32);
		v23 = (0u32 < a2);
		if v23 {
			v39 = (0u32 < v21);
			v42 = v39;
			break 'b3;
		} else {
			v42 = v23;
			break 'b3;
		}
	}
	'b7: {
		if v42 {
			(v25, v26) = (v22, 0u32);
			'l6: loop {
				v30 = (((a0.wrapping_add(((v25.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v34 = v25.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v30))));
				v35 = any(&v2);
				if v35 {
					v46 = v26.wrapping_add(1u32);
					if v35 {
						'b14: {
							v49 = (v46 < a2);
							if v49 {
								v52 = (v46 < v21);
								v55 = v52;
								break 'b14;
							} else {
								v55 = v49;
								break 'b14;
							}
						}
						if v55 {
							(v25, v26) = (v34, v46);
							continue 'l6;
						} else {
							v37 = v34;
							break 'b7;
						}
					} else {
						v37 = v34;
						break 'b7;
					}
				} else {
					v37 = v34;
					break 'b7;
				}
			}
		} else {
			v37 = v22;
			break 'b7;
		}
	}
	return v37;
}

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if3117b07d8e3fea9(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `rl_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if353219815566b76(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v30: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23) = (0u32, v6, v11);
					'l6: loop {
						'b10: {
							v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v30 == a1)) {
								v40 = orr_r(v22, v1);
								(v43, v44) = (v40, v21);
								break 'b10;
							} else {
								(v43, v44) = (v22, v23);
								break 'b10;
							}
						}
						v45 = bic_r(v1, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v21.wrapping_add(1u32);
							if v46 {
								v51 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v48 < v51)) {
									(v21, v22, v23) = (v48, v43, v44);
									continue 'l6;
								} else {
									(v33, v34) = (v43, v44);
									break 'b7;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b7;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b7;
						}
					}
				} else {
					(v33, v34) = (v6, v11);
					break 'b7;
				}
			}
			v35 = bic_r(v1, v33);
			v36 = if any(&v35) { 4294967295u32 } else { v34 };
			v19 = v36;
			break 'b3;
		}
	}
	return v19;
}

/// `k0_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if367cd7b15942637(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v7 = (fp as u64).wrapping_add(2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (fp as u64).wrapping_add(2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (fp as u64).wrapping_add(2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (fp as u64).wrapping_add(2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = i97f9860cc6d03b79(cx, fp.wrapping_add(3072), v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(9u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `ic_run_start`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if3765ffc1c3560fc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v11: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v66: R<2>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v11 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v11;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = id0cbf6dfa67cca4e(cx, fp.wrapping_add(1536), v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 2]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<2, 4>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<2, 4>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ldg_u64_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ldg_u64_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<2, 4>(cat_w(v48, R([vdupq_n_u32(0); 2]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<2, 4>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `xt_full`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if3dae36106848bb6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u64, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32) {
	let mut v0: R<2>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	v0 = k;
	v25 = (fp as u64).wrapping_add(9984);
	core::ptr::copy((a0 as u64) as *const u8, (v25 as u64) as *mut u8, 176);
	v27 = v25.wrapping_add(208u64);
	core::ptr::copy((a5 as u64) as *const u8, (v27 as u64) as *mut u8, 56);
	v29 = fla((fp as u64).wrapping_add(19456), 288);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(0u64), iota(0), 288), [(v25.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(208u64), iota(0), 288), [(v27 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(176u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(184u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(192u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(19456).wrapping_add(200u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a6 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(264u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a7 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(268u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a8 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(272u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a9 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(276u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a10 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(280u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, splat(a11 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add(284u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if3dde3f59d7cc434(cx: Cx) {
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
	i819b8ce10d436f2c(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_digests_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if3fc11ed6007b7e4(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	i10479d4debb85a5b(cx, fp.wrapping_add(46592), v7);
	v56 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ia215259217eebe44(cx, fp.wrapping_add(46592), v7, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i6506bd37c82c5674(cx, fp.wrapping_add(46592), v7, v59);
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
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = fla((fp as u64).wrapping_add(27904), 216);
			ia1e38f2d97e30a90(cx, fp.wrapping_add(46592), v7, v53, v67, v70, false);
			v125 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v7, v53, v132);
			v134 = fla((fp as u64).wrapping_add(36864), 64);
			i22d96c7c8f2830dc(cx, fp.wrapping_add(46592), v7, v133, v129);
			v136 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v7, v53, v139);
			v141 = fla((fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v7, v53, v143);
			v145 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32_o(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((fp as u64).wrapping_add(42496), 104);
			i144163cf7ba8b1da(cx, fp.wrapping_add(46592), v7, splat64(v144 as u64), v122, v149);
			v152 = fla((fp as u64).wrapping_add(72704), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v7, 104);
			i66fd616297579cab(cx, fp.wrapping_add(46592), v7, v122, v130, v141, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `wv_doc`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if401428685d75a03(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: u64) {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v51: R<4>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v64: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	v1 = k;
	v16 = fla((fp as u64).wrapping_add(6656), 176);
	v17 = mul_r(splat(8u32 as u32), a2);
	v20 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32))));
	v23 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v20), 1);
	v25 = i936ffcc34030fcc5(cx, fp.wrapping_add(23552), v1, a0, (lo::<2, 4>(v23)));
	v28 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(4u32 as u32))));
	v31 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v28), 1);
	v34 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(2u32 as u32))));
	v37 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v34), 1);
	v39 = i936ffcc34030fcc5(cx, fp.wrapping_add(23552), v1, a0, (lo::<2, 4>(v37)));
	v42 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(6u32 as u32))));
	v45 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v42), 1);
	v48 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(7u32 as u32))));
	v51 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v48), 1);
	v54 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(3u32 as u32))));
	v57 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v54), 1);
	v59 = i936ffcc34030fcc5(cx, fp.wrapping_add(23552), v1, a0, (lo::<2, 4>(v57)));
	v60 = fla((fp as u64).wrapping_add(25344), 176);
	stj_u64(v1, add64(v25, v31), |j| (((fp as u64).wrapping_add(25344)).wrapping_add(j as u64 * 176)) as *mut u8);
	v64 = fla((fp as u64).wrapping_add(25352), 176);
	stj_u64(v1, add64(v39, v45), |j| (((fp as u64).wrapping_add(25352)).wrapping_add(j as u64 * 176)) as *mut u8);
	v68 = fla((fp as u64).wrapping_add(25360), 176);
	stj_u64(v1, v59, |j| (((fp as u64).wrapping_add(25360)).wrapping_add(j as u64 * 176)) as *mut u8);
	v70 = fla((fp as u64).wrapping_add(25368), 176);
	stj_u64(v1, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(25368)).wrapping_add(j as u64 * 176)) as *mut u8);
	v72 = fla((fp as u64).wrapping_add(25376), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(25376)).wrapping_add(j as u64 * 176)) as *mut u8);
	v74 = ld_u64(((fp as u64).wrapping_add(25352)) as *const u8, iota(0), 176);
	i706f769600b98a71(cx, fp.wrapping_add(36864), v1, v74, v51, add64(v60, splat64(40u64 as u64)));
	v77 = fla((fp as u64).wrapping_add(31232), 176);
	cpyb((fp as u64).wrapping_add(31232), (fp as u64).wrapping_add(25344), &v1, 176);
	v79 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(31232), &v1, 176);
	cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(12288), &v1, 176);
	v82 = fla((fp as u64).wrapping_add(6688), 176);
	stj_u64(v1, splat64(a4 as u64), |j| (((fp as u64).wrapping_add(6688)).wrapping_add(j as u64 * 176)) as *mut u8);
	v84 = fla((fp as u64).wrapping_add(17920), 176);
	cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(6656), &v1, 176);
	return ;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if404ba874e05c5f4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v7 = a3.wrapping_add(a4);
		v8 = a3.wrapping_add(1u32);
		if ((v7 < v8)) {
			v13 = v8;
			break 'b3;
		} else {
			v13 = v7;
			break 'b3;
		}
	}
	'b6: {
		v18 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 < v18)) {
			v23 = v13;
			break 'b6;
		} else {
			v23 = v18;
			break 'b6;
		}
	}
	'b9: {
		if ((v23 < v8)) {
			v28 = v8;
			break 'b9;
		} else {
			v28 = v23;
			break 'b9;
		}
	}
	return v28;
}

/// `wv_proposer`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if4a44b8a454760db(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v70: R<2>;
	let mut v76: bool;
	let mut v81: bool;
	let mut v78: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v79: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: u32;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v138: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v141: u32;
	'b3: {
		v0 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v28 = i237e2d0d85e249e0(cx, fp.wrapping_add(30208), v0, a0, a1);
		(((a2 as u64)) as *mut u32).write_unaligned((words2(v28)[last(&v0)] as u32));
		(((a3 as u64)) as *mut u32).write_unaligned(0u32);
		v31 = add_r(a1, splat(12u32 as u32));
		v34 = ldg_u32_o((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v0, v31), 1);
		v36 = R(core::array::from_fn(|r| vshlq_u32(and_r(v34, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
		v39 = ldg_u32_o((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v0, a1), 1);
		v40 = cne_r(v39, splat(2u32 as u32));
		v42 = orr_r(v40, ceq_r(v36, splat(0u32 as u32)));
		v43 = v42;
		v44 = bic_r(v0, v43);
		v45 = any(&v44);
		if v45 {
			v47 = i35bb24962c18b649(cx, fp.wrapping_add(30208), v44, a0, a1);
			v48 = bsl_r(v44, v47, v42);
			v51 = v48;
			break 'b3;
		} else {
			v51 = v42;
			break 'b3;
		}
	}
	'b7: {
		v52 = v51;
		v53 = and_r(v0, v52);
		v54 = bic_r(v0, v53);
		v55 = any(&v54);
		if v55 {
			v57 = fla((fp as u64).wrapping_add(10752), 288);
			v58 = a0.wrapping_add(208u64);
			v59 = add_r(a1, splat(24u32 as u32));
			v62 = ldg_u32_o((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v54, v59), 1);
			v63 = fla((fp as u64).wrapping_add(19968), 288);
			i86bb20b173506ab6(cx, fp.wrapping_add(30208), v54, a0, v21, v23, v25, v27, v58, v62, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v65 = fla((fp as u64).wrapping_add(49664), 288);
			cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(49664), &v54, 288);
			cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(19968), &v54, 288);
			(v72, v73, v74, v75) = (v54, 0u32, a1, splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v76 = any(&v72);
					if v76 {
						'b13: {
							v81 = (v73 < 8u32);
							if v81 {
								v86 = bsl_r(v72, cne_r(R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32(-(((v73 as u32) % 32) as i32))))), splat(0u32 as u32)), splat(if v81 { u32::MAX } else { 0 }));
								v89 = v86;
								break 'b13;
							} else {
								v89 = splat(if v81 { u32::MAX } else { 0 });
								break 'b13;
							}
						}
						v90 = v89;
						v91 = and_r(v72, v90);
						v92 = any(&v91);
						if v92 {
							'b18: {
								v94 = add_r(v74, splat(8u32 as u32));
								v97 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v91, v94), 1);
								v102 = bsl_r(v91, add_r(v74, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v97)))), v74);
								v105 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32(-(((v73 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v106 = v105;
								v107 = bic_r(v91, v106);
								v108 = any(&v107);
								if v108 {
									v111 = i35bb24962c18b649(cx, fp.wrapping_add(30208), v107, a0, v102);
									v112 = bsl_r(v107, v111, v105);
									v115 = v112;
									break 'b18;
								} else {
									v115 = v105;
									break 'b18;
								}
							}
							'b23: {
								v116 = v115;
								v117 = and_r(v91, v116);
								v118 = bic_r(v91, v117);
								v119 = bic_r(v118, v53);
								v120 = any(&v119);
								if v120 {
									v122 = (((a3 as u64)) as *const u32).read_unaligned();
									(((a3 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
									v125 = i30abd750700875be(cx, fp.wrapping_add(30208), v119, v57, v102);
									v126 = (((a2 as u64)) as *const u32).read_unaligned();
									v128 = clt_r(v125, splat(v126 as u32));
									v129 = and_r(v119, v128);
									v130 = any(&v129);
									if v130 {
										(((a2 as u64)) as *mut u32).write_unaligned((words2(v125)[last(&v129)] as u32));
										v138 = bsl_r(v129, v102, v75);
										v133 = v138;
										break 'b23;
									} else {
										v133 = v75;
										break 'b23;
									}
								} else {
									v133 = v75;
									break 'b23;
								}
							}
							v134 = bic_r(v91, v53);
							v135 = any(&v134);
							if v135 {
								v141 = v73.wrapping_add(1u32);
								(v72, v73, v74, v75) = (v134, v141, v102, v133);
								continue 'l6;
							} else {
								v78 = v133;
								break 'b12;
							}
						} else {
							v78 = v75;
							break 'b12;
						}
					} else {
						v78 = v75;
						break 'b12;
					}
				}
				v79 = bsl_r(v54, v78, splat(4294967295u32 as u32));
				v70 = v79;
				break 'b7;
			}
		} else {
			v70 = splat(4294967295u32 as u32);
			break 'b7;
		}
	}
	return v70;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if4be97b59f268711(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u32;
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
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: u32;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	'b5: {
		v1 = k;
		v10 = 0u32;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v33 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v34 = icb81523e1dbb6364(cx, fp.wrapping_add(2048), v1, a0, v33, a3, 1u32);
			v35 = lo::<2, 4>(v34);
			v40 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v42 = clt_r(v35, v40);
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v43);
			v45 = any(&v44);
			if v45 {
				v51 = sub_r(v35, v40);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v44);
				v58 = add_r(v40, mul_r(v51, v56));
				(v61, v62, v63) = (v44, v44, splat(v10 as u32));
				'l6: loop {
					v64 = any(&v61);
					if v64 {
						v66 = iota(cx.lid0 % 32);
						v67 = (words2(v66)[first(&v61) & 7] as u32);
						v69 = ceq_r(v66, splat(v67 as u32));
						v70 = and_r(v61, v69);
						v71 = (l64(a0)[first(&v70) & 7] as u64);
						v72 = (l64(a1)[first(&v70) & 7] as u64);
						v73 = (l64(a2)[first(&v70) & 7] as u64);
						v74 = (words2(a3)[first(&v70) & 7] as u32);
						v75 = iba2b1c8c39c051e5(cx, fp.wrapping_add(2048), v70, v71, v72, v73, 0u32, v74);
						v76 = bsl_r(v70, splat(v75 as u32), v63);
						v77 = bic_r(v61, v70);
						(v61, v62, v63) = (v77, v70, v76);
						continue 'l6;
					} else {
						v80 = bsl_r(v44, add_r(v58, v63), v35);
						v49 = v80;
						break 'b5;
					}
				}
			} else {
				v49 = v35;
				break 'b5;
			}
		} else {
			v47 = id04bb8740533f5ed(cx, fp.wrapping_add(0), v1, v13, v17, v22, a3);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if4c3dfaf6a26c187(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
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
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = ia904dda778bbcb52(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = if8530aaee686e8be(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v30, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = icb81523e1dbb6364(cx, fp.wrapping_add(5120), v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = i998ffcf53b221732(cx, fp.wrapping_add(3072), v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = i5cbd18879317efb2(cx, fp.wrapping_add(0), v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

