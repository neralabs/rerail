//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `i128_min`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0706abdb75acc0e8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v5 = add64(a1, splat64(8u64 as u64));
	v6 = lda_u64(v5, v0);
	v7 = add64(a0, splat64(8u64 as u64));
	v8 = lda_u64(v7, v0);
	v9 = lt64s(v6, v8);
	v10 = v9;
	v11 = bic_r(v0, v10);
	v12 = lda_u64(v5, v11);
	v13 = lda_u64(v7, v11);
	v14 = eq64(v12, v13);
	v15 = v14;
	v16 = and_r(v11, v15);
	v17 = lda_u64(a1, v16);
	v18 = lda_u64(a0, v16);
	v22 = orr_r(v9, and_r(v14, lt64(v17, v18)));
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	v27 = bsl_w(v24, v26, v25);
	v28 = lda_u64(v5, v23);
	v29 = lda_u64(v7, v24);
	v30 = bsl_w(v24, v29, v28);
	v31 = fla((cx.fp as u64).wrapping_add(4096), 16);
	{ let i = words2(iota(0)); stj_u64(v0, v27, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v0, v30, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(1024), 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `reach`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0749433bd1feba87(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words2(splat(v31 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `consolidate_enc_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i07533714743ba7f9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: R<4>;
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
	let mut v140: R<4>;
	let mut v142: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v54);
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
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i336bbff64355aa4c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v115 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i62afef9efb2db290(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v128 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i788ef6c257ab5062(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i58c09679b489bb41(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v115, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v95, 360);
			i9dd9994aebed632a(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_places_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i07643310f61a26c7(cx: Cx) {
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
	ib8e22a1f1b2ba970(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0800730fb7213410(cx: Cx) {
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
	i0f6fa7a0bfc79d1f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `rx_class`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0817025eac56f8f8(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v62: bool;
	'b3: {
		v3 = k;
		v14 = ceq_r(a1, splat(92u32 as u32));
		v15 = and_r(v3, v14);
		v16 = bic_r(v3, v14);
		v17 = any(&v15);
		if v17 {
			sta_u32(add64(a0, splat64(40u64 as u64)), v15, splat(10u32 as u32));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v23 = any(&v16);
	if v23 {
		'b8: {
			v26 = ceq_r(a1, splat(91u32 as u32));
			v27 = and_r(v16, v26);
			v28 = bic_r(v16, v26);
			v29 = any(&v27);
			if v29 {
				v32 = add64(a0, splat64(44u64 as u64));
				v33 = lda_u32(v32, v27);
				sta_u32(v32, v27, add_r(v33, splat(1u32 as u32)));
				sta_u32(add64(a0, splat64(40u64 as u64)), v27, splat(7u32 as u32));
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v40 = any(&v28);
		if v40 {
			'b13: {
				v43 = ceq_r(a1, splat(93u32 as u32));
				v44 = and_r(v28, v43);
				v45 = bic_r(v28, v43);
				v46 = any(&v44);
				if v46 {
					v49 = add64(a0, splat64(44u64 as u64));
					v50 = lda_u32(v49, v44);
					sta_u32(v49, v44, sub_r(v50, splat(1u32 as u32)));
					v53 = add64(a0, splat64(40u64 as u64));
					v54 = lda_u32(v49, v44);
					v56 = ceq_r(v54, splat(0u32 as u32));
					v57 = bic_r(v44, v56);
					sta_u32(v53, v44, bsl_r(v57, splat(9u32 as u32), splat(0u32 as u32)));
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v62 = any(&v45);
			if v62 {
				sta_u32(add64(a0, splat64(40u64 as u64)), v45, splat(9u32 as u32));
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
}

/// `ch_key_step`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i084a0f15b9e05a9e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	let mut v67: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: u32;
	'b4: {
		v3 = k;
		v14 = (l64(a0)[first(&v3) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i89d92ca629747574(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v26, v27, v28) = (v3, 0u32, v20);
			'l3: loop {
				v29 = any(&v26);
				if v29 {
					v31 = clt_r(splat(v27 as u32), a3);
					v34 = and_r(v31, cne_r(v28, splat(4294967295u32 as u32)));
					v35 = and_r(v26, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = add64(a0, splat64(180u64 as u64));
							v40 = lda_u32(v39, v35);
							v41 = ic222cab10c98ad23(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v35, a0, v40, v28);
							v42 = fla((cx.fp as u64).wrapping_add(22784), 80);
							v43 = (l64(a0)[first(&v35) & 7] as u64);
							v45 = eq64(a0, splat64(v43 as u64));
							v46 = bic_r(v35, v45);
							v47 = any(&v46);
							if v47 {
								i49d095a5ba5c9448(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v35, a0, v41);
								v51 = fla((cx.fp as u64).wrapping_add(34816), 80);
								cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(34816), &v35, 80);
								break 'b11;
							} else {
								i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v35, v43, v41);
								v55 = fla((cx.fp as u64).wrapping_add(34816), 80);
								cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(34816), &v35, 80);
								break 'b11;
							}
						}
						'b14: {
							v58 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v35, v42, v28, splat(2u32 as u32));
							v59 = lda_u32(v39, v35);
							v60 = ic222cab10c98ad23(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v35, a0, v59, v28);
							if v47 {
								i49d095a5ba5c9448(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v35, a0, v60);
								v63 = fla((cx.fp as u64).wrapping_add(34816), 80);
								cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(34816), &v35, 80);
								break 'b14;
							} else {
								i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v35, v43, v60);
								v67 = fla((cx.fp as u64).wrapping_add(34816), 80);
								cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(34816), &v35, 80);
								break 'b14;
							}
						}
						v70 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v35, v42, v28, splat(3u32 as u32));
						v71 = i89d92ca629747574(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v35, a0, a1, a2, splat(if false { u32::MAX } else { 0 }), v58, v70);
						v72 = bsl_r(v35, v71, v28);
						if v36 {
							v74 = v27.wrapping_add(1u32);
							(v26, v27, v28) = (v35, v74, v72);
							continue 'l3;
						} else {
							v24 = v72;
							break 'b4;
						}
					} else {
						v24 = v28;
						break 'b4;
					}
				} else {
					v24 = v28;
					break 'b4;
				}
			}
		} else {
			v22 = i52316576a9f0c3c1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `probe_may`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i08807985f57afedb(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v46: u32;
	let mut v50: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v36: R<2>;
	let mut v74: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v111: u32;
	let mut v114: i64;
	let mut v115: u32;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v126: R<4>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v147: u32;
	let mut v143: R<4>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v162: u32;
	let mut v137: R<4>;
	let mut v138: u32;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v139: i64;
	let mut v141: R<4>;
	let mut v153: u32;
	let mut v156: u32;
	v8 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v22 = false;
	v23 = i2e0dfde346bcda88(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
	v24 = add64(v23, splat64(432u64 as u64));
	v26 = lda_u32(add64(v24, splat64(24u64 as u64)), v8);
	(v28, v29, v30, v31) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(splat(v29 as u32), v26);
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v46 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v50 = lda_u32(add64(v24, splat64(((v46.wrapping_add(4u32) as u64)) as u64)), v41);
					v55 = lda_u64(add64(v23, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64)) as u64)), v41);
					v58 = lda_u32(add64(v24, splat64(((v46 as u64)) as u64)), v41);
					v60 = cne_r(and_r(v58, splat(16u32 as u32)), splat(0u32 as u32));
					v61 = v60;
					v62 = and_r(v41, v61);
					v63 = a0.wrapping_add(304u64);
					v64 = (((base_on(&v62, (v63 as u64)) as u64)) as *const u32).read_unaligned();
					v66 = and_r(v60, ceq_r(v50, splat(v64 as u32)));
					v68 = and_r(v66, ne64(v55, splat64(0u64 as u64)));
					(v71, v72, v73) = (v41, 0u32, v68);
					'l7: loop {
						'b12: {
							v74 = any(&v71);
							if v74 {
								v87 = and_r(clt_r(splat(v72 as u32), v50), v73);
								v88 = and_r(v71, v87);
								v89 = any(&v88);
								if v89 {
									v96 = lda_u8(add64(v24, splat64(((v46.wrapping_add(8u32).wrapping_add(v72) as u64)) as u64)), v88);
									v97 = v96;
									v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = bsl_r(v88, ceq_r(v97, splat(((((v99.wrapping_shr(((4u32.wrapping_mul(v72) as u64)) as u32) as u32)) & 15u32)) as u32)), v73);
									v107 = bic_r(v88, v30);
									v108 = any(&v107);
									if v108 {
										v111 = v72.wrapping_add(1u32);
										(v71, v72, v73) = (v107, v111, v106);
										continue 'l7;
									} else {
										v76 = v106;
										break 'b12;
									}
								} else {
									v76 = v73;
									break 'b12;
								}
							} else {
								v76 = v73;
								break 'b12;
							}
						}
						'b19: {
							v77 = bic_r(v41, v30);
							v79 = ceq_r(v76, R([vdupq_n_u32(0); 2]));
							v80 = and_r(v77, v79);
							v81 = bic_r(v77, v80);
							v82 = bic_r(v81, v30);
							v83 = any(&v82);
							if v83 {
								'b22: {
									v114 = i5f48dc9139334ae3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, 0u32);
									v115 = (((v63 as u64)) as *const u32).read_unaligned();
									if ((v115 > 1u32)) {
										'b27: {
											if v83 {
												v147 = (((v63 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v147)) {
													(v137, v138) = (splat64(2611923443488327891u64 as u64), 0u32);
													'l28: loop {
														v139 = i5f48dc9139334ae3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, v138);
														v141 = i91b827d0cb68223c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v137, ((v139 as u64)));
														if v83 {
															v153 = v138.wrapping_add(1u32);
															if v83 {
																v156 = (((v63 as u64)) as *const u32).read_unaligned();
																if ((v153 < v156)) {
																	(v137, v138) = (v141, v153);
																	continue 'l28;
																} else {
																	v143 = v141;
																	break 'b27;
																}
															} else {
																v143 = v141;
																break 'b27;
															}
														} else {
															v143 = v141;
															break 'b27;
														}
													}
												} else {
													v143 = splat64(2611923443488327891u64 as u64);
													break 'b27;
												}
											} else {
												v143 = splat64(2611923443488327891u64 as u64);
												break 'b27;
											}
										}
										v144 = i91b827d0cb68223c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v143, 24301u64);
										v145 = v144;
										v126 = v145;
										break 'b22;
									} else {
										v126 = splat64(v114 as u64);
										break 'b22;
									}
								}
								v127 = lo::<2, 4>(v55);
								v129 = ic847bfa09397d346(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v126);
								v130 = i232f02ab9cf2c50a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, v23, v127, v129);
								v132 = ceq_r(v130, splat(0u32 as u32));
								v133 = and_r(v82, v132);
								v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v31);
								v135 = orr_r(v30, v133);
								(v119, v120) = (v135, v134);
								break 'b19;
							} else {
								(v119, v120) = (v30, v31);
								break 'b19;
							}
						}
						v121 = bic_r(v41, v119);
						v122 = any(&v121);
						if v122 {
							v162 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31) = (v121, v162, v119, v120);
							continue 'l1;
						} else {
							(v34, v35) = (v119, v120);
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
		v36 = bic_r(v8, v34);
		return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
	}
}

/// `runs_net_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0898f7877309b695(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i6dad82be0bc55547(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `probe_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i089a05432c812403(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v23: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v46: u32;
	let mut v47: bool;
	let mut v51: u32;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v70: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v87: R<4>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v101: u32;
	let mut v102: R<4>;
	let mut v104: i64;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v163: u64;
	let mut v164: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v110: R<2>;
	let mut v113: u32;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: u32;
	let mut v191: R<2>;
	let mut v188: u32;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v127: u64;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v124: R<2>;
	let mut v192: u32;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: u32;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v211: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v373: u32;
	let mut v138: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v241: u32;
	let mut v242: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: u64;
	let mut v231: u32;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v239: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: u64;
	let mut v251: u32;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v150: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v357: u32;
	let mut v358: u32;
	let mut v262: u32;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v273: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: R<4>;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: bool;
	let mut v288: R<2>;
	let mut v293: u32;
	let mut v294: R<4>;
	let mut v296: i64;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v302: R<2>;
	let mut v305: u64;
	let mut v309: R<2>;
	let mut v315: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v318: R<2>;
	let mut v321: u32;
	let mut v323: u32;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v331: u64;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v342: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v349: u64;
	let mut v354: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v23 = 0u32;
	(v33, v34, v35) = (v2, v4, splat(v23 as u32));
	'l1: loop {
		(v37, v38, v39) = (v33, v34, v35);
		'l2: loop {
			'b7: {
				v40 = any(&v37);
				if v40 {
					'b8: {
						v46 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v47 = (v46 == 3u32);
						if v47 {
							v51 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
							v53 = bsl_r(v37, splat(if ((v51 != 0u32)) { u32::MAX } else { 0 }), splat(if v47 { u32::MAX } else { 0 }));
							v56 = v53;
							break 'b8;
						} else {
							v56 = splat(if v47 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v57 = v56;
					v58 = and_r(v37, v57);
					v59 = any(&v58);
					if v59 {
						'b25: {
							v61 = a0.wrapping_add(328u64);
							v62 = (((v61 as u64)) as *const u32).read_unaligned();
							v63 = v62.wrapping_sub(1u32);
							v64 = a0.wrapping_add(184u64);
							v66 = (((v64.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v67 = v66.wrapping_add(v63);
							v68 = (((v64 as u64)) as *const u64).read_unaligned();
							v70 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v76 = (((v68.wrapping_add(((v70.wrapping_add(((4u32.wrapping_mul(v63) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v61 as u64)) as *mut u32).write_unaligned(v76);
							v79 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v80 = i6b0a4edbaf0d2f35(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v58, a0, v64, v67, v79);
							v81 = cne_r(v80, splat((0i64 as i32) as u32));
							v82 = v81;
							v83 = bic_r(v58, v82);
							v84 = any(&v83);
							if v84 {
								'b29: {
									v87 = fla((cx.fp as u64).wrapping_add(1792), 80);
									cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), [(v64 as u64); 8], &v83, 80);
									v89 = a0.wrapping_add(352u64);
									v90 = (((v89 as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 4294967295u32);
									if v91 {
										v101 = (((v89 as u64)) as *const u32).read_unaligned();
										v102 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v83, v87, splat(v67 as u32), splat(v101 as u32));
										v104 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
										v106 = bsl_r(v83, ge64s(v102, splat64(v104 as u64)), splat(if v91 { u32::MAX } else { 0 }));
										v109 = v106;
										break 'b29;
									} else {
										v109 = splat(if v91 { u32::MAX } else { 0 });
										break 'b29;
									}
								}
								v110 = bsl_r(v83, v109, v81);
								v94 = v110;
								break 'b25;
							} else {
								v94 = v81;
								break 'b25;
							}
						}
						'b38: {
							v95 = v94;
							v96 = and_r(v58, v95);
							v97 = bic_r(v58, v96);
							v98 = bic_r(v97, v38);
							v99 = any(&v98);
							if v99 {
								'b46: {
									v113 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
									v115 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
									v116 = ibe9b53b0a1b20d81(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v98, a0, v113, v115, v64, v67);
									v117 = v116;
									v118 = and_r(v98, v117);
									v119 = any(&v118);
									if v119 {
										'b51: {
											v127 = (((v64.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
											if ((v127 != 0u64)) {
												{ let b = bits(&v118); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v127.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												break 'b51;
											} else {
												break 'b51;
											}
										}
										v141 = bsl_r(v118, splat(v67 as u32), v39);
										v142 = orr_r(v38, v118);
										(v131, v132) = (v142, v141);
										break 'b46;
									} else {
										(v131, v132) = (v38, v39);
										break 'b46;
									}
								}
								v133 = bic_r(v98, v96);
								v134 = bic_r(v133, v131);
								v135 = any(&v134);
								if v135 {
									v145 = (((v64.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v145 != 0u64)) {
										{ let b = bits(&v134); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v145.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v122, v123) = (v131, v132);
										break 'b38;
									} else {
										(v122, v123) = (v131, v132);
										break 'b38;
									}
								} else {
									(v122, v123) = (v131, v132);
									break 'b38;
								}
							} else {
								(v122, v123) = (v38, v39);
								break 'b38;
							}
						}
						v124 = bic_r(v58, v122);
						(v37, v38, v39) = (v124, v122, v123);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v42 = bic_r(v33, v38);
				v43 = any(&v42);
				if v43 {
					'b20: {
						if v43 {
							v172 = a0.wrapping_add(328u64);
							v173 = (((v172 as u64)) as *const u32).read_unaligned();
							v174 = a0.wrapping_add(332u64);
							v175 = (((v174 as u64)) as *const u32).read_unaligned();
							if ((v173 < v175)) {
								(v160, v161, v162) = (v42, v38, v39);
								'l26: loop {
									'b39: {
										v163 = a0.wrapping_add(320u64);
										v164 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v164 == 1u32)) {
											v182 = (((base_on(&v160, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v184 = (((base_on(&v160, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
											v185 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
											v186 = i248ea5166f7d88f5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v160, v182, 0u32, v184, v185);
											v191 = splat(v186 as u32);
											break 'b39;
										} else {
											v188 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v188 == 4u32)) {
												v211 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
												v213 = (((base_on(&v160, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
												v215 = (((base_on(&v160, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v220 = (((base_on(&v160, (v213.wrapping_add(((v215.wrapping_add(4u32.wrapping_mul(v211)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v191 = splat(v220 as u32);
												break 'b39;
											} else {
												v222 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v222 == 5u32)) {
													v225 = a0.wrapping_add(184u64);
													v227 = (((base_on(&v160, (v225.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
													v229 = (((base_on(&v160, (v225.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
													v231 = (((base_on(&v160, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
													v233 = v229.wrapping_add(((v231 as u64)));
													v234 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
													v235 = i355785b6bf90e24d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v160, v233, v234);
													v237 = add_r(splat(v227 as u32), (lo::<2, 4>(v235)));
													v191 = v237;
													break 'b39;
												} else {
													v239 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
													v191 = splat(v239 as u32);
													break 'b39;
												}
											}
										}
									}
									'b56: {
										v192 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v160) { (((v172 as u64)) as *mut u32).write_unaligned(v192.wrapping_add(1u32)); }
										v195 = a0.wrapping_add(184u64);
										v197 = (((base_on(&v160, (v195.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v198 = clt_r(v191, splat(v197 as u32));
										v199 = v198;
										v200 = bic_r(v160, v199);
										v202 = (((base_on(&v200, (v195.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										v205 = orr_r(v198, cge_r(v191, splat(v202 as u32)));
										v206 = and_r(v160, v205);
										v207 = bic_r(v160, v206);
										v208 = bic_r(v207, v161);
										v209 = any(&v208);
										if v209 {
											'b59: {
												v241 = (((v163 as u64)) as *const u32).read_unaligned();
												v242 = (v241 == 0u32);
												if v242 {
													v251 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
													v252 = iea60b4c7c6aa5638(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v208, a0, v195, v191, v251);
													v254 = bsl_r(v208, cne_r(v252, splat((0i64 as i32) as u32)), splat(if v242 { u32::MAX } else { 0 }));
													v257 = v254;
													break 'b59;
												} else {
													v257 = splat(if v242 { u32::MAX } else { 0 });
													break 'b59;
												}
											}
											'b66: {
												v258 = v257;
												v259 = and_r(v208, v258);
												v260 = any(&v259);
												if v260 {
													v262 = (((v174 as u64)) as *const u32).read_unaligned();
													(((v172 as u64)) as *mut u32).write_unaligned(v262);
													v264 = orr_r(v206, v259);
													v267 = v264;
													break 'b66;
												} else {
													v267 = v206;
													break 'b66;
												}
											}
											v268 = bic_r(v208, v267);
											v269 = bic_r(v268, v161);
											v270 = any(&v269);
											if v270 {
												'b73: {
													v273 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v274 = iea60b4c7c6aa5638(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v269, a0, v195, v191, v273);
													v275 = cne_r(v274, splat((0i64 as i32) as u32));
													v276 = v275;
													v277 = bic_r(v269, v276);
													v278 = any(&v277);
													if v278 {
														'b74: {
															v281 = fla((cx.fp as u64).wrapping_add(1792), 80);
															cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), [(v195 as u64); 8], &v277, 80);
															v283 = a0.wrapping_add(352u64);
															v284 = (((v283 as u64)) as *const u32).read_unaligned();
															v285 = (v284 != 4294967295u32);
															if v285 {
																v293 = (((v283 as u64)) as *const u32).read_unaligned();
																v294 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v277, v281, v191, splat(v293 as u32));
																v296 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																v298 = bsl_r(v277, ge64s(v294, splat64(v296 as u64)), splat(if v285 { u32::MAX } else { 0 }));
																v301 = v298;
																break 'b74;
															} else {
																v301 = splat(if v285 { u32::MAX } else { 0 });
																break 'b74;
															}
														}
														v302 = bsl_r(v277, v301, v275);
														v288 = v302;
														break 'b73;
													} else {
														v288 = v275;
														break 'b73;
													}
												}
												'b79: {
													v289 = v288;
													v290 = and_r(v269, v289);
													v291 = any(&v290);
													if v291 {
														'b80: {
															v305 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
															if ((v305 != 0u64)) {
																{ let b = bits(&v290); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v305.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																break 'b80;
															} else {
																break 'b80;
															}
														}
														v318 = orr_r(v267, v290);
														v309 = v318;
														break 'b79;
													} else {
														v309 = v267;
														break 'b79;
													}
												}
												v310 = bic_r(v269, v309);
												v311 = bic_r(v310, v161);
												v312 = any(&v311);
												if v312 {
													'b87: {
														v321 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
														v323 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
														v324 = i9b2abf8b3d2e65df(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v311, a0, v321, v323, v195, v191);
														v325 = v324;
														v326 = and_r(v311, v325);
														v327 = any(&v326);
														if v327 {
															'b88: {
																v331 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																if ((v331 != 0u64)) {
																	{ let b = bits(&v326); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v331.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																	break 'b88;
																} else {
																	break 'b88;
																}
															}
															v345 = bsl_r(v326, v191, v162);
															v346 = orr_r(v161, v326);
															(v335, v336) = (v346, v345);
															break 'b87;
														} else {
															(v335, v336) = (v161, v162);
															break 'b87;
														}
													}
													v337 = bic_r(v311, v309);
													v338 = bic_r(v337, v335);
													v339 = any(&v338);
													if v339 {
														v349 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
														if ((v349 != 0u64)) {
															{ let b = bits(&v338); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v349.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															(v245, v246) = (v335, v336);
															break 'b56;
														} else {
															(v245, v246) = (v335, v336);
															break 'b56;
														}
													} else {
														(v245, v246) = (v335, v336);
														break 'b56;
													}
												} else {
													(v245, v246) = (v161, v162);
													break 'b56;
												}
											} else {
												(v245, v246) = (v161, v162);
												break 'b56;
											}
										} else {
											(v245, v246) = (v161, v162);
											break 'b56;
										}
									}
									v247 = bic_r(v160, v245);
									v248 = any(&v247);
									if v248 {
										v357 = (((v172 as u64)) as *const u32).read_unaligned();
										v358 = (((v174 as u64)) as *const u32).read_unaligned();
										if ((v357 < v358)) {
											(v160, v161, v162) = (v247, v245, v246);
											continue 'l26;
										} else {
											(v167, v168) = (v245, v246);
											break 'b20;
										}
									} else {
										(v167, v168) = (v245, v246);
										break 'b20;
									}
								}
							} else {
								(v167, v168) = (v38, v39);
								break 'b20;
							}
						} else {
							(v167, v168) = (v38, v39);
							break 'b20;
						}
					}
					v169 = bic_r(v42, v167);
					v170 = any(&v169);
					if v170 {
						v364 = a0.wrapping_add(316u64);
						v365 = (((v364 as u64)) as *const u32).read_unaligned();
						if ((v365 == 4294967295u32)) {
							v369 = bsl_r(v169, splat(4294967295u32 as u32), v168);
							v370 = orr_r(v167, v169);
							(v155, v156) = (v370, v369);
							break 'b15;
						} else {
							if v170 {
								v373 = (((v364 as u64)) as *const u32).read_unaligned();
								i9022232ffd33f1c5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v169, a0, v373);
								(v155, v156) = (v167, v168);
								break 'b15;
							} else {
								(v155, v156) = (v167, v168);
								break 'b15;
							}
						}
					} else {
						(v155, v156) = (v167, v168);
						break 'b15;
					}
				} else {
					(v155, v156) = (v38, v39);
					break 'b15;
				}
			}
			v157 = bic_r(v33, v155);
			v158 = any(&v157);
			if v158 {
				(v33, v34, v35) = (v157, v155, v156);
				continue 'l1;
			} else {
				return v156;
			}
		}
	}
}

/// `scan_marked`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i08c6079d099f84e1(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-1))))));
			v23 = and_r(v19, splat(1));
			v25 = add_r(v22, mul_r(splat(4u32 as u32), v23));
			v28 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v25), 1);
			v30 = ceq_r(v23, splat(1u32 as u32));
			v31 = bic_r(v16, v30);
			v32 = ceq_r(v28, splat(4294967295u32 as u32));
			v33 = and_r(v32, splat(1));
			v39 = bsl_r(v16, cne_r(bsl_r(v31, and_r(orr_r(v32, ceq_r(v28, splat(4294967294u32 as u32))), splat(1)), v33), R([vdupq_n_u32(0); 2])), splat(if true { u32::MAX } else { 0 }));
			v42 = v39;
			break 'b3;
		} else {
			v42 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v42;
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i08c8c828385d3947(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v24: u32;
	'b3: {
		v1 = k;
		v9 = i67ecdfcd13dda8ae(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
		v11 = (v9.wrapping_shr(32u64 as u32) as u32);
		v13 = ife885773e567569c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, v11, ((v9 as u32)), 0u32, 1u32, a3);
		if ((v13 < 1u32)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	'b6: {
		if ((v18 > 1u32)) {
			v21 = a3.wrapping_add(1u32);
			v24 = v21;
			break 'b6;
		} else {
			v24 = 4294967295u32;
			break 'b6;
		}
	}
	return v24;
}

/// `ch_rules`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i08ce4d804c7311a0(cx: Cx, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: bool;
	let mut v13: u32;
	let mut v11: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v21: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = (v7 == 18446744073709551615u64);
		if v8 {
			v13 = 4294967295u32;
			break 'b3;
		} else {
			v11 = (v7 as u32);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		if ((v13 == 4294967295u32)) {
			v18 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v8 {
					v23 = 4294967295u32;
					break 'b9;
				} else {
					v21 = (v7 as u32);
					v23 = v21;
					break 'b9;
				}
			}
			if ((v23 == 4294967295u32)) {
				v18 = 0u32;
				break 'b6;
			} else {
				v27 = (cx.fp as u64).wrapping_add(14592);
				id03d3309401b762c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v23);
				v29 = (cx.fp as u64).wrapping_add(26624);
				core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
				v32 = (((v27.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v18 = v32;
				break 'b6;
			}
		}
	}
	return v18;
}

/// `room_of_room_of_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i08f37db36925f9d5(cx: Cx) {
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
	i38c506e7981c30e5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_passes_again_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i09957fecf69c4b33(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<2>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v109: R<2>;
	let mut v104: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7680);
	v51 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v71, a3, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = i4354a10103f07dcb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = i4bebeed1b4ddcec2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v71, a3, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
									continue 'l8;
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
			} else {
				break 'b7;
			}
		}
		if v60 {
			i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_port`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i09ad353b7adaf2eb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v24: u32;
	let mut v26: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v15 = ibfd476afebdd83fc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v26 = (((v24 as i32)) < (0i64 as i32));
		if v26 {
			v28 = idc8d6ad98fff6c23(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4);
			v29 = (v28 == 4294967295u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v26;
			break 'b3;
		}
	}
	'b6: {
		if v32 {
			v36 = 2147483648u32;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	return ((v15 | v36));
}

/// `po_joins`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i09d68b08eabee4f9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v16: i64;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: u32;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: u32;
	let mut v49: R<2>;
	let mut v52: R<2>;
	'b3: {
		v3 = k;
		v12 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v16 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v17 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = i52316576a9f0c3c1(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, a0, splat64(v14 as u64), splat64(v16 as u64), a2);
		v19 = i9bea87cd6bbac53e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v3, a0, v12, v18);
		v20 = fla((cx.fp as u64).wrapping_add(26368), 80);
		i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v3, a0, v19);
		v22 = fla((cx.fp as u64).wrapping_add(38400), 80);
		cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(38400), &v3, 80);
		v24 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v3, v20, v18, splat(4u32 as u32));
		v26 = (((v17.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v28 = ne64(v24, splat64(((v26 as i64)) as u64));
		v29 = v28;
		v30 = and_r(v3, v29);
		v31 = any(&v30);
		if v31 {
			v34 = (((v17.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v37 = bsl_r(v30, ne64(v24, splat64(((v34 as i64)) as u64)), v28);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v28;
			break 'b3;
		}
	}
	'b6: {
		v41 = v40;
		v42 = and_r(v3, v41);
		v43 = any(&v42);
		if v43 {
			v46 = (((v17.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v49 = bsl_r(v42, ne64(v24, splat64(((v46 as i64)) as u64)), v40);
			v52 = v49;
			break 'b6;
		} else {
			v52 = v40;
			break 'b6;
		}
	}
	return v52;
}

/// `enc_resid`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i09ebc876f5ea7545(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	v1 = k;
	v10 = a1;
	v11 = sar64(a1, ((63i64 as i64) as u32) % 64);
	v12 = fla((cx.fp as u64).wrapping_add(6144), 16);
	v13 = add64(v12, splat64(0u64 as u64));
	{ let i = words2(iota(0)); stj_u64(v1, v10, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v15 = add64(v12, splat64(8u64 as u64));
	{ let i = words2(iota(0)); stj_u64(v1, v11, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	v20 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 16);
	v22 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 16);
	v23 = fla((cx.fp as u64).wrapping_add(2560), 16);
	i977adc0237cea4f7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a2, a3);
	v25 = fla((cx.fp as u64).wrapping_add(6656), 16);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	v28 = ld_u64(((cx.fp as u64).wrapping_add(2560).wrapping_add(0u64)) as *const u8, iota(0), 16);
	v30 = ld_u64(((cx.fp as u64).wrapping_add(2560).wrapping_add(8u64)) as *const u8, iota(0), 16);
	v31 = fla((cx.fp as u64).wrapping_add(3072), 16);
	v32 = add64(v20, v28);
	{ let i = words2(iota(0)); stj_u64(v1, v32, |j| (((cx.fp as u64).wrapping_add(3072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(3080), 16);
	v35 = v22;
	v37 = add64(v35, v30);
	v39 = lt64(v32, v20);
	v40 = bic_r(v1, v39);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v37, cat_w(bsl_r(v40, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))), |j| (((cx.fp as u64).wrapping_add(3080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v46 = a0;
	v47 = sar64(a0, ((63i64 as i64) as u32) % 64);
	{ let i = words2(iota(0)); stj_u64(v1, v46, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v1, v47, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v50 = fla((cx.fp as u64).wrapping_add(4096), 16);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	v52 = fla((cx.fp as u64).wrapping_add(5120), 16);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v1, 16);
	v54 = fla((cx.fp as u64).wrapping_add(5632), 16);
	cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(3072), &v1, 16);
	v56 = ld_u64(((cx.fp as u64).wrapping_add(5120)) as *const u8, iota(0), 16);
	v57 = ld_u64(((cx.fp as u64).wrapping_add(5632)) as *const u8, iota(0), 16);
	v58 = sub64(v56, v57);
	v59 = fla((cx.fp as u64).wrapping_add(5128), 16);
	v60 = ld_u64(((cx.fp as u64).wrapping_add(5128)) as *const u8, iota(0), 16);
	v61 = v60;
	v62 = fla((cx.fp as u64).wrapping_add(5640), 16);
	v63 = ld_u64(((cx.fp as u64).wrapping_add(5640)) as *const u8, iota(0), 16);
	v65 = sub64(v61, v63);
	v66 = ld_u64(((cx.fp as u64).wrapping_add(5120)) as *const u8, iota(0), 16);
	v67 = ld_u64(((cx.fp as u64).wrapping_add(5632)) as *const u8, iota(0), 16);
	v69 = lt64(v66, v67);
	v70 = bic_r(v1, v69);
	v74 = sub64(v65, cat_w(bsl_r(v70, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
	v75 = fla((cx.fp as u64).wrapping_add(6656), 16);
	{ let i = words2(iota(0)); stj_u64(v1, v58, |j| (((cx.fp as u64).wrapping_add(6656).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v1, v74, |j| (((cx.fp as u64).wrapping_add(6656).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v80 = fla((cx.fp as u64).wrapping_add(3584), 16);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	v82 = fla((cx.fp as u64).wrapping_add(4608), 16);
	cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(3584), &v1, 16);
	return ;
}

/// `wave_filter_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0a08a3f5b3be42f8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v66 = iffbaf2d70bffb8ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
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
								v142 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `house_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0a63393536973866(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v117: R<2>;
	let mut v122: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v145: R<2>;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v146: R<2>;
	let mut v149: u32;
	let mut v150: u64;
	let mut v154: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v281: u32;
	let mut v282: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v291: u32;
	let mut v292: u64;
	let mut v294: u64;
	v36 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v94 = (((v88.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v95 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v95 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v99 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v95);
			v103 = a1.wrapping_add((((v95.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v106 = a2.wrapping_add(((v95.wrapping_mul(v85) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = a4.wrapping_add(v112);
			v114 = a5.wrapping_add(v112);
			v117 = add_r(splat(a27.wrapping_sub(v99).wrapping_mul(8u32) as u32), a28);
			v122 = (((v113.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v123 = cge_r(v117, splat(v122 as u32));
			v124 = v123;
			v125 = bic_r(v36, v124);
			v126 = any(&v125);
			if v126 {
				'b8: {
					v129 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v130 = (v129 != 0u32);
					if v130 {
						v145 = splat(if v130 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v141 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v143 = bsl_r(v125, splat(if ((v141 != 0u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
						v145 = v143;
						break 'b8;
					}
				}
				v146 = bsl_r(v125, v145, v123);
				v133 = v146;
				break 'b7;
			} else {
				v133 = v123;
				break 'b7;
			}
		}
		v134 = v133;
		v135 = and_r(v36, v134);
		v136 = bic_r(v36, v135);
		v137 = any(&v136);
		if v137 {
			v149 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v150 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v149);
			i14230462c45086cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v150, v106.wrapping_add(16u64), 16u32);
			v154 = (((v106.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
			if ((((v154.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v160 = v103.wrapping_add(8u64);
				v161 = (((v160 as u64)) as *const u32).read_unaligned();
				v162 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v161);
				(((v162.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
				v165 = (((v160 as u64)) as *const u32).read_unaligned();
				v166 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v165);
				(((v166.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
				v169 = (((v160 as u64)) as *const u32).read_unaligned();
				v170 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v169);
				(((v170.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v173 = (((v160 as u64)) as *const u32).read_unaligned();
				v174 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v173);
				(((v174.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v177 = (((v160 as u64)) as *const u32).read_unaligned();
				v178 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v177);
				(((v178.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v181 = (((v160 as u64)) as *const u32).read_unaligned();
				v182 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v181);
				(((v182.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v185 = (((v160 as u64)) as *const u32).read_unaligned();
				v186 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v185);
				(((v186.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v189 = (((v160 as u64)) as *const u32).read_unaligned();
				v190 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v189);
				(((v190.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v193 = (((v160 as u64)) as *const u32).read_unaligned();
				v194 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v193);
				(((v194.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
				v197 = (((v160 as u64)) as *const u32).read_unaligned();
				v198 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v197);
				(((v198.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
				v201 = (((v160 as u64)) as *const u32).read_unaligned();
				v202 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v201);
				(((v202.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v205 = (((v160 as u64)) as *const u32).read_unaligned();
				v206 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v205);
				(((v206.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v209 = (((v160 as u64)) as *const u32).read_unaligned();
				v210 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v209);
				(((v210.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v213 = (((v160 as u64)) as *const u32).read_unaligned();
				v214 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v213);
				(((v214.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
				v217 = (((v160 as u64)) as *const u32).read_unaligned();
				v218 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v217);
				(((v218.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v221 = (((v160 as u64)) as *const u32).read_unaligned();
				v222 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v221);
				(((v222.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v225 = (((v160 as u64)) as *const u32).read_unaligned();
				v226 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v225);
				(((v226.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v229 = (((v160 as u64)) as *const u32).read_unaligned();
				v230 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v229);
				(((v230.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v233 = (((v160 as u64)) as *const u32).read_unaligned();
				v234 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v233);
				(((v234.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v237 = (((v160 as u64)) as *const u32).read_unaligned();
				v238 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v237);
				(((v238.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v241 = (((v160 as u64)) as *const u32).read_unaligned();
				v242 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v241);
				(((v242.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v245 = (((v160 as u64)) as *const u32).read_unaligned();
				v246 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v245);
				(((v246.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v249 = (((v160 as u64)) as *const u32).read_unaligned();
				v250 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v249);
				(((v250.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v253 = (((v160 as u64)) as *const u32).read_unaligned();
				v254 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v253);
				(((v254.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v257 = (((v160 as u64)) as *const u32).read_unaligned();
				v258 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v257);
				(((v258.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v261 = (((v160 as u64)) as *const u32).read_unaligned();
				v262 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v261);
				(((v262.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v265 = (((v160 as u64)) as *const u32).read_unaligned();
				v266 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v265);
				(((v266.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v269 = (((v160 as u64)) as *const u32).read_unaligned();
				v270 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v269);
				(((v270.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v273 = (((v160 as u64)) as *const u32).read_unaligned();
				v274 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v273);
				(((v274.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v277 = (((v160 as u64)) as *const u32).read_unaligned();
				v278 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v277);
				(((v278.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v281 = (((v160 as u64)) as *const u32).read_unaligned();
				v282 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v281);
				(((v282.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v285 = (((v160 as u64)) as *const u32).read_unaligned();
				v286 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v285);
				(((v286.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v289 = (((v160 as u64)) as *const u32).read_unaligned();
				v290 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v87, v289);
				v291 = (((v160 as u64)) as *const u32).read_unaligned();
				v292 = if694d059b2089661(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v94, v291);
				v294 = (((v292.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i3ed13dee814a1426(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v290, v294);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_px_first`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0a6f95284ebe3bbe(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v21: u32;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v53: bool;
	let mut v56: bool;
	let mut v59: bool;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v45: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v91: u32;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: u32;
	let mut v74: bool;
	let mut v77: bool;
	let mut v80: bool;
	let mut v86: bool;
	let mut v84: bool;
	let mut v87: bool;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		if ((0u32 <= a3)) {
			(v18, v19, v20) = (0u32, v11, v15);
			'l3: loop {
				'b9: {
					v21 = i33c918189377e581(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v3, a0, v18);
					v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as *const u32).read_unaligned();
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v33 = (1u32 < v32);
					if v33 {
						v53 = (v18 < a3);
						if v53 {
							v56 = v53;
							break 'b9;
						} else {
							v59 = (1u32 < a4);
							v56 = v59;
							break 'b9;
						}
					} else {
						v56 = v33;
						break 'b9;
					}
				}
				'b13: {
					if v56 {
						(v42, v43, v44) = (1u32, v19, v20);
						'l12: loop {
							'b18: {
								v45 = i6c27d70ffd39e9d8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v3, a0, a1, a2, v18, v42);
								if ((v45 == a5)) {
									v63 = orr_r(v43, v3);
									(v66, v67) = (v63, false);
									break 'b18;
								} else {
									(v66, v67) = (v43, v44);
									break 'b18;
								}
							}
							v68 = bic_r(v3, v66);
							v69 = any(&v68);
							if v69 {
								v71 = v42.wrapping_add(1u32);
								if v69 {
									'b31: {
										v74 = (v71 < v32);
										if v74 {
											'b32: {
												v77 = (v18 < a3);
												if v77 {
													v86 = v77;
													break 'b32;
												} else {
													v84 = if any(&v68) { ((v71 < a4)) } else { v77 };
													v86 = v84;
													break 'b32;
												}
											}
											v87 = if any(&v68) { v86 } else { v74 };
											v80 = v87;
											break 'b31;
										} else {
											v80 = v74;
											break 'b31;
										}
									}
									if v80 {
										(v42, v43, v44) = (v71, v66, v67);
										continue 'l12;
									} else {
										(v48, v49) = (v66, v67);
										break 'b13;
									}
								} else {
									(v48, v49) = (v66, v67);
									break 'b13;
								}
							} else {
								(v48, v49) = (v66, v67);
								break 'b13;
							}
						}
					} else {
						(v48, v49) = (v19, v20);
						break 'b13;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = any(&v50);
				if v51 {
					v91 = v18.wrapping_add(1u32);
					if v51 {
						if ((v91 <= a3)) {
							(v18, v19, v20) = (v91, v48, v49);
							continue 'l3;
						} else {
							(v35, v36) = (v48, v49);
							break 'b4;
						}
					} else {
						(v35, v36) = (v48, v49);
						break 'b4;
					}
				} else {
					(v35, v36) = (v48, v49);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v11, v15);
			break 'b4;
		}
	}
	v37 = bic_r(v3, v35);
	return (if any(&v37) { true } else { v36 });
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0af478d92ed4840e(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let v = words2(v4); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let v = words2(v12); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0b427ca5b9943a93(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: u64;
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
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = iffbaf2d70bffb8ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
			if v53 {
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
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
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
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0b560a38c3ca162b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v14 = i728bffab8a70fecb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = i8eeb048c7fa63875(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<2, 4>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i865e468ad7d39176(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<2, 4>(v29);
			v31 = sub_r(v17, splat(v22 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v40 = bsl_r(v26, add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v36 as u32))), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `probe_none`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0b9e7e8dfc0fa9ca(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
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
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 368);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 368), l64(a0), &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6196), 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6200), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6204), 368);
	{ let i = words2(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6192), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6208), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6212), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6216), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6220), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6224), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6228), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6240), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6248), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6064), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6184), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6188), 368);
	{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6152), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(6160), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(6168), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(6176), 368);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(17920), 368);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(5888), &v3, 368);
	return ;
}

