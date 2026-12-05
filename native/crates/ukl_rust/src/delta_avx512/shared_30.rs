//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b4fbbde7ed4a4ad(cx: Cx) {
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
	i60dc4936bf1c9c86(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ord_a1`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bd63e72786303f6(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v18: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v42: R<2>;
	v2 = k;
	v11 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
	(v13, v14, v15) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v32 = lt64(v14, cat_w(v11, R([vdupq_n_u32(0); 1])));
				v33 = and_r(v13, v32);
				v34 = any(&v33);
				if v34 {
					v38 = bsl_r(v33, add_r(v15, splat(1u32 as u32)), v15);
					if v34 {
						v42 = bsl_w(v33, mul64(v14, splat64(16u64 as u64)), v14);
						(v13, v14, v15) = (v33, v42, v38);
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

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7be085742c49610a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v54 as u32)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(v22.wrapping_add(((v28 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(v36.wrapping_add(((v42 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(v56 as u64), |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i253c10dbddb747fa(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, splat64(v48 as u64), add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `order_rank_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bedd14543d4b909(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(7424), 144);
	v7 = fla((cx.fp as u64).wrapping_add(12032), 144);
	i883b7a044578fc2e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v9 = fla((cx.fp as u64).wrapping_add(31744), 144);
	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(31744), &v0, 144);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(12032), &v0, 144);
	v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
	v15 = fla((cx.fp as u64).wrapping_add(7560), 144);
	v16 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v17 = v16;
	v18 = bic_r(v0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7532), 144);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7532)) as *const u8, iota(0), 144);
	return bsl_r(v18, v20, splat(0u32 as u32));
}

/// `wave_filter_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7bf6747126f6ac93(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: R<1>;
	let mut v164: u32;
	let mut v168: R<1>;
	let mut v170: R<2>;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v10, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v10, v103);
		v105 = bic_r(v10, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = iad7a998fc798ab4d(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v119, v125, v122, v86, v126, 5u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = (cx.fp as u64).wrapping_add(22272);
				i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, v139, v142, 8u32, v144, v146);
				v149 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 48);
				core::ptr::copy((v147 as u64) as *const u8, (v136 as u64) as *mut u8, 48);
				v153 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v153);
				v156 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v157 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v156);
				v158 = (((v123 as u64)) as *const u32).read_unaligned();
				v159 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v158);
				v160 = (((v137 as u64)) as *const u32).read_unaligned();
				v161 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v160);
				v162 = ib676c76ff9258939(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v119, v154, v157, v159, v161, v136, v122, v86, v127, 5u32, 0u64, 0u32);
				v164 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v168 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v164 as u32), v86), splat(3u32 as u32))));
				v170 = add64(splat64(v122 as u64), cat_w(v168, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v168); stj_u32(v132, orr_r(splat(1342177280u32 as u32), v162), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_item_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c1f0b1b1f699471(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v18: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v44: u32;
	let mut v49: R<1>;
	let mut v57: u32;
	let mut v62: bool;
	let mut v63: R<1>;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v78: bool;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: u32;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v23 = (((a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v28.wrapping_add(48u32);
		v33 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v33)) {
			(v36, v37, v38, v39, v40) = (v3, v29, v18, v14, 0u32);
			'l3: loop {
				'b10: {
					'b9: {
						v44 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
						if ((v44 == a3)) {
							v57 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((((v57 & 255u32)) == 255u32)) {
								v62 = if any(&v36) { true } else { v38 };
								v63 = orr_r(v39, v36);
								(v76, v77, v78) = (v63, v37, v62);
								break 'b10;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v69 = (((base_on(&v36, (a0.wrapping_add(((v37.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v74 = if any(&v36) { v37.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v69)))) } else { v37 };
					(v76, v77, v78) = (v39, v74, v38);
					break 'b10;
				}
				v79 = bic_r(v36, v76);
				v80 = any(&v79);
				if v80 {
					v83 = if any(&v79) { v40.wrapping_add(1u32) } else { v40 };
					if v80 {
						if ((v83 < v33)) {
							(v36, v37, v38, v39, v40) = (v79, v77, v78, v76, v83);
							continue 'l3;
						} else {
							(v47, v48) = (v76, v78);
							break 'b4;
						}
					} else {
						(v47, v48) = (v76, v78);
						break 'b4;
					}
				} else {
					(v47, v48) = (v76, v78);
					break 'b4;
				}
			}
		} else {
			(v47, v48) = (v14, v18);
			break 'b4;
		}
	}
	v49 = bic_r(v3, v47);
	return (if any(&v49) { false } else { v48 });
}

/// `ukl_blocks`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c92ec3b3189555e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<1>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	v0 = k;
	v22 = (cx.fp as u64).wrapping_add(5376);
	(((v22 as u64)) as *mut u64).write_unaligned(a0);
	v24 = (cx.fp as u64).wrapping_add(5384);
	(((v24 as u64)) as *mut u64).write_unaligned(a1);
	v26 = (cx.fp as u64).wrapping_add(5392);
	(((v26 as u64)) as *mut u64).write_unaligned(a2);
	v28 = (cx.fp as u64).wrapping_add(5400);
	(((v28 as u64)) as *mut u64).write_unaligned(a3);
	v30 = (cx.fp as u64).wrapping_add(5408);
	(((v30 as u64)) as *mut u64).write_unaligned(a4);
	v32 = (cx.fp as u64).wrapping_add(5416);
	(((v32 as u64)) as *mut u64).write_unaligned(a5);
	v34 = (cx.fp as u64).wrapping_add(5424);
	(((v34 as u64)) as *mut u64).write_unaligned(a6);
	v36 = (cx.fp as u64).wrapping_add(5432);
	(((v36 as u64)) as *mut u64).write_unaligned(a7);
	v38 = (cx.fp as u64).wrapping_add(5440);
	(((v38 as u64)) as *mut u64).write_unaligned(a8);
	v40 = (cx.fp as u64).wrapping_add(5448);
	(((v40 as u64)) as *mut u64).write_unaligned(a9);
	v42 = (cx.fp as u64).wrapping_add(5456);
	(((v42 as u64)) as *mut u64).write_unaligned(a10);
	v44 = (cx.fp as u64).wrapping_add(5464);
	(((v44 as u64)) as *mut u64).write_unaligned(a11);
	v46 = (cx.fp as u64).wrapping_add(5472);
	(((v46 as u64)) as *mut u64).write_unaligned(a12);
	v48 = (cx.fp as u64).wrapping_add(5480);
	(((v48 as u64)) as *mut u64).write_unaligned(a13);
	v50 = (cx.fp as u64).wrapping_add(5488);
	(((v50 as u64)) as *mut u64).write_unaligned(a14);
	v52 = (cx.fp as u64).wrapping_add(5496);
	(((v52 as u64)) as *mut u64).write_unaligned(a15);
	v54 = (cx.fp as u64).wrapping_add(5504);
	(((v54 as u64)) as *mut u64).write_unaligned(a16);
	v56 = (cx.fp as u64).wrapping_add(5512);
	(((v56 as u64)) as *mut u64).write_unaligned(a17);
	v58 = (cx.fp as u64).wrapping_add(5520);
	(((v58 as u64)) as *mut u64).write_unaligned(a18);
	v60 = (cx.fp as u64).wrapping_add(5528);
	(((v60 as u64)) as *mut u64).write_unaligned(a19);
	v62 = (cx.fp as u64).wrapping_add(5536);
	(((v62 as u64)) as *mut u64).write_unaligned(a20);
	v64 = (cx.fp as u64).wrapping_add(10752);
	core::ptr::copy((v22 as u64) as *const u8, (v64 as u64) as *mut u8, 168);
	return ;
}

/// `consolidate_pscan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ca2c84c19759070(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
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
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	v2 = k;
	v9 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v10 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
	v12 = fla((cx.fp as u64).wrapping_add(45056), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(45056), &v2, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
	v15 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v16 = a1.wrapping_add(4u64);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v21 = fla((cx.fp as u64).wrapping_add(22784), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v18, v20);
	v23 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(28672), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
	v26 = (((v16 as u64)) as *const u32).read_unaligned();
	v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(25600), 64);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v30 = ld_u64(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 64);
	v32 = lda_u32(add64(v30, splat64(8u64 as u64)), v2);
	v34 = cne_r(v32, splat(0u32 as u32));
	v35 = bic_r(v2, v34);
	return bsl_r(v35, splat(1u32 as u32), splat(0u32 as u32));
}

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7caa12d1a3f24fa3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v26 = and_r(v23, splat(((!a3.wrapping_sub(1u32))) as u32));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cbb4be297811059(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v15: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11, v12) = (v0, a1, splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v13 = any(&v8);
			if v13 {
				v19 = cne_r(v9, splat(4294967295u32 as u32));
				v20 = and_r(v8, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((cx.fp as u64).wrapping_add(6400), 80);
					v25 = fla((cx.fp as u64).wrapping_add(8960), 80);
					idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v20, a0, v9);
					v27 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v20, 80);
					cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(8960), &v20, 80);
					v30 = fla((cx.fp as u64).wrapping_add(6444), 80);
					v31 = ld_u32(((cx.fp as u64).wrapping_add(6444)) as *const u8, iota(0), 80);
					v33 = cge_r(splat(a2 as u32), v31);
					v34 = and_r(v20, v33);
					v35 = fla((cx.fp as u64).wrapping_add(6448), 80);
					v36 = ld_u32(((cx.fp as u64).wrapping_add(6448)) as *const u8, iota(0), 80);
					v38 = clt_r(splat(a2 as u32), v36);
					v39 = and_r(v34, v38);
					v40 = bic_r(v34, v38);
					v42 = bsl_r(v40, splat(4294967295u32 as u32), bsl_r(v39, v9, v10));
					v43 = bsl_r(v34, v42, v11);
					v44 = orr_r(v12, v34);
					v45 = bic_r(v20, v44);
					v46 = fla((cx.fp as u64).wrapping_add(6452), 80);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(6452)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11, v12) = (v45, v48, v42, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v15 = bic_r(v0, v12);
		return bsl_r(v15, splat(4294967295u32 as u32), v11);
	}
}