/// `text_same`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0bafe3a88d725723(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(1536), 40);
	v11 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v13 = fla((cx.fp as u64).wrapping_add(8472), 40);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
	{ let i = words2(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(8476), 40);
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(8480), 40);
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(8484), 40);
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(9728), 40);
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v25 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(2816), &v1, 40);
	v28 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v31 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
	{ let i = words2(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v37 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v1, 40);
	(v41, v42, v43) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v44 = i64b5173eea5317cb(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v10);
		v45 = i64b5173eea5317cb(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v28);
		v47 = cne_r(v44, v45);
		v48 = and_r(v41, v47);
		v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v42);
		v50 = orr_r(v43, v48);
		v51 = bic_r(v41, v50);
		v53 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v44.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v54 = and_r(v51, v53);
		v56 = bsl_r(v54, ceq_r(v44, splat((-1i64 as i32) as u32)), v49);
		v57 = orr_r(v50, v54);
		v58 = bic_r(v41, v57);
		v59 = any(&v58);
		if v59 {
			(v41, v42, v43) = (v58, v56, v57);
			continue 'l1;
		} else {
			return v56;
		}
	}
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0bb109cbda759b2c(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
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
			v46 = ic5483408025c602e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `sk_clear_form`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0bb1e846d3b1d612(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: u32) {
	let mut v1: R<2>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v44: u64;
	let mut v58: bool;
	let mut v51: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: u64;
	let mut v73: R<2>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let (v, ix, km): (R<2>, R<2>, R<2>) = (splat(0u32 as u32), v35, v40); for r in 0..2 { scatter_u32((0u64.wrapping_add((v44 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						if v41 {
							v51 = add_r(v35, splat(a5 as u32));
							(v34, v35) = (v40, v51);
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
	if ((v27 == 3u32)) {
		(v56, v57) = (v1, a4);
		'l14: loop {
			v58 = any(&v56);
			if v58 {
				v61 = clt_r(v57, splat(8192u32 as u32));
				v62 = and_r(v56, v61);
				v63 = any(&v62);
				if v63 {
					v66 = a0.wrapping_add(51536u64);
					{ let (v, ix, km): (R<2>, R<2>, R<2>) = (splat(0u32 as u32), v57, v62); for r in 0..2 { scatter_u32((0u64.wrapping_add((v66 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					if v63 {
						v73 = add_r(v57, splat(a5 as u32));
						(v56, v57) = (v62, v73);
						continue 'l14;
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