/// `wv_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d413725cf47be4b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = cle_r(a1, splat(1u32 as u32));
			v26 = and_r(v2, v25);
			v27 = bic_r(v2, v26);
			v28 = any(&v27);
			if v28 {
				'b10: {
					v35 = ceq_r(a1, splat(2u32 as u32));
					v36 = and_r(v27, v35);
					v37 = any(&v36);
					if v37 {
						'b11: {
							v40 = i4b3f522a4906baf6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v36, a0, a2);
							v44 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v40, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
							v45 = v44;
							v46 = and_r(v36, v45);
							v47 = any(&v46);
							if v47 {
								v55 = ief99622c2685ea67(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v46, a0, a2);
								v57 = bsl_r(v46, cne_r(v55, splat(4294967295u32 as u32)), v44);
								v60 = v57;
								break 'b11;
							} else {
								v60 = v44;
								break 'b11;
							}
						}
						v61 = bsl_r(v36, v60, splat(if true { u32::MAX } else { 0 }));
						v62 = orr_r(v26, v36);
						(v50, v51) = (v62, v61);
						break 'b10;
					} else {
						(v50, v51) = (v26, splat(if true { u32::MAX } else { 0 }));
						break 'b10;
					}
				}
				v52 = bic_r(v27, v50);
				v53 = any(&v52);
				if v53 {
					'b18: {
						v65 = ceq_r(a1, splat(3u32 as u32));
						v66 = and_r(v52, v65);
						v67 = any(&v66);
						if v67 {
							'b19: {
								v70 = ida4069a83a57f3bc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v66, a0, a2);
								v71 = v70;
								v72 = and_r(v66, v71);
								v73 = any(&v72);
								if v73 {
									v81 = ief99622c2685ea67(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v72, a0, a2);
									v83 = bsl_r(v72, cne_r(v81, splat(4294967295u32 as u32)), v70);
									v86 = v83;
									break 'b19;
								} else {
									v86 = v70;
									break 'b19;
								}
							}
							v87 = bsl_r(v66, v86, v51);
							v88 = orr_r(v50, v66);
							(v76, v77) = (v88, v87);
							break 'b18;
						} else {
							(v76, v77) = (v50, v51);
							break 'b18;
						}
					}
					v78 = bic_r(v52, v76);
					v79 = any(&v78);
					if v79 {
						'b24: {
							v91 = ceq_r(a1, splat(4u32 as u32));
							v92 = and_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v97 = lda_u64(add64(a0, splat64(16u64 as u64)), v92);
								v102 = lda_u32(add64(v97, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v92);
								v104 = bsl_r(v92, cne_r(v102, splat(0u32 as u32)), v77);
								v105 = orr_r(v76, v92);
								(v108, v109) = (v105, v104);
								break 'b24;
							} else {
								(v108, v109) = (v76, v77);
								break 'b24;
							}
						}
						v110 = bic_r(v78, v108);
						v111 = any(&v110);
						if v111 {
							'b31: {
								v114 = ceq_r(a1, splat(5u32 as u32));
								v115 = and_r(v110, v114);
								v116 = any(&v115);
								if v116 {
									'b32: {
										v119 = fla((cx.fp as u64).wrapping_add(768), 8);
										{ let i = words1(iota(0)); stj_u64(v115, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v121 = i1e928ad1ab41781f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, a0, a2, v119);
										v122 = v121;
										v123 = bic_r(v115, v122);
										v124 = any(&v123);
										if v124 {
											v133 = fla((cx.fp as u64).wrapping_add(1024), 24);
											v134 = i05ca523c3bfd0e81(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, a0, a2, v133);
											v135 = bsl_r(v123, v134, v121);
											v138 = v135;
											break 'b32;
										} else {
											v138 = v121;
											break 'b32;
										}
									}
									v139 = bsl_r(v115, v138, v109);
									v140 = orr_r(v108, v115);
									(v127, v128) = (v140, v139);
									break 'b31;
								} else {
									(v127, v128) = (v108, v109);
									break 'b31;
								}
							}
							v129 = bic_r(v110, v127);
							v131 = bsl_r(v129, ceq_r(a2, splat(0u32 as u32)), v128);
							v32 = v131;
							break 'b5;
						} else {
							v32 = v109;
							break 'b5;
						}
					} else {
						v32 = v77;
						break 'b5;
					}
				} else {
					v32 = v51;
					break 'b5;
				}
			} else {
				v32 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v30 = i2e7a119952ad0d8e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d51b1de771b419d(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<1, 2>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 1]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 1]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 1]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i2d129028b4e3d9df(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `state_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d9c2ec58ce56695(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	'b3: {
		v0 = k;
		v5 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i7249932ccc0c21c4(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dbaee2fd520fda6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v75: u32;
	let mut v76: bool;
	let mut v79: u64;
	let mut v80: u32;
	let mut v86: u32;
	let mut v119: u32;
	let mut v122: i64;
	let mut v125: i32;
	let mut v129: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v158: bool;
	let mut v273: bool;
	let mut v103: u32;
	let mut v111: u32;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v275: R<1>;
	let mut v168: R<1>;
	let mut v171: R<2>;
	let mut v174: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v286: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v186: bool;
	let mut v290: R<1>;
	let mut v291: u64;
	let mut v292: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v304: R<1>;
	let mut v305: u64;
	let mut v306: u32;
	let mut v308: u64;
	let mut v310: R<1>;
	let mut v312: u32;
	let mut v313: u32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v328: u64;
	let mut v331: R<1>;
	let mut v332: u32;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v336: R<1>;
	let mut v340: R<1>;
	let mut v338: R<1>;
	let mut v382: u64;
	let mut v383: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v388: u32;
	let mut v395: R<1>;
	let mut v396: u64;
	let mut v397: u32;
	let mut v399: u64;
	let mut v401: u64;
	let mut v403: u64;
	let mut v405: u64;
	let mut v407: u64;
	let mut v409: u64;
	let mut v411: u64;
	let mut v414: u64;
	let mut v416: u64;
	let mut v418: u64;
	let mut v420: u32;
	let mut v421: u32;
	let mut v428: R<1>;
	let mut v429: u64;
	let mut v430: u32;
	let mut v432: u64;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v849: bool;
	let mut v200: R<1>;
	let mut v201: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v213: R<1>;
	let mut v214: u64;
	let mut v215: u32;
	let mut v217: u64;
	let mut v219: u64;
	let mut v221: u64;
	let mut v223: u64;
	let mut v225: u64;
	let mut v227: u64;
	let mut v229: u64;
	let mut v231: u32;
	let mut v232: u32;
	let mut v233: u32;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v341: u32;
	let mut v439: u64;
	let mut v440: i64;
	let mut v441: i64;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v346: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: u64;
	let mut v450: i64;
	let mut v451: u64;
	let mut v452: i64;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v838: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: u64;
	let mut v862: u64;
	let mut v863: u32;
	let mut v864: R<1>;
	let mut v868: R<1>;
	let mut v869: u64;
	let mut v870: u32;
	let mut v872: u64;
	let mut v874: u64;
	let mut v876: u64;
	let mut v878: u64;
	let mut v880: u64;
	let mut v882: u64;
	let mut v884: u64;
	let mut v886: u32;
	let mut v887: u32;
	let mut v888: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: bool;
	let mut v349: u32;
	let mut v350: u32;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v461: u64;
	let mut v464: u64;
	let mut v466: u64;
	let mut v468: u64;
	let mut v471: u64;
	let mut v473: u64;
	let mut v476: u32;
	let mut v477: u32;
	let mut v484: R<1>;
	let mut v485: u64;
	let mut v486: u32;
	let mut v487: u32;
	let mut v489: R<2>;
	let mut v491: u64;
	let mut v493: u64;
	let mut v495: u64;
	let mut v497: u64;
	let mut v499: u64;
	let mut v501: u32;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v897: R<1>;
	let mut v899: u32;
	let mut v903: R<1>;
	let mut v904: u32;
	let mut v912: u64;
	let mut v914: u32;
	let mut v915: u32;
	let mut v916: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v525: R<2>;
	let mut v535: R<2>;
	let mut v527: u64;
	let mut v528: u64;
	let mut v529: u64;
	let mut v530: u64;
	let mut v533: R<2>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v931: R<1>;
	let mut v933: R<1>;
	let mut v935: u64;
	let mut v936: u32;
	let mut v937: u64;
	let mut v938: u32;
	let mut v945: R<1>;
	let mut v946: u32;
	let mut v954: u64;
	let mut v956: u32;
	let mut v957: u32;
	let mut v958: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v928: R<1>;
	let mut v929: bool;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v796: R<1>;
	let mut v800: R<1>;
	let mut v805: u32;
	let mut v806: u32;
	let mut v807: u32;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: bool;
	let mut v966: R<1>;
	let mut v543: u32;
	let mut v544: bool;
	let mut v545: R<1>;
	let mut v548: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<1>;
	let mut v824: u32;
	let mut v825: u32;
	let mut v826: u32;
	let mut v827: R<1>;
	let mut v829: R<1>;
	let mut v832: R<1>;
	let mut v557: bool;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v572: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: bool;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v588: R<2>;
	let mut v590: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v593: R<1>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<1>;
	let mut v681: u32;
	let mut v682: u32;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v607: bool;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v707: u64;
	let mut v710: R<2>;
	let mut v711: R<1>;
	let mut v713: u32;
	let mut v714: u32;
	let mut v721: R<1>;
	let mut v722: u32;
	let mut v730: u64;
	let mut v733: u64;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v609: R<2>;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v677: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v744: u32;
	let mut v745: u32;
	let mut v752: R<1>;
	let mut v753: u32;
	let mut v761: u64;
	let mut v763: R<2>;
	let mut v766: R<2>;
	let mut v767: R<1>;
	let mut v628: u32;
	let mut v629: u32;
	let mut v636: R<1>;
	let mut v637: u64;
	let mut v638: u32;
	let mut v639: u32;
	let mut v640: u32;
	let mut v643: u64;
	let mut v646: u64;
	let mut v650: u32;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<2>;
	let mut v617: R<1>;
	let mut v770: bool;
	let mut v771: u64;
	let mut v772: u64;
	let mut v654: R<2>;
	let mut v664: R<2>;
	let mut v656: u64;
	let mut v657: u64;
	let mut v658: u64;
	let mut v659: u64;
	let mut v662: R<2>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v665: R<2>;
	let mut v668: R<2>;
	let mut v669: R<1>;
	let mut v670: bool;
	let mut v673: R<1>;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
		v45 = 0u64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(240u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		if ((0u32 < v55)) {
			v75 = 0u32;
			'l3: loop {
				'b10: {
					v76 = any(&v9);
					if v76 {
						v86 = 0u32;
						'l9: loop {
							v87 = (cx.fp as u64).wrapping_add(12544);
							i20178be831e93d94(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v86);
							v89 = (cx.fp as u64).wrapping_add(62464);
							core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
							v91 = (cx.fp as u64).wrapping_add(57344);
							core::ptr::copy((v50 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
							v93 = (cx.fp as u64).wrapping_add(57392);
							v94 = (((v93 as u64)) as *const u32).read_unaligned();
							i184a00a49921585b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v86).wrapping_mul(128u32)));
							if v76 {
								v103 = v86.wrapping_add(1u32);
								if v76 {
									if ((v103 < 2u32)) {
										v86 = v103;
										continue 'l9;
									} else {
										break 'b10;
									}
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						}
					} else {
						break 'b10;
					}
				}
				if v76 {
					v111 = v75.wrapping_add(1u32);
					if v76 {
						if ((v111 < v55)) {
							v75 = v111;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v57 == 2u32)) {
		v119 = v80.wrapping_add(8u32);
		v122 = (((v119 & ((!3u32)))) as i64);
		v125 = (((a1.wrapping_add(((v119 as u64))) as u64)) as *const i32).read_unaligned();
		v129 = (v122.wrapping_add((((v125 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		(v153, v154, v155, v156, v157) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), v20);
		'l11: loop {
			v158 = any(&v153);
			if v158 {
				v161 = clt_r(v154, splat(v59 as u32));
				v162 = and_r(v153, v161);
				v163 = any(&v162);
				if v163 {
					v168 = add_r(add_r(splat(v129 as u32), mul_r(v154, splat(24u32 as u32))), splat(16u32 as u32));
					v171 = cat_w(and_r(v168, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v174 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v162, v168), 1);
					v179 = bsl_r(v162, (lo::<1, 2>(add64(v171, mul64(sx64(v174), splat64((8i64 as i64) as u64))))), v155);
					(v182, v183, v184, v185) = (v162, splat(0u32 as u32), v156, v157);
					'l34: loop {
						'b48: {
							v186 = any(&v182);
							if v186 {
								v194 = clt_r(v183, splat(v61 as u32));
								v195 = and_r(v182, v194);
								v196 = any(&v195);
								if v196 {
									v200 = add_r(v179, mul_r(v183, splat(64u32 as u32)));
									v201 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v201 as u64) as *mut u8, 104);
									v203 = (cx.fp as u64).wrapping_add(57384);
									v204 = (((v203 as u64)) as *const u32).read_unaligned();
									v205 = (cx.fp as u64).wrapping_add(57440);
									v206 = (((v205 as u64)) as *const u32).read_unaligned();
									v213 = bsl_r(v195, add_r(splat(v204 as u32), mul_r(add_r(mul_r(add_r(mul_r(v154, splat(v206 as u32)), v183), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v184);
									v214 = (cx.fp as u64).wrapping_add(67840);
									v215 = (words1(v213)[first(&v195) & 15] as u32);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v51, v215);
									v217 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v217 as u64) as *const u8, (v214 as u64) as *mut u8, 88);
									v219 = (cx.fp as u64).wrapping_add(59904);
									i9f1df5046302c1cd(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v214, 4294967295u32);
									v221 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v221 as u64) as *const u8, (v219 as u64) as *mut u8, 248);
									v223 = (cx.fp as u64).wrapping_add(57856);
									i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v219);
									v225 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v225 as u64) as *const u8, (v223 as u64) as *mut u8, 64);
									v227 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v223 as u64) as *const u8, (v227 as u64) as *mut u8, 64);
									v229 = (cx.fp as u64).wrapping_add(13312);
									core::ptr::copy((v227 as u64) as *const u8, (v229 as u64) as *mut u8, 64);
									v231 = (words1(v200)[first(&v195) & 15] as u32);
									v232 = (words1(v154)[first(&v195) & 15] as u32);
									v233 = (words1(v183)[first(&v195) & 15] as u32);
									v234 = i85af66020427900b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v195, a1, v50, v231, v229, 0u32, v232, 0u32, v233, a2);
									v236 = ceq_r(v234, R([vdupq_n_u32(0); 1]));
									v237 = and_r(v195, v236);
									v238 = orr_r(v185, v237);
									v239 = bic_r(v195, v238);
									v240 = any(&v239);
									if v240 {
										v244 = bsl_r(v239, add_r(v183, splat(1u32 as u32)), v183);
										(v182, v183, v184, v185) = (v239, v244, v213, v238);
										continue 'l34;
									} else {
										(v188, v189) = (v238, v213);
										break 'b48;
									}
								} else {
									(v188, v189) = (v185, v184);
									break 'b48;
								}
							} else {
								(v188, v189) = (v185, v184);
								break 'b48;
							}
						}
						v190 = bic_r(v162, v188);
						v191 = any(&v190);
						if v191 {
							v248 = bsl_r(v190, add_r(v154, splat(1u32 as u32)), v154);
							(v153, v154, v155, v156, v157) = (v190, v248, v179, v189, v188);
							continue 'l11;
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
	} else {
		v131 = v80.wrapping_add(32u32);
		v132 = (!7u32);
		v134 = (((v131 & v132)) as i64);
		v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
		v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v142 = v80.wrapping_add(40u32);
		v144 = (((v142 & v132)) as i64);
		v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
		v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
		'l12: loop {
			'b29: {
				v273 = any(&v251);
				if v273 {
					v280 = clt_r(v252, splat(v59 as u32));
					v281 = and_r(v251, v280);
					v282 = any(&v281);
					if v282 {
						'b52: {
							v286 = add_r(splat(v141 as u32), mul_r(v252, splat(136u32 as u32)));
							if ((v57 == 3u32)) {
								'b49: {
									v290 = add_r(splat(v55 as u32), v252);
									v291 = (cx.fp as u64).wrapping_add(13568);
									v292 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v292 as u64) as *mut u8, 104);
									v294 = (cx.fp as u64).wrapping_add(57384);
									v295 = (((v294 as u64)) as *const u32).read_unaligned();
									v296 = (cx.fp as u64).wrapping_add(57440);
									v297 = (((v296 as u64)) as *const u32).read_unaligned();
									v304 = bsl_r(v281, add_r(splat(v295 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v297 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v253);
									v305 = (cx.fp as u64).wrapping_add(17664);
									v306 = (words1(v304)[first(&v281) & 15] as u32);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, v51, v306);
									v308 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v308 as u64) as *const u8, (v305 as u64) as *mut u8, 88);
									v310 = add_r(splat(v59 as u32), v290);
									core::ptr::copy((v50 as u64) as *const u8, (v292 as u64) as *mut u8, 104);
									v312 = (((v294 as u64)) as *const u32).read_unaligned();
									v313 = (((v296 as u64)) as *const u32).read_unaligned();
									v320 = bsl_r(v281, add_r(splat(v312 as u32), mul_r(add_r(mul_r(add_r(mul_r(v310, splat(v313 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v254);
									v321 = add_r(v320, splat(56u32 as u32));
									v324 = ld_u32((0u64.wrapping_add((v51 as u64))) as *const u8, ix_on(v281, v321), 1);
									v325 = (cx.fp as u64).wrapping_add(15616);
									v326 = (words1(v324)[first(&v281) & 15] as u32);
									iad830ee40ec2cc5d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, v305, v326);
									v328 = (cx.fp as u64).wrapping_add(80896);
									core::ptr::copy((v328 as u64) as *const u8, (v325 as u64) as *mut u8, 64);
									core::ptr::copy((v325 as u64) as *const u8, (v291 as u64) as *mut u8, 64);
									v331 = add_r(v286, splat(8u32 as u32));
									v332 = (((v291 as u64)) as *const u32).read_unaligned();
									if ((v332 == 5u32)) {
										v336 = bsl_r(v281, splat(2u32 as u32), v255);
										v340 = v336;
										break 'b49;
									} else {
										v338 = bsl_r(v281, splat(0u32 as u32), v255);
										v340 = v338;
										break 'b49;
									}
								}
								'b66: {
									v341 = (((v291 as u64)) as *const u32).read_unaligned();
									if ((v341 == 5u32)) {
										v344 = bsl_r(v281, v290, v256);
										v348 = v344;
										break 'b66;
									} else {
										v346 = bsl_r(v281, splat(0u32 as u32), v256);
										v348 = v346;
										break 'b66;
									}
								}
								v349 = (words1(v331)[first(&v281) & 15] as u32);
								v350 = (words1(v340)[first(&v281) & 15] as u32);
								v351 = (words1(v252)[first(&v281) & 15] as u32);
								v352 = (words1(v348)[first(&v281) & 15] as u32);
								v353 = i85af66020427900b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, a1, v50, v349, v291, v350, v351, v352, 0u32, a2);
								v355 = ceq_r(v353, R([vdupq_n_u32(0); 1]));
								v356 = and_r(v281, v355);
								v357 = orr_r(v257, v356);
								(v359, v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v357, v304, v320, v340, v348, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
								break 'b52;
							} else {
								if v282 {
									'b61: {
										v382 = (cx.fp as u64).wrapping_add(13312);
										v383 = (cx.fp as u64).wrapping_add(57344);
										core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
										v385 = (cx.fp as u64).wrapping_add(57384);
										v386 = (((v385 as u64)) as *const u32).read_unaligned();
										v387 = (cx.fp as u64).wrapping_add(57440);
										v388 = (((v387 as u64)) as *const u32).read_unaligned();
										v395 = bsl_r(v281, add_r(splat(v386 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v388 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v258);
										v396 = (cx.fp as u64).wrapping_add(67840);
										v397 = (words1(v395)[first(&v281) & 15] as u32);
										i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v281, v51, v397);
										v399 = (cx.fp as u64).wrapping_add(76288);
										core::ptr::copy((v399 as u64) as *const u8, (v396 as u64) as *mut u8, 88);
										v401 = (cx.fp as u64).wrapping_add(59904);
										i9f1df5046302c1cd(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v281, v396, 4294967295u32);
										v403 = (cx.fp as u64).wrapping_add(88064);
										core::ptr::copy((v403 as u64) as *const u8, (v401 as u64) as *mut u8, 248);
										v405 = (cx.fp as u64).wrapping_add(57856);
										i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v281, v401);
										v407 = (cx.fp as u64).wrapping_add(85504);
										core::ptr::copy((v407 as u64) as *const u8, (v405 as u64) as *mut u8, 64);
										v409 = (cx.fp as u64).wrapping_add(70656);
										core::ptr::copy((v405 as u64) as *const u8, (v409 as u64) as *mut u8, 64);
										v411 = (cx.fp as u64).wrapping_add(15360);
										core::ptr::copy((v409 as u64) as *const u8, (v411 as u64) as *mut u8, 64);
										core::ptr::copy((v411 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
										v414 = (cx.fp as u64).wrapping_add(17408);
										core::ptr::copy((v382 as u64) as *const u8, (v414 as u64) as *mut u8, 64);
										v416 = (cx.fp as u64).wrapping_add(19456);
										core::ptr::copy((v382 as u64) as *const u8, (v416 as u64) as *mut u8, 64);
										v418 = (cx.fp as u64).wrapping_add(22528);
										core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
										v420 = (((v385 as u64)) as *const u32).read_unaligned();
										v421 = (((v387 as u64)) as *const u32).read_unaligned();
										v428 = bsl_r(v281, add_r(splat(v420 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v421 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v259);
										v429 = (cx.fp as u64).wrapping_add(25344);
										v430 = (words1(v428)[first(&v281) & 15] as u32);
										i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, v51, v430);
										v432 = (cx.fp as u64).wrapping_add(60928);
										core::ptr::copy((v432 as u64) as *const u8, (v429 as u64) as *mut u8, 88);
										core::ptr::copy((v429 as u64) as *const u8, (v418 as u64) as *mut u8, 88);
										v435 = i1cc01007a7aa3aba(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v281, v49, v59, v252);
										v436 = (v63 > 16u32);
										if v436 {
											v439 = (cx.fp as u64).wrapping_add(22536);
											v440 = (((v439 as u64)) as *const i64).read_unaligned();
											v441 = (((v418 as u64)) as *const i64).read_unaligned();
											v443 = bsl_r(v281, splat(if ((v440 >= v441)) { u32::MAX } else { 0 }), splat(if v436 { u32::MAX } else { 0 }));
											v446 = v443;
											break 'b61;
										} else {
											v446 = splat(if v436 { u32::MAX } else { 0 });
											break 'b61;
										}
									}
									'b73: {
										v447 = v446;
										v448 = and_r(v281, v447);
										v449 = (cx.fp as u64).wrapping_add(22536);
										v450 = (((base_on(&v448, (v449 as u64)) as u64)) as *const i64).read_unaligned();
										v451 = (v450 as u64);
										v452 = (((base_on(&v448, (v418 as u64)) as u64)) as *const i64).read_unaligned();
										v457 = and_r(v446, splat(if ((v451.wrapping_sub(((v452 as u64))) >= 262144u64)) { u32::MAX } else { 0 }));
										v458 = and_r(v281, v457);
										v459 = any(&v458);
										if v459 {
											'b77: {
												v461 = (cx.fp as u64).wrapping_add(28928);
												core::ptr::write_bytes((v461 as u64) as *mut u8, 0, 12);
												(((v461 as u64)) as *mut u32).write_unaligned(1u32);
												v464 = (cx.fp as u64).wrapping_add(28932);
												(((v464 as u64)) as *mut u32).write_unaligned(3u32);
												v466 = (cx.fp as u64).wrapping_add(28936);
												(((v466 as u64)) as *mut u32).write_unaligned(4u32);
												v468 = (cx.fp as u64).wrapping_add(29440);
												core::ptr::write_bytes((v468 as u64) as *mut u8, 0, 12);
												(((v468 as u64)) as *mut u32).write_unaligned(3u32);
												v471 = (cx.fp as u64).wrapping_add(29444);
												(((v471 as u64)) as *mut u32).write_unaligned(4u32);
												v473 = (cx.fp as u64).wrapping_add(29448);
												(((v473 as u64)) as *mut u32).write_unaligned(6u32);
												core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
												v476 = (((v385 as u64)) as *const u32).read_unaligned();
												v477 = (((v387 as u64)) as *const u32).read_unaligned();
												v484 = bsl_r(v458, add_r(splat(v476 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v477 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v260);
												v485 = (cx.fp as u64).wrapping_add(40192);
												v486 = (words1(v252)[first(&v458) & 15] as u32);
												v487 = (words1(v484)[first(&v458) & 15] as u32);
												i6b3deaeadea34bfd(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v458, a0, v486, 0u32, v63, v487);
												v489 = fla((cx.fp as u64).wrapping_add(80384), 88);
												{ let f = at((cx.fp as u64).wrapping_add(80384), iota(0), 88); core::ptr::copy(f[first(&v458) & 15] as *const u8, (v485 as u64) as *mut u8, 88); }
												v491 = (cx.fp as u64).wrapping_add(32256);
												i9f1df5046302c1cd(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v458, v485, 4294967295u32);
												v493 = (cx.fp as u64).wrapping_add(72704);
												core::ptr::copy((v493 as u64) as *const u8, (v491 as u64) as *mut u8, 248);
												v495 = (cx.fp as u64).wrapping_add(30208);
												i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v458, v491);
												v497 = (cx.fp as u64).wrapping_add(70144);
												core::ptr::copy((v497 as u64) as *const u8, (v495 as u64) as *mut u8, 64);
												v499 = (cx.fp as u64).wrapping_add(57344);
												core::ptr::copy((v495 as u64) as *const u8, (v499 as u64) as *mut u8, 64);
												v501 = (((v499 as u64)) as *const u32).read_unaligned();
												if ((v501 == 0u32)) {
													v525 = bsl_w(v458, splat64(0u64 as u64), v261);
													v535 = v525;
													break 'b77;
												} else {
													v527 = (cx.fp as u64).wrapping_add(57392);
													v528 = (((v527 as u64)) as *const u64).read_unaligned();
													v529 = (cx.fp as u64).wrapping_add(57400);
													v530 = (((v529 as u64)) as *const u64).read_unaligned();
													v533 = bsl_w(v458, splat64(8u64.wrapping_mul(v528.wrapping_add(v530)) as u64), v261);
													v535 = v533;
													break 'b77;
												}
											}
											'b86: {
												v536 = bsl_w(v458, v535, v262);
												v537 = add64(v536, splat64(128u64 as u64));
												v538 = cne_r(v435, splat(0u32 as u32));
												v539 = v538;
												v540 = and_r(v458, v539);
												v541 = any(&v540);
												if v541 {
													v543 = (words1(v252)[first(&v540) & 15] as u32);
													v544 = ieaa481cc22af1dfe(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v540, a0, v543, v63);
													v545 = bsl_r(v540, splat(if v544 { u32::MAX } else { 0 }), v538);
													v548 = v545;
													break 'b86;
												} else {
													v548 = v538;
													break 'b86;
												}
											}
											(v550, v551, v552, v553, v554, v555, v556) = (v458, splat(0u32 as u32), v263, v264, v265, v537, splat(3u32 as u32));
											'l89: loop {
												'b95: {
													v557 = any(&v550);
													if v557 {
														v567 = clt_r(v551, splat(3u32 as u32));
														v568 = and_r(v550, v567);
														v569 = any(&v568);
														if v569 {
															'b101: {
																v572 = cgt_r(v551, splat(0u32 as u32));
																v574 = and_r(v572, ceq_r(v435, splat(0u32 as u32)));
																v575 = ceq_r(v551, splat(1u32 as u32));
																v580 = orr_r(v574, and_r(and_r(v575, cne_r(v435, splat(2u32 as u32))), v548));
																v581 = and_r(v568, v580);
																v582 = bic_r(v568, v581);
																v583 = bic_r(v582, v257);
																v584 = any(&v583);
																if v584 {
																	v588 = mul64(cat_w(v551, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v590 = ld_u32((0u64.wrapping_add((v461 as u64))) as *const u8, ix_on(v583, v551), 4);
																	(v601, v602, v603, v604, v605, v606) = (v583, v590, v552, v553, v554, splat64(0u64 as u64));
																	'l100: loop {
																		'b112: {
																			v607 = any(&v601);
																			if v607 {
																				v620 = ld_u32((0u64.wrapping_add((v468 as u64))) as *const u8, ix_on(v601, v551), 4);
																				v622 = clt_r(v602, v620);
																				v623 = and_r(v601, v622);
																				v624 = any(&v623);
																				if v624 {
																					'b118: {
																						core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
																						v628 = (((v385 as u64)) as *const u32).read_unaligned();
																						v629 = (((v387 as u64)) as *const u32).read_unaligned();
																						v636 = bsl_r(v623, add_r(splat(v628 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v629 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v602), splat(128u32 as u32))), v603);
																						v637 = (cx.fp as u64).wrapping_add(54016);
																						v638 = (words1(v252)[first(&v623) & 15] as u32);
																						v639 = (words1(v602)[first(&v623) & 15] as u32);
																						v640 = (words1(v636)[first(&v623) & 15] as u32);
																						i6b3deaeadea34bfd(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v623, a0, v638, v639, v63, v640);
																						{ let f = at((cx.fp as u64).wrapping_add(80384), iota(0), 88); core::ptr::copy(f[first(&v623) & 15] as *const u8, (v637 as u64) as *mut u8, 88); }
																						v643 = (cx.fp as u64).wrapping_add(46080);
																						i9f1df5046302c1cd(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v623, v637, 4294967295u32);
																						core::ptr::copy((v493 as u64) as *const u8, (v643 as u64) as *mut u8, 248);
																						v646 = (cx.fp as u64).wrapping_add(44032);
																						i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v623, v643);
																						core::ptr::copy((v497 as u64) as *const u8, (v646 as u64) as *mut u8, 64);
																						core::ptr::copy((v646 as u64) as *const u8, (v499 as u64) as *mut u8, 64);
																						v650 = (((v499 as u64)) as *const u32).read_unaligned();
																						if ((v650 == 0u32)) {
																							v654 = bsl_w(v623, splat64(0u64 as u64), v604);
																							v664 = v654;
																							break 'b118;
																						} else {
																							v656 = (cx.fp as u64).wrapping_add(57392);
																							v657 = (((v656 as u64)) as *const u64).read_unaligned();
																							v658 = (cx.fp as u64).wrapping_add(57400);
																							v659 = (((v658 as u64)) as *const u64).read_unaligned();
																							v662 = bsl_w(v623, splat64(8u64.wrapping_mul(v657.wrapping_add(v659)) as u64), v604);
																							v664 = v662;
																							break 'b118;
																						}
																					}
																					v665 = bsl_w(v623, v664, v605);
																					v668 = bsl_w(v623, add64(v606, add64(v665, splat64(128u64 as u64))), v606);
																					v669 = bic_r(v623, v257);
																					v670 = any(&v669);
																					if v670 {
																						v673 = bsl_r(v669, add_r(v602, splat(1u32 as u32)), v602);
																						(v601, v602, v603, v604, v605, v606) = (v669, v673, v636, v664, v665, v668);
																						continue 'l100;
																					} else {
																						(v609, v610, v611, v612) = (v668, v636, v664, v665);
																						break 'b112;
																					}
																				} else {
																					(v609, v610, v611, v612) = (v606, v603, v604, v605);
																					break 'b112;
																				}
																			} else {
																				(v609, v610, v611, v612) = (v606, v603, v604, v605);
																				break 'b112;
																			}
																		}
																		v614 = lt64(v609, v555);
																		v615 = and_r(v583, v614);
																		v616 = bsl_w(v615, v609, v555);
																		v617 = bsl_r(v615, v551, v556);
																		(v593, v594, v595, v596, v597) = (v610, v611, v612, v616, v617);
																		break 'b101;
																	}
																} else {
																	(v593, v594, v595, v596, v597) = (v552, v553, v554, v555, v556);
																	break 'b101;
																}
															}
															v598 = bic_r(v568, v257);
															v599 = any(&v598);
															if v599 {
																v677 = bsl_r(v598, add_r(v551, splat(1u32 as u32)), v551);
																(v550, v551, v552, v553, v554, v555, v556) = (v598, v677, v593, v594, v595, v596, v597);
																continue 'l89;
															} else {
																(v559, v560, v561, v562) = (v597, v593, v594, v595);
																break 'b95;
															}
														} else {
															(v559, v560, v561, v562) = (v556, v552, v553, v554);
															break 'b95;
														}
													} else {
														(v559, v560, v561, v562) = (v556, v552, v553, v554);
														break 'b95;
													}
												}
												v563 = bic_r(v458, v257);
												v564 = any(&v563);
												if v564 {
													core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
													v681 = (((v385 as u64)) as *const u32).read_unaligned();
													v682 = (((v387 as u64)) as *const u32).read_unaligned();
													v689 = bsl_r(v563, add_r(splat(v681 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v682 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v266);
													v690 = add_r(v689, splat(88u32 as u32));
													v693 = ld_u32((0u64.wrapping_add((v51 as u64))) as *const u8, ix_on(v563, v690), 1);
													v694 = cne_r(v693, splat(0u32 as u32));
													v695 = clt_r(v559, splat(3u32 as u32));
													v696 = ceq_r(v559, splat(1u32 as u32));
													v702 = and_r(v695, ceq_r(and_r(and_r(v696, cne_r(v435, splat(2u32 as u32))), v694), R([vdupq_n_u32(0); 1])));
													v703 = and_r(v563, v702);
													v704 = any(&v703);
													if v704 {
														'b113: {
															v707 = (cx.fp as u64).wrapping_add(43520);
															v710 = add64(splat64(v461 as u64), mul64(cat_w(v559, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v711 = ld_u32((0u64.wrapping_add((v461 as u64))) as *const u8, ix_on(v703, v559), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
															v713 = (((v385 as u64)) as *const u32).read_unaligned();
															v714 = (((v387 as u64)) as *const u32).read_unaligned();
															v721 = bsl_r(v703, add_r(splat(v713 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v714 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v711), splat(128u32 as u32))), v267);
															v722 = (words1(v721)[first(&v703) & 15] as u32);
															i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v703, v51, v722);
															core::ptr::copy((v399 as u64) as *const u8, (v396 as u64) as *mut u8, 88);
															i9f1df5046302c1cd(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v703, v396, 4294967295u32);
															core::ptr::copy((v403 as u64) as *const u8, (v401 as u64) as *mut u8, 248);
															i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v703, v401);
															core::ptr::copy((v407 as u64) as *const u8, (v405 as u64) as *mut u8, 64);
															core::ptr::copy((v405 as u64) as *const u8, (v409 as u64) as *mut u8, 64);
															v730 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v409 as u64) as *const u8, (v730 as u64) as *mut u8, 64);
															core::ptr::copy((v730 as u64) as *const u8, (v707 as u64) as *mut u8, 64);
															v733 = (cx.fp as u64).wrapping_add(47616);
															v734 = v696;
															v735 = and_r(v703, v734);
															v736 = bic_r(v703, v734);
															v737 = bsl_w(v735, splat64(v707 as u64), v268);
															v738 = any(&v736);
															if v738 {
																v741 = ld_u32((0u64.wrapping_add((v461 as u64))) as *const u8, ix_on(v736, v559), 4);
																v742 = add_r(v741, splat(1u32 as u32));
																core::ptr::copy((v50 as u64) as *const u8, (v383 as u64) as *mut u8, 104);
																v744 = (((v385 as u64)) as *const u32).read_unaligned();
																v745 = (((v387 as u64)) as *const u32).read_unaligned();
																v752 = bsl_r(v736, add_r(splat(v744 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v745 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v742), splat(128u32 as u32))), v269);
																v753 = (words1(v752)[first(&v736) & 15] as u32);
																i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v736, v51, v753);
																core::ptr::copy((v399 as u64) as *const u8, (v396 as u64) as *mut u8, 88);
																i9f1df5046302c1cd(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v736, v396, 4294967295u32);
																core::ptr::copy((v403 as u64) as *const u8, (v401 as u64) as *mut u8, 248);
																i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v736, v401);
																core::ptr::copy((v407 as u64) as *const u8, (v405 as u64) as *mut u8, 64);
																core::ptr::copy((v405 as u64) as *const u8, (v409 as u64) as *mut u8, 64);
																v761 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v409 as u64) as *const u8, (v761 as u64) as *mut u8, 64);
																v763 = bsl_w(v736, splat64(v761 as u64), v737);
																(v766, v767) = (v763, v752);
																break 'b113;
															} else {
																(v766, v767) = (v737, v269);
																break 'b113;
															}
														}
														{ let f = l64(v766); core::ptr::copy(f[first(&v703) & 15] as *const u8, (v733 as u64) as *mut u8, 64); }
														v770 = (words1(cne_r(v559, splat(1u32 as u32)))[first(&v703) & 15] != 0);
														v771 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v703, v707, v733, v770);
														v772 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v703, v382, v382, false);
														if ((v771 < v772)) {
															core::ptr::copy((v707 as u64) as *const u8, (v414 as u64) as *mut u8, 64);
															core::ptr::copy((v733 as u64) as *const u8, (v416 as u64) as *mut u8, 64);
															v778 = bsl_r(v736, splat(18u32 as u32), bsl_r(v735, splat(0u32 as u32), v270));
															v779 = bsl_r(v703, v778, splat(0u32 as u32));
															v781 = ceq_r(v559, splat(0u32 as u32));
															v782 = and_r(v703, v781);
															v783 = bic_r(v703, v781);
															v785 = bsl_r(v783, splat(1u32 as u32), bsl_r(v782, splat(0u32 as u32), v271));
															v786 = bsl_r(v703, v785, splat(0u32 as u32));
															v787 = ld_u32((0u64.wrapping_add((v461 as u64))) as *const u8, ix_on(v703, v559), 4);
															v788 = bsl_r(v703, v787, splat(0u32 as u32));
															v789 = bsl_r(v735, splat(0u32 as u32), v272);
															v790 = ld_u32(base_on(&v736, 0u64.wrapping_add((v461 as u64))), ix_on(v736, v559), 4);
															v792 = bsl_r(v736, add_r(v790, splat(1u32 as u32)), v789);
															v793 = bsl_r(v703, v792, splat(0u32 as u32));
															(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (v779, v786, v788, v793, v484, v535, v536, v560, v561, v562, v689, v721, v766, v767, v778, v785, v792);
															break 'b73;
														} else {
															(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v484, v535, v536, v560, v561, v562, v689, v721, v766, v767, v270, v271, v272);
															break 'b73;
														}
													} else {
														(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v484, v535, v536, v560, v561, v562, v689, v267, v268, v269, v270, v271, v272);
														break 'b73;
													}
												} else {
													(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v484, v535, v536, v560, v561, v562, v266, v267, v268, v269, v270, v271, v272);
													break 'b73;
												}
											}
										} else {
											(v505, v506, v507, v508, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
											break 'b73;
										}
									}
									v522 = bic_r(v281, v257);
									v523 = any(&v522);
									if v523 {
										v796 = add_r(v286, splat(0u32 as u32));
										{ let i = words1(v796); stj_u32(v522, v505, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v800 = add_r(v286, splat(4u32 as u32));
										{ let i = words1(v800); stj_u32(v522, v506, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v805 = (words1(add_r(v286, splat(8u32 as u32)))[first(&v522) & 15] as u32);
										v806 = (words1(v252)[first(&v522) & 15] as u32);
										v807 = (words1(v507)[first(&v522) & 15] as u32);
										v808 = i85af66020427900b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v522, a1, v50, v805, v414, 0u32, v806, v807, 0u32, a2);
										v810 = ceq_r(v808, R([vdupq_n_u32(0); 1]));
										v811 = and_r(v522, v810);
										v812 = orr_r(v257, v811);
										v813 = bic_r(v522, v812);
										v814 = any(&v813);
										if v814 {
											'b90: {
												v817 = cne_r(v505, splat(0u32 as u32));
												v818 = v817;
												v819 = and_r(v813, v818);
												v820 = any(&v819);
												if v820 {
													v824 = (words1(add_r(v286, splat(72u32 as u32)))[first(&v819) & 15] as u32);
													v825 = (words1(v252)[first(&v819) & 15] as u32);
													v826 = (words1(v508)[first(&v819) & 15] as u32);
													v827 = i85af66020427900b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v819, a1, v50, v824, v416, 0u32, v825, v826, 0u32, a2);
													v829 = bsl_r(v819, ceq_r(v827, R([vdupq_n_u32(0); 1])), v817);
													v832 = v829;
													break 'b90;
												} else {
													v832 = v817;
													break 'b90;
												}
											}
											v833 = v832;
											v834 = and_r(v813, v833);
											v835 = orr_r(v812, v834);
											(v359, v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v835, v253, v254, v255, v256, v395, v428, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521);
											break 'b52;
										} else {
											(v359, v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v812, v253, v254, v255, v256, v395, v428, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521);
											break 'b52;
										}
									} else {
										(v359, v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v257, v253, v254, v255, v256, v395, v428, v509, v510, v511, v512, v513, v514, v515, v516, v517, v518, v519, v520, v521);
										break 'b52;
									}
								} else {
									(v359, v360, v361, v362, v363, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v257, v253, v254, v255, v256, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
									break 'b52;
								}
							}
						}
						v379 = bic_r(v281, v359);
						v380 = any(&v379);
						if v380 {
							v838 = bsl_r(v379, add_r(v252, splat(1u32 as u32)), v252);
							(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v379, v838, v360, v361, v362, v363, v359, v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378);
							continue 'l12;
						} else {
							v275 = v359;
							break 'b29;
						}
					} else {
						v275 = v257;
						break 'b29;
					}
				} else {
					v275 = v257;
					break 'b29;
				}
			}
			v276 = bic_r(v9, v275);
			v277 = any(&v276);
			if v277 {
				(v843, v844, v845, v846, v847, v848) = (v276, splat(0u32 as u32), splat(v19 as u32), v275, splat(v19 as u32), splat(v19 as u32));
				'l45: loop {
					v849 = any(&v843);
					if v849 {
						v852 = clt_r(v844, splat(v55 as u32));
						v853 = and_r(v843, v852);
						v854 = any(&v853);
						if v854 {
							'b76: {
								v858 = add_r(splat(v151 as u32), mul_r(v844, splat(200u32 as u32)));
								v859 = add_r(v858, splat(8u32 as u32));
								v860 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v50 as u64) as *const u8, (v860 as u64) as *mut u8, 104);
								v862 = (cx.fp as u64).wrapping_add(57392);
								v863 = (((v862 as u64)) as *const u32).read_unaligned();
								v864 = mul_r(splat(2u32 as u32), v844);
								v868 = bsl_r(v853, add_r(splat(v863 as u32), mul_r(add_r(v864, splat(0u32 as u32)), splat(128u32 as u32))), v845);
								v869 = (cx.fp as u64).wrapping_add(67840);
								v870 = (words1(v868)[first(&v853) & 15] as u32);
								i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v853, v51, v870);
								v872 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v872 as u64) as *const u8, (v869 as u64) as *mut u8, 88);
								v874 = (cx.fp as u64).wrapping_add(59904);
								i9f1df5046302c1cd(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v853, v869, 4294967295u32);
								v876 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v876 as u64) as *const u8, (v874 as u64) as *mut u8, 248);
								v878 = (cx.fp as u64).wrapping_add(57856);
								i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v853, v874);
								v880 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v880 as u64) as *const u8, (v878 as u64) as *mut u8, 64);
								v882 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v878 as u64) as *const u8, (v882 as u64) as *mut u8, 64);
								v884 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v882 as u64) as *const u8, (v884 as u64) as *mut u8, 64);
								v886 = (words1(v859)[first(&v853) & 15] as u32);
								v887 = (words1(v844)[first(&v853) & 15] as u32);
								v888 = i85af66020427900b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v853, a1, v50, v886, v884, 1u32, v887, 0u32, 0u32, a2);
								v890 = ceq_r(v888, R([vdupq_n_u32(0); 1]));
								v891 = and_r(v853, v890);
								v892 = orr_r(v846, v891);
								v893 = bic_r(v853, v892);
								v894 = any(&v893);
								if v894 {
									v897 = add_r(v858, splat(72u32 as u32));
									core::ptr::copy((v50 as u64) as *const u8, (v860 as u64) as *mut u8, 104);
									v899 = (((v862 as u64)) as *const u32).read_unaligned();
									v903 = bsl_r(v893, add_r(splat(v899 as u32), mul_r(add_r(v864, splat(1u32 as u32)), splat(128u32 as u32))), v847);
									v904 = (words1(v903)[first(&v893) & 15] as u32);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v893, v51, v904);
									core::ptr::copy((v872 as u64) as *const u8, (v869 as u64) as *mut u8, 88);
									i9f1df5046302c1cd(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v893, v869, 4294967295u32);
									core::ptr::copy((v876 as u64) as *const u8, (v874 as u64) as *mut u8, 248);
									i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v893, v874);
									core::ptr::copy((v880 as u64) as *const u8, (v878 as u64) as *mut u8, 64);
									core::ptr::copy((v878 as u64) as *const u8, (v882 as u64) as *mut u8, 64);
									v912 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v882 as u64) as *const u8, (v912 as u64) as *mut u8, 64);
									v914 = (words1(v897)[first(&v893) & 15] as u32);
									v915 = (words1(v844)[first(&v893) & 15] as u32);
									v916 = i85af66020427900b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v893, a1, v50, v914, v912, 1u32, v915, 1u32, 0u32, a2);
									v918 = ceq_r(v916, R([vdupq_n_u32(0); 1]));
									v919 = and_r(v893, v918);
									v920 = orr_r(v892, v919);
									v921 = bic_r(v893, v920);
									v922 = any(&v921);
									if v922 {
										v931 = add_r(v858, splat(136u32 as u32));
										v933 = add_r(splat(v59.wrapping_add(v65) as u32), v844);
										core::ptr::copy((v50 as u64) as *const u8, (v860 as u64) as *mut u8, 104);
										v935 = (cx.fp as u64).wrapping_add(57384);
										v936 = (((v935 as u64)) as *const u32).read_unaligned();
										v937 = (cx.fp as u64).wrapping_add(57440);
										v938 = (((v937 as u64)) as *const u32).read_unaligned();
										v945 = bsl_r(v921, add_r(splat(v936 as u32), mul_r(add_r(mul_r(add_r(mul_r(v933, splat(v938 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v848);
										v946 = (words1(v945)[first(&v921) & 15] as u32);
										i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v921, v51, v946);
										core::ptr::copy((v872 as u64) as *const u8, (v869 as u64) as *mut u8, 88);
										i9f1df5046302c1cd(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v921, v869, 4294967295u32);
										core::ptr::copy((v876 as u64) as *const u8, (v874 as u64) as *mut u8, 248);
										i4b9f83a81bff4d8f(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v921, v874);
										core::ptr::copy((v880 as u64) as *const u8, (v878 as u64) as *mut u8, 64);
										core::ptr::copy((v878 as u64) as *const u8, (v882 as u64) as *mut u8, 64);
										v954 = (cx.fp as u64).wrapping_add(17408);
										core::ptr::copy((v882 as u64) as *const u8, (v954 as u64) as *mut u8, 64);
										v956 = (words1(v931)[first(&v921) & 15] as u32);
										v957 = (words1(v933)[first(&v921) & 15] as u32);
										v958 = i85af66020427900b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v921, a1, v50, v956, v954, 0u32, v957, 0u32, 0u32, a2);
										v960 = ceq_r(v958, R([vdupq_n_u32(0); 1]));
										v961 = and_r(v921, v960);
										v962 = orr_r(v920, v961);
										(v925, v926, v927) = (v962, v903, v945);
										break 'b76;
									} else {
										(v925, v926, v927) = (v920, v903, v848);
										break 'b76;
									}
								} else {
									(v925, v926, v927) = (v892, v847, v848);
									break 'b76;
								}
							}
							v928 = bic_r(v853, v925);
							v929 = any(&v928);
							if v929 {
								v966 = bsl_r(v928, add_r(v844, splat(1u32 as u32)), v844);
								(v843, v844, v845, v846, v847, v848) = (v928, v966, v868, v925, v926, v927);
								continue 'l45;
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
	}
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dfa653d3270fffb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a1));
	v15 = ld_u32((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v0, v12), 1);
	v16 = ibda970aabac56175(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v7, v15, a2);
	return v16;
}

/// `phase_freeze`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e4665a61ac88237(cx: Cx, k: R<1>, a0: R<2>, a1: u64) {
	let mut v4: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v30: u64;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: u32;
	let mut v37: u64;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v49: u64;
	let mut v52: R<1>;
	let mut v55: u64;
	let mut v59: u64;
	'b3: {
		v4 = k;
		v10 = a1.wrapping_add(336u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = (v11 as u32);
		v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v4);
		v16 = lda_u8(add64(v14, splat64(48u64 as u64)), v4);
		v17 = v16;
		v18 = fla((cx.fp as u64).wrapping_add(6912), 216);
		v19 = (l64(a0)[first(&v4) & 15] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a0);
			v26 = fla((cx.fp as u64).wrapping_add(37376), 216);
			cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(37376), &v4, 216);
			break 'b3;
		} else {
			idcd791811c813085(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, v19);
			v30 = (cx.fp as u64).wrapping_add(37376);
			cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 216), [(v30 as u64); 16], &v4, 216);
			break 'b3;
		}
	}
	'b6: {
		v33 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
		v34 = (words1(v17)[first(&v4) & 15] as u32);
		v35 = (((cx.fp as u64).wrapping_add(6912).wrapping_add(first(&v4) as u64 * 216)) as *const u32).read_unaligned();
		i6dce802a5926271e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, v12, v34, v35);
		v37 = (((v10 as u64)) as *const u64).read_unaligned();
		v41 = a1.wrapping_add((((((v37 as u32)).wrapping_add(12u32)) as u64)));
		v42 = fla((cx.fp as u64).wrapping_add(13824), 240);
		if v23 {
			i272e013a5d77e561(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a0, splat64(a1 as u64));
			v45 = fla((cx.fp as u64).wrapping_add(38912), 240);
			cpyb((cx.fp as u64).wrapping_add(13824), (cx.fp as u64).wrapping_add(38912), &v4, 240);
			break 'b6;
		} else {
			i6645eece194e1d00(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, v19, a1);
			v49 = (cx.fp as u64).wrapping_add(38912);
			cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 240), [(v49 as u64); 16], &v4, 240);
			break 'b6;
		}
	}
	v52 = i2b9bde1ca668e064(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, v42);
	(((v41 as u64)) as *mut u32).write_unaligned((words1(v52)[last(&v4)] as u32));
	v55 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	i6dce802a5926271e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, ((v55 as u32)), 0u32, 0u32);
	v59 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	i6dce802a5926271e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, ((v59 as u32)), 0u32, 0u32);
	return ;
}

/// `rel_create`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e74a9299a3550b6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v53: u32;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v64: u32;
	let mut v71: u32;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v80: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v88: R<1>;
	let mut v92: R<1>;
	'b4: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = (cx.fp as u64).wrapping_add(2304);
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			'l3: loop {
				'b9: {
					if v31 {
						v53 = (((v33 as u64)) as *const u32).read_unaligned();
						if ((v53 < v25)) {
							v57 = (((v33 as u64)) as *const u32).read_unaligned();
							v58 = add_r(v26, splat(v57 as u32));
							{ let i = words1(v58); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								continue 'l3;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b14: {
					v40 = add_r(v26, splat(0u32 as u32));
					{ let i = words1(v40); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v44 = add_r(v26, splat(208u32 as u32));
					{ let i = words1(v44); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v50 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
					v51 = (a5 == 4294967295u32);
					if v51 {
						v71 = 0u32;
						break 'b14;
					} else {
						v71 = a5;
						break 'b14;
					}
				}
				'b17: {
					{ let i = words1(v26); stj_u16(v30, splat(((v71 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v74 = add_r(v26, splat(32u32 as u32));
					v76 = add64(splat64(a0 as u64), cat_w(v74, R([vdupq_n_u32(0); 1])));
					if v51 {
						v80 = 0u32;
						break 'b17;
					} else {
						v80 = 1u32;
						break 'b17;
					}
				}
				{ let i = words1(v74); stj_u32(v30, splat(v80 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v82 = add_r(v26, splat(40u32 as u32));
				v83 = add_r(v26, splat(256u32 as u32));
				v84 = i4b5a4faf4d8cc5f2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
				i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v82, v83, a3, a4, v84);
				core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
				(((v33 as u64)) as *mut u32).write_unaligned(4u32);
				v88 = add_r(v26, splat(72u32 as u32));
				i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, add_r(v83, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
				v92 = bsl_r(v30, v26, splat(4294967295u32 as u32));
				v37 = v92;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e9a1fe775a52a1f(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `k0_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f1f2c21e97f0e74(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: i64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v52: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: i64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v122: i64;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v136: i64;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v26 = i37681c8fd484acda(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
			v36 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v37 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a0, a2);
			idff750ba1007bf2e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a1, 3u32, v35, v36, v37, (0i64 as i64), (0i64 as i64), (0i64 as i64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v41 = any(&v31);
		if v41 {
			'b11: {
				v44 = ceq_r(v27, splat(46u32 as u32));
				v45 = and_r(v31, v44);
				v46 = bic_r(v31, v44);
				v47 = any(&v45);
				if v47 {
					'b12: {
						v55 = a0.wrapping_add(16u64);
						v56 = (((v55 as u64)) as *const u64).read_unaligned();
						v58 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
						v61 = add64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v63 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v56 as u64))) as *const u8, ix_on(v45, v58), 1);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v66)] as u32));
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v7, v9);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
						v84 = cat_w(a2, R([vdupq_n_u32(0); 1]));
						v85 = (((v55 as u64)) as *const u64).read_unaligned();
						v87 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v85 as u64))) as *const u8, ix_on(v79, v58), 1);
						idff750ba1007bf2e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v79, a1, 4u32, v83, v84, cat_w(v87, R([vdupq_n_u32(0); 1])), (0i64 as i64), (0i64 as i64), (0i64 as i64));
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v9, v7);
					break 'b11;
				}
			}
			v72 = any(&v46);
			if v72 {
				'b21: {
					v93 = ceq_r(v27, splat(44u32 as u32));
					v94 = and_r(v46, v93);
					v95 = bic_r(v46, v93);
					v96 = any(&v94);
					if v96 {
						'b22: {
							v99 = fla((cx.fp as u64).wrapping_add(1280), 8);
							v100 = i1e928ad1ab41781f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v94, splat64(a0 as u64), a2, v99);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v103)] as u32));
								v112 = bsl_r(v103, splat(1u32 as u32), splat(v70 as u32));
								v113 = orr_r(v71, v103);
								(v116, v117) = (v113, v112);
								break 'b22;
							} else {
								(v116, v117) = (v71, splat(v70 as u32));
								break 'b22;
							}
						}
						v118 = bic_r(v94, v116);
						v119 = any(&v118);
						if v119 {
							v122 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v123 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v124 = ld64n((cx.fp as u64).wrapping_add(1280) as u64);
							idff750ba1007bf2e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v118, a1, 5u32, v122, v123, v124, (0i64 as i64), (0i64 as i64), (0i64 as i64));
							(v107, v108) = (v117, v116);
							break 'b21;
						} else {
							(v107, v108) = (v117, v116);
							break 'b21;
						}
					} else {
						(v107, v108) = (splat(v70 as u32), v71);
						break 'b21;
					}
				}
				v109 = any(&v95);
				if v109 {
					'b29: {
						v129 = ceq_r(v27, splat(43u32 as u32));
						v130 = and_r(v95, v129);
						v131 = bic_r(v95, v129);
						v132 = any(&v130);
						if v132 {
							v136 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							ic3e1ccbb36ae0b26(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v130, a1, 6u32, v136, cat_w(a2, R([vdupq_n_u32(0); 1])), (0i64 as i64), (0i64 as i64), (0i64 as i64), (0i64 as i64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v131)] as u32));
						v144 = bsl_r(v131, splat(2u32 as u32), v107);
						v145 = orr_r(v108, v131);
						(v50, v51) = (v145, v144);
						break 'b8;
					} else {
						(v50, v51) = (v108, v107);
						break 'b8;
					}
				} else {
					(v50, v51) = (v108, v107);
					break 'b8;
				}
			} else {
				(v50, v51) = (v71, splat(v70 as u32));
				break 'b8;
			}
		} else {
			(v50, v51) = (v7, splat(v9 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v2, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `wv_xvalue`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f594925718dae07(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v11: R<1>;
	let mut v21: i64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v36: u32;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: u64;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: u32;
	let mut v109: u32;
	let mut v110: i32;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: u64;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	'b3: {
		v1 = k;
		v5 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v21 = 0i64;
		v25 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v32 = and_r(a1, splat(255u32 as u32));
		v34 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v35 = v27.wrapping_add(324u64);
		v36 = (((v35 as u64)) as *const u32).read_unaligned();
		v43 = (((v27.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_mul(v29).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v44 = i8a51196301db9596(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v25, v43, v32);
		v45 = add_r(v44, splat(4u32 as u32));
		v48 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1, v45), 1);
		v49 = if1f2063f8d3cb79c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v31, v48);
		v50 = add_r(v44, splat(12u32 as u32));
		v52 = add64(splat64(v25 as u64), cat_w(v50, R([vdupq_n_u32(0); 1])));
		v53 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1, v50), 1);
		v57 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
		v58 = and_r(v1, v57);
		v59 = bic_r(v1, v57);
		v60 = any(&v58);
		if v60 {
			v63 = id687ab86a2f283ec(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v58, v31, a0.wrapping_add(208u64), v49);
			v66 = v63;
			break 'b3;
		} else {
			v66 = splat(v5 as u32);
			break 'b3;
		}
	}
	'b6: {
		v67 = bsl_r(v59, splat(4294967295u32 as u32), v66);
		v69 = cne_r(v67, splat(4294967295u32 as u32));
		v70 = and_r(v1, v69);
		v71 = any(&v70);
		if v71 {
			v73 = a0.wrapping_add(208u64);
			v74 = fla((cx.fp as u64).wrapping_add(16896), 48);
			cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 48), [(v73 as u64); 16], &v70, 48);
			v76 = ld_u64(((cx.fp as u64).wrapping_add(16896)) as *const u8, iota(0), 48);
			v77 = fla((cx.fp as u64).wrapping_add(16920), 48);
			v78 = ld_u32(((cx.fp as u64).wrapping_add(16920)) as *const u8, iota(0), 48);
			v83 = lda_u32(add64(v76, mul64(cat_w(add_r(v78, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v70);
			v84 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v70, a0, v83);
			v85 = add_r(splat(4u32 as u32), v32);
			v86 = (((v35 as u64)) as *const u32).read_unaligned();
			v90 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v86.wrapping_mul(v29) as u32), v85)));
			v93 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v70, v90), 1);
			v94 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v70, v84, v93, v34);
			(v97, v98) = (v70, v94);
			break 'b6;
		} else {
			(v97, v98) = (v11, splat64(v21 as u64));
			break 'b6;
		}
	}
	'b11: {
		v99 = bic_r(v1, v97);
		v100 = any(&v99);
		if v100 {
			'b12: {
				v102 = (((v35 as u64)) as *const u32).read_unaligned();
				v109 = (((v27.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v102.wrapping_mul(v29).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v110 = (v109 as i32);
				v111 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v99, v50), 1);
				v114 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v115 = v114;
				v116 = and_r(v99, v115);
				v117 = any(&v116);
				if v117 {
					v122 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v116, v50), 1);
					v126 = bsl_r(v116, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v122.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v114);
					v129 = v126;
					break 'b12;
				} else {
					v129 = v114;
					break 'b12;
				}
			}
			'b15: {
				v130 = v129;
				v131 = and_r(v99, v130);
				v133 = bsl_r(v131, splat(v110.wrapping_neg() as u32), splat(v110 as u32));
				v134 = add_r(splat(4u32 as u32), v32);
				v135 = (((v35 as u64)) as *const u32).read_unaligned();
				v139 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v135.wrapping_mul(v29) as u32), v134)));
				v142 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v99, v139), 1);
				v143 = a0.wrapping_add(208u64);
				v144 = i28f469c7d0362712(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v99, v31, v143, v49);
				v146 = cne_r(and_r(v142, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v149 = and_r(v146, cne_r(v144, splat(4294967295u32 as u32)));
				v150 = and_r(v99, v149);
				v151 = any(&v150);
				if v151 {
					v153 = i2f511c9a0992f9b8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v150, a0, v143, v144, v142, v34);
					v154 = bsl_w(v150, v153, v98);
					v155 = orr_r(v97, v150);
					(v158, v159) = (v155, v154);
					break 'b15;
				} else {
					(v158, v159) = (v97, v98);
					break 'b15;
				}
			}
			v160 = bic_r(v99, v158);
			v161 = any(&v160);
			if v161 {
				v163 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v160, v50), 1);
				v166 = i5a39a8a1e4a4e3d5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v160, a0, v49, and_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v133);
				v167 = ie6b2adfc38d74d90(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v160, a0, v31, v49, v166, v142, v34);
				v168 = bsl_w(v160, v167, v159);
				v120 = v168;
				break 'b11;
			} else {
				v120 = v159;
				break 'b11;
			}
		} else {
			v120 = v98;
			break 'b11;
		}
	}
	return v120;
}

